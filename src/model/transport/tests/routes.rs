//! Private TLS fixtures for slow, stalled and replaced routes. Never change
//! OS networking or send a request outside the loopback listener.
use super::*;

#[test]
fn retiring_a_route_does_not_wait_for_a_blocking_resolver() {
    use std::sync::mpsc;

    let transport = CloudTransport::new(client_builder()).unwrap();
    let (ready, started) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    let (done, stopped) = mpsc::channel();
    // Stand in for a blocking OS resolver. A normal runtime drop waits for
    // it, which would leave the sole prediction worker busy after timeout.
    let limit = Duration::from_secs(2);
    transport.runtime.spawn_blocking(move || {
        ready.send(()).unwrap();
        let released = gate.recv_timeout(limit).is_ok();
        done.send(released).unwrap();
    });
    started.recv_timeout(limit).unwrap();
    transport.retire();
    release.send(()).unwrap();
    assert!(stopped.recv_timeout(limit).unwrap());
}

#[test]
fn pending_lookups_share_capacity_across_routes_and_cancel_before_starting() {
    use std::sync::mpsc;

    static SLOTS: Semaphore = Semaphore::const_new(1);
    let poll_once = |transport: &CloudTransport, lookup: &mut Resolving| {
        transport.runtime.block_on(std::future::poll_fn(|cx| {
            assert!(lookup.as_mut().poll(cx).is_pending());
            Poll::Ready(())
        }));
    };
    let limit = Duration::from_secs(2);
    let (ready, started) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    let old = CloudTransport::new(client_builder()).unwrap();
    let mut blocked = bounded_lookup(&SLOTS, move || {
        ready.send(()).unwrap();
        gate.recv_timeout(limit).unwrap();
        Ok(std::iter::empty())
    });
    poll_once(&old, &mut blocked);
    started.recv_timeout(limit).unwrap();
    drop(blocked);
    old.retire();
    assert_eq!(SLOTS.available_permits(), 0);

    // Dropping the timed-out request must also remove its place in line.
    let fresh = CloudTransport::new(client_builder()).unwrap();
    let (stale, calls) = mpsc::channel();
    let mut queued = bounded_lookup(&SLOTS, move || {
        stale.send(()).unwrap();
        Ok(std::iter::empty())
    });
    poll_once(&fresh, &mut queued);
    drop(queued);
    release.send(()).unwrap();
    let expected = [
        SocketAddr::from(([127, 0, 0, 2], 0)),
        SocketAddr::from(([127, 0, 0, 1], 0)),
    ];
    let recovered = fresh.runtime.block_on(async {
        tokio::time::timeout(
            limit,
            bounded_lookup(&SLOTS, move || Ok(expected.into_iter())),
        )
        .await
        .unwrap()
        .unwrap()
    });
    assert!(recovered.eq(expected));
    assert_eq!(calls.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    assert_eq!(SLOTS.available_permits(), 1);
}

#[test]
fn a_stalled_cloud_socket_closes_without_waiting_for_another_draft() {
    for cancel in [true, false] {
        let cancellation = PredictionCancellation::default();
        let peer = cancellation.clone();
        let (endpoint, cert, server) = tls_server(move |mut stream| {
            let request = test_server::read_request(&mut stream).unwrap();
            assert!(request.ends_with("synthetic"));
            if cancel {
                peer.cancel();
            }
            assert_tls_peer_closed(&mut stream);
        });
        let config = ModelProviderConfig {
            scope: ModelScope::Cloud,
            cloud_consent: true,
            endpoint,
            model: "synthetic-route".into(),
            ..Default::default()
        };
        CLIENT.with(|slot| {
            *slot.borrow_mut() =
                Some(CloudTransport::new(client_builder().add_root_certificate(cert)).unwrap())
        });
        let result = request_with_cancel(
            &config,
            "POST",
            Some("synthetic"),
            Duration::from_millis(500),
            Some(&cancellation),
        );
        assert_eq!(
            result,
            Err(if cancel {
                PredictionError::Cancelled
            } else {
                PredictionError::Timeout
            })
        );
        // Keep the calling thread alive, with no later request to drive its runtime.
        server.join().unwrap();
        CLIENT.with(|slot| assert!(slot.borrow().is_none()));
    }
}

#[test]
fn a_stalled_tls_handshake_uses_the_original_deadline_and_never_replays() {
    use std::io::{ErrorKind, Read};

    const BODY: &str = "synthetic-text";
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let config = ModelProviderConfig {
        scope: ModelScope::Cloud,
        cloud_consent: true,
        endpoint: format!(
            "https://{}/v1/chat/completions",
            listener.local_addr().unwrap()
        ),
        model: "synthetic-route".into(),
        ..Default::default()
    };
    let server = thread::spawn(move || {
        let (stream, _) = test_server::accept(&listener);
        // Take TCP but never finish the TLS handshake. The peer should
        // close without needing a second request to drive the runtime.
        let mut handshake = Vec::new();
        stream.take(16 * 1024).read_to_end(&mut handshake).unwrap();
        assert!(handshake.len() < 16 * 1024);
        assert_eq!(handshake.first(), Some(&0x16));
        assert!(
            !handshake
                .windows(BODY.len())
                .any(|bytes| bytes == BODY.as_bytes())
        );
        assert_eq!(listener.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
    });
    let result = request(&config, "POST", Some(BODY), Duration::from_millis(500));
    assert_eq!(result, Err(PredictionError::Timeout));
    server.join().unwrap();
    CLIENT.with(|slot| assert!(slot.borrow().is_none()));
}

#[test]
fn after_a_typing_break_the_next_request_skips_a_stale_keep_alive_socket() {
    use std::io::{ErrorKind, Write};

    let (url, cert, listener, config) = tls_listener();
    let server = thread::spawn(move || {
        let accept = || {
            let (stream, _) = test_server::accept(&listener);
            rustls::StreamOwned::new(
                rustls::ServerConnection::new(config.clone()).unwrap(),
                stream,
            )
        };
        let mut old = accept();
        assert!(
            test_server::read_request(&mut old)
                .unwrap()
                .ends_with("before")
        );
        old.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\n{}")
            .unwrap();
        old.flush().unwrap();
        // Simulate an old route that still looks open but cannot respond.
        // The second draft must arrive exactly once, on a fresh socket.
        let mut fresh = accept();
        assert!(
            test_server::read_request(&mut fresh)
                .unwrap()
                .ends_with("after")
        );
        test_server::respond(&mut fresh, "200 OK", "{}").unwrap();
        assert_tls_peer_closed(&mut old);
        assert_eq!(listener.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
    });
    // Shorten only the fixture's idle interval. The same current-thread
    // runtime stays parked throughout the pause, just like the real worker.
    let idle = Duration::from_millis(100);
    let client =
        CloudTransport::new(client_builder_with_idle(idle).add_root_certificate(cert)).unwrap();
    let send = |text| {
        https_request(
            &client,
            &url,
            "POST",
            Some(text),
            None,
            Duration::from_secs(2),
        )
    };
    assert_eq!(send("before"), Ok("{}".into()));
    thread::sleep(idle * 2);
    assert_eq!(send("after"), Ok("{}".into()));
    server.join().unwrap();
}

#[test]
fn verified_cloud_wait_survives_local_budget_but_respects_shorter_deadlines() {
    use crate::prediction::{PredictionInput, PredictionProvider, PredictionRequest};

    // Use a synthetic service with an ephemeral trusted root. The two
    // negative controls differ only in who sets the shorter deadline.
    let auto = ModelProviderConfig::AUTO_TIMEOUT_MS;
    for (timeout_ms, queued_ms, delay_ms, succeeds) in [
        (auto, None, 1450, true),
        (250, None, 550, false),
        (auto, Some(250), 550, false),
    ] {
        let (url, cert, server) = tls_server(move |mut stream| {
            let request = test_server::read_request(&mut stream).unwrap();
            assert!(request.contains("synthetic-wait"));
            thread::sleep(Duration::from_millis(delay_ms));
            let reply = test_server::respond(
                &mut stream,
                "200 OK",
                r#"{"choices":[{"message":{"content":"hello from a delayed reply."}}]}"#,
            );
            if succeeds {
                reply.unwrap();
            }
        });
        CLIENT.with(|slot| {
            *slot.borrow_mut() =
                Some(CloudTransport::new(client_builder().add_root_certificate(cert)).unwrap())
        });
        let provider = crate::model::HttpModelProvider::new(ModelProviderConfig {
            scope: ModelScope::Cloud,
            cloud_consent: true,
            endpoint: url,
            model: "synthetic-wait".into(),
            timeout_ms,
            ..Default::default()
        });
        let request = PredictionRequest::new(
            1,
            PredictionInput {
                language_id: "en".into(),
                seed_text: "hel".into(),
                normalized_phrase: "hello".into(),
                context_before_cursor: String::new(),
                confidence: 1.0,
                degraded: false,
            },
        );
        let cancel = queued_ms.map_or_else(PredictionCancellation::default, |remaining| {
            PredictionCancellation::until(Instant::now() + Duration::from_millis(remaining))
        });
        let result = provider.predict(&request, &cancel);
        CLIENT.with(|slot| *slot.borrow_mut() = None);
        server.join().unwrap();
        if succeeds {
            assert_eq!(
                result.unwrap().candidates[0].text,
                "hello from a delayed reply."
            );
        } else {
            assert_eq!(result, Err(PredictionError::Timeout));
        }
    }
}
