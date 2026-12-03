//! Fixed, exclusive loopback OAuth callback. No browser, DNS or remote request.
use super::{IdentityError, equal_secret};
use crate::prediction::PredictionCancellation;
use std::{
    collections::HashMap,
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream},
    time::{Duration, Instant},
};

const ADDRESS: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 43821);
const PATH: &str = "/oidc/callback";
const MAX_HTTP_BYTES: usize = 8192;

/// Bind and immediately release the proposed fixed callback. This checks only
/// local availability, not client registration, browser TLS trust, or login.
pub fn callback_check() -> Result<(), IdentityError> {
    drop(LoopbackCallback::bind_fixed(Duration::from_secs(1))?);
    Ok(())
}

pub struct LoopbackCallback {
    listener: Option<TcpListener>,
    address: SocketAddr,
    deadline: Instant,
    consumed: bool,
}

impl LoopbackCallback {
    pub fn bind_fixed(timeout: Duration) -> Result<Self, IdentityError> {
        Self::bind(SocketAddr::V4(ADDRESS), timeout)
    }

    /// Bind only the registered address without resetting the caller's budget.
    pub fn bind_fixed_until(deadline: Instant) -> Result<Self, IdentityError> {
        Self::bind_until(SocketAddr::V4(ADDRESS), deadline)
    }

    fn bind(address: SocketAddr, timeout: Duration) -> Result<Self, IdentityError> {
        if timeout.is_zero() || timeout > Duration::from_secs(300) {
            return Err(IdentityError::InvalidDeadline);
        }
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(IdentityError::InvalidDeadline)?;
        Self::bind_until(address, deadline)
    }

    fn bind_until(address: SocketAddr, deadline: Instant) -> Result<Self, IdentityError> {
        if !deadline
            .checked_duration_since(Instant::now())
            .is_some_and(|remaining| !remaining.is_zero() && remaining <= Duration::from_secs(300))
        {
            return Err(IdentityError::InvalidDeadline);
        }
        // No wildcard, DNS lookup, reuse flag or fallback port is requested.
        let listener =
            TcpListener::bind(address).map_err(|_| IdentityError::CallbackUnavailable)?;
        listener
            .set_nonblocking(true)
            .map_err(|_| IdentityError::CallbackUnavailable)?;
        let address = listener
            .local_addr()
            .map_err(|_| IdentityError::CallbackUnavailable)?;
        Ok(Self {
            listener: Some(listener),
            address,
            deadline,
            consumed: false,
        })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    pub(super) fn wait(&mut self, state: &str, issuer: &str) -> Result<String, IdentityError> {
        self.wait_cancellable(state, issuer, None)
    }

    pub(super) fn wait_cancellable(
        &mut self,
        state: &str,
        issuer: &str,
        cancellation: Option<&PredictionCancellation>,
    ) -> Result<String, IdentityError> {
        let result = self.wait_inner(state, issuer, cancellation);
        if result == Err(IdentityError::Cancelled) {
            // Cancellation releases this transaction's listener immediately,
            // even when a caller retains the callback value for inspection.
            self.consumed = true;
            self.listener.take();
        }
        result
    }

    fn wait_inner(
        &mut self,
        state: &str,
        issuer: &str,
        cancellation: Option<&PredictionCancellation>,
    ) -> Result<String, IdentityError> {
        if self.consumed {
            return Err(IdentityError::CallbackConsumed);
        }
        let mut refused = 0;
        loop {
            check_active(self.deadline, cancellation)?;
            let accepted = self
                .listener
                .as_ref()
                .ok_or(IdentityError::CallbackConsumed)?
                .accept();
            check_active(self.deadline, cancellation)?;
            let (mut stream, peer) = match accepted {
                Ok(connection) => connection,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    pause(self.deadline, cancellation)?;
                    continue;
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return Err(IdentityError::CallbackUnavailable),
            };
            stream
                .set_nonblocking(true)
                .map_err(|_| IdentityError::CallbackUnavailable)?;
            let connection_deadline = self.deadline.min(Instant::now() + Duration::from_secs(2));
            let received = if peer.ip() == std::net::IpAddr::V4(Ipv4Addr::LOCALHOST) {
                read_request(&mut stream, connection_deadline, cancellation)
                    .and_then(|request| parse_request(&request, self.address, state, issuer))
            } else {
                Err(IdentityError::CallbackRejected)
            };
            match received {
                Ok(code) => {
                    check_active(self.deadline, cancellation)?;
                    self.consumed = true;
                    respond(&mut stream, true, connection_deadline, cancellation)?;
                    check_active(self.deadline, cancellation)?;
                    return Ok(code);
                }
                Err(IdentityError::Cancelled) => return Err(IdentityError::Cancelled),
                Err(IdentityError::AuthorizationDenied) => {
                    self.consumed = true;
                    if let Err(IdentityError::Cancelled) =
                        respond(&mut stream, true, connection_deadline, cancellation)
                    {
                        return Err(IdentityError::Cancelled);
                    }
                    check_active(self.deadline, cancellation)?;
                    return Err(IdentityError::AuthorizationDenied);
                }
                Err(_) => {
                    if let Err(IdentityError::Cancelled) =
                        respond(&mut stream, false, connection_deadline, cancellation)
                    {
                        return Err(IdentityError::Cancelled);
                    }
                    check_active(self.deadline, cancellation)?;
                    refused += 1;
                    if refused >= 8 {
                        return Err(IdentityError::CallbackRejected);
                    }
                }
            }
        }
    }
}

fn read_request(
    stream: &mut TcpStream,
    deadline: Instant,
    cancellation: Option<&PredictionCancellation>,
) -> Result<Vec<u8>, IdentityError> {
    let mut bytes = Vec::new();
    loop {
        check_active(deadline, cancellation)?;
        if let Some(end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
            if end + 4 != bytes.len() {
                return Err(IdentityError::CallbackRejected);
            }
            return Ok(bytes);
        }
        if bytes.len() >= MAX_HTTP_BYTES {
            return Err(IdentityError::CallbackRejected);
        }
        let mut chunk = [0_u8; 1024];
        let room = chunk.len().min(MAX_HTTP_BYTES - bytes.len());
        let received = stream.read(&mut chunk[..room]);
        check_active(deadline, cancellation)?;
        match received {
            Ok(0) => return Err(IdentityError::CallbackRejected),
            Ok(count) => bytes.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                pause(deadline, cancellation)?
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return Err(IdentityError::CallbackRejected),
        }
    }
}

fn parse_request(
    bytes: &[u8],
    address: SocketAddr,
    state: &str,
    issuer: &str,
) -> Result<String, IdentityError> {
    if bytes.len() > MAX_HTTP_BYTES || !bytes.ends_with(b"\r\n\r\n") {
        return Err(IdentityError::CallbackRejected);
    }
    let request = std::str::from_utf8(bytes).map_err(|_| IdentityError::CallbackRejected)?;
    let mut lines = request[..request.len() - 4].split("\r\n");
    let first = lines.next().ok_or(IdentityError::CallbackRejected)?;
    let parts: Vec<_> = first.split(' ').collect();
    if parts.len() != 3 || parts[0] != "GET" || !matches!(parts[2], "HTTP/1.1" | "HTTP/1.0") {
        return Err(IdentityError::CallbackRejected);
    }
    let mut host = None;
    for line in lines {
        let (name, value) = line
            .split_once(':')
            .ok_or(IdentityError::CallbackRejected)?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            || value.chars().any(|ch| ch.is_control() && ch != '\t')
        {
            return Err(IdentityError::CallbackRejected);
        }
        if name.eq_ignore_ascii_case("host") {
            if host.replace(value.trim()).is_some() {
                return Err(IdentityError::CallbackRejected);
            }
        } else if name.eq_ignore_ascii_case("transfer-encoding")
            || (name.eq_ignore_ascii_case("content-length") && value.trim() != "0")
        {
            return Err(IdentityError::CallbackRejected);
        }
    }
    if host != Some(address.to_string().as_str()) {
        return Err(IdentityError::CallbackRejected);
    }
    let (path, query) = parts[1]
        .split_once('?')
        .ok_or(IdentityError::CallbackRejected)?;
    if path != PATH || query.contains('#') {
        return Err(IdentityError::CallbackRejected);
    }
    let mut fields = HashMap::new();
    for pair in query.split('&') {
        if fields.len() >= 16 {
            return Err(IdentityError::CallbackRejected);
        }
        let (key, value) = pair
            .split_once('=')
            .ok_or(IdentityError::CallbackRejected)?;
        let key = decode(key)?;
        let value = decode(value)?;
        if key.is_empty() || fields.insert(key, value).is_some() {
            return Err(IdentityError::CallbackRejected);
        }
    }
    if !fields
        .get("state")
        .is_some_and(|value| equal_secret(state, value))
        || fields.get("iss").is_some_and(|value| value != issuer)
    {
        return Err(IdentityError::CallbackRejected);
    }
    if fields.contains_key("error") {
        if fields.contains_key("code") {
            return Err(IdentityError::CallbackRejected);
        }
        return Err(IdentityError::AuthorizationDenied);
    }
    fields
        .remove("code")
        .filter(|code| super::visible(code, 4096))
        .ok_or(IdentityError::CallbackRejected)
}

fn decode(raw: &str) -> Result<String, IdentityError> {
    let mut bytes = Vec::with_capacity(raw.len());
    let mut source = raw.bytes();
    while let Some(byte) = source.next() {
        match byte {
            b'+' => bytes.push(b' '),
            b'%' => {
                let high = source
                    .next()
                    .and_then(hex)
                    .ok_or(IdentityError::CallbackRejected)?;
                let low = source
                    .next()
                    .and_then(hex)
                    .ok_or(IdentityError::CallbackRejected)?;
                bytes.push(high * 16 + low);
            }
            byte => bytes.push(byte),
        }
    }
    let value = String::from_utf8(bytes).map_err(|_| IdentityError::CallbackRejected)?;
    if value.chars().any(char::is_control) {
        return Err(IdentityError::CallbackRejected);
    }
    Ok(value)
}
fn hex(byte: u8) -> Option<u8> {
    (byte as char).to_digit(16).map(|value| value as u8)
}

fn respond(
    stream: &mut TcpStream,
    accepted: bool,
    deadline: Instant,
    cancellation: Option<&PredictionCancellation>,
) -> Result<(), IdentityError> {
    let response: &[u8] = if accepted {
        b"HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: 39\r\nCache-Control: no-store\r\nContent-Security-Policy: default-src 'none'; frame-ancestors 'none'\r\nConnection: close\r\n\r\nReturn to Suzaku to check login status."
    } else {
        b"HTTP/1.1 400 Bad Request\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: 24\r\nCache-Control: no-store\r\nContent-Security-Policy: default-src 'none'; frame-ancestors 'none'\r\nConnection: close\r\n\r\nLogin callback rejected."
    };
    let mut offset = 0;
    while offset < response.len() {
        check_active(deadline, cancellation)?;
        let written = stream.write(&response[offset..]);
        check_active(deadline, cancellation)?;
        match written {
            Ok(0) => return Err(IdentityError::CallbackRejected),
            Ok(count) => offset += count,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                pause(deadline, cancellation)?
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return Err(IdentityError::CallbackRejected),
        }
    }
    Ok(())
}

fn check_active(
    deadline: Instant,
    cancellation: Option<&PredictionCancellation>,
) -> Result<(), IdentityError> {
    if cancellation.is_some_and(PredictionCancellation::is_cancelled) {
        return Err(IdentityError::Cancelled);
    }
    if Instant::now() >= deadline {
        Err(IdentityError::CallbackTimeout)
    } else {
        Ok(())
    }
}
fn pause(
    deadline: Instant,
    cancellation: Option<&PredictionCancellation>,
) -> Result<(), IdentityError> {
    check_active(deadline, cancellation)?;
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .ok_or(IdentityError::CallbackTimeout)?;
    std::thread::sleep(remaining.min(Duration::from_millis(2)));
    check_active(deadline, cancellation)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(address: SocketAddr, query: &str) -> Vec<u8> {
        format!("GET {PATH}?{query} HTTP/1.1\r\nHost: {address}\r\n\r\n").into_bytes()
    }

    #[test]
    fn callback_requires_exact_path_host_state_and_unambiguous_query() {
        let address = SocketAddr::V4(ADDRESS);
        let state = "synthetic-state";
        assert_eq!(
            parse_request(
                &request(address, "code=synthetic&state=synthetic-state"),
                address,
                state,
                "https://id.example"
            ),
            Ok("synthetic".into())
        );
        for query in [
            "code=a&state=wrong",
            "code=a&code=b&state=synthetic-state",
            "code=a&state=synthetic-state&state=synthetic-state",
            "code=a&error=denied&state=synthetic-state",
            "code=%zz&state=synthetic-state",
            "code=%ff&state=synthetic-state",
            "code=%0a&state=synthetic-state",
            "code=a&state=synthetic-state&iss=https%3A%2F%2Fevil.example",
        ] {
            assert_eq!(
                parse_request(
                    &request(address, query),
                    address,
                    state,
                    "https://id.example"
                ),
                Err(IdentityError::CallbackRejected)
            );
        }
        let valid = request(address, "code=synthetic&state=synthetic-state");
        for changed in [
            String::from_utf8(valid.clone())
                .unwrap()
                .replace("GET /oidc/callback", "POST /oidc/callback"),
            String::from_utf8(valid.clone())
                .unwrap()
                .replace("/oidc/callback", "/other"),
            String::from_utf8(valid)
                .unwrap()
                .replace("127.0.0.1:43821", "localhost:43821"),
        ] {
            assert!(
                parse_request(changed.as_bytes(), address, state, "https://id.example").is_err()
            );
        }
    }

    #[test]
    fn valid_denial_is_not_a_login_and_does_not_expose_descriptions() {
        assert_eq!(
            parse_request(
                &request(
                    SocketAddr::V4(ADDRESS),
                    "error=access_denied&error_description=private&state=expected"
                ),
                SocketAddr::V4(ADDRESS),
                "expected",
                "https://id.example"
            ),
            Err(IdentityError::AuthorizationDenied)
        );
        assert!(
            !IdentityError::AuthorizationDenied
                .to_string()
                .contains("private")
        );
    }

    #[test]
    fn fixed_callback_never_chooses_a_random_port_when_reserved() {
        // If another process already owns the port, it must remain untouched
        // and the same explicit factory must still fail rather than fall back.
        let _reservation = TcpListener::bind(ADDRESS).ok();
        assert!(matches!(
            LoopbackCallback::bind_fixed(Duration::from_secs(1)),
            Err(IdentityError::CallbackUnavailable)
        ));
    }

    #[test]
    fn private_loopback_receives_once_and_rejects_replay() {
        let mut callback = LoopbackCallback::bind(
            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)),
            Duration::from_secs(2),
        )
        .unwrap();
        let address = callback.address();
        let sender = std::thread::spawn(move || {
            let mut stream = TcpStream::connect(address).unwrap();
            stream
                .write_all(&request(address, "code=synthetic&state=expected"))
                .unwrap();
            let mut reply = Vec::new();
            stream.read_to_end(&mut reply).unwrap();
            assert!(reply.starts_with(b"HTTP/1.1 200"));
            assert!(!String::from_utf8(reply).unwrap().contains("synthetic"));
        });
        assert_eq!(
            callback.wait("expected", "https://id.example"),
            Ok("synthetic".into())
        );
        assert_eq!(
            callback.wait("expected", "https://id.example"),
            Err(IdentityError::CallbackConsumed)
        );
        sender.join().unwrap();
    }

    #[test]
    fn partial_slow_callback_obeys_total_deadline() {
        let mut callback = LoopbackCallback::bind(
            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)),
            Duration::from_millis(100),
        )
        .unwrap();
        let mut stream = TcpStream::connect(callback.address()).unwrap();
        stream.write_all(b"GET /oidc/callback?").unwrap();
        assert_eq!(
            callback.wait("expected", "https://id.example"),
            Err(IdentityError::CallbackTimeout)
        );
    }

    #[test]
    fn absolute_callback_deadline_is_preserved_and_invalid_deadlines_do_not_bind() {
        let deadline = Instant::now() + Duration::from_secs(2);
        let callback = LoopbackCallback::bind_until(
            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)),
            deadline,
        )
        .unwrap();
        assert_eq!(callback.deadline, deadline);
        for deadline in [Instant::now(), Instant::now() + Duration::from_secs(301)] {
            assert!(matches!(
                LoopbackCallback::bind_until(
                    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)),
                    deadline,
                ),
                Err(IdentityError::InvalidDeadline)
            ));
        }
    }

    #[test]
    fn cancelled_wait_releases_only_its_listener_and_cannot_resume() {
        let mut callback = LoopbackCallback::bind(
            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)),
            Duration::from_secs(2),
        )
        .unwrap();
        let unrelated = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let unrelated_address = unrelated.local_addr().unwrap();
        let address = callback.address();
        let cancellation = PredictionCancellation::default();
        cancellation.cancel();
        assert_eq!(
            callback.wait_cancellable("expected", "https://id.example", Some(&cancellation)),
            Err(IdentityError::Cancelled)
        );
        let _replacement = TcpListener::bind(address).unwrap();
        assert_eq!(
            callback.wait("expected", "https://id.example"),
            Err(IdentityError::CallbackConsumed)
        );
        assert_eq!(unrelated.local_addr().unwrap(), unrelated_address);
        assert!(TcpListener::bind(unrelated_address).is_err());
    }

    #[test]
    fn callback_accept_wait_can_be_cancelled_without_a_connection() {
        let mut callback = LoopbackCallback::bind(
            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)),
            Duration::from_secs(2),
        )
        .unwrap();
        let cancellation = PredictionCancellation::default();
        let worker_cancellation = cancellation.clone();
        let worker = std::thread::spawn(move || {
            callback.wait_cancellable("expected", "https://id.example", Some(&worker_cancellation))
        });
        cancellation.cancel();
        assert_eq!(worker.join().unwrap(), Err(IdentityError::Cancelled));
    }

    #[test]
    fn incomplete_callback_read_can_be_cancelled_without_becoming_a_rejection() {
        let mut callback = LoopbackCallback::bind(
            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)),
            Duration::from_secs(2),
        )
        .unwrap();
        let mut stream = TcpStream::connect(callback.address()).unwrap();
        stream.write_all(b"GET /oidc/callback?").unwrap();
        let cancellation = PredictionCancellation::default();
        let worker_cancellation = cancellation.clone();
        let worker = std::thread::spawn(move || {
            callback.wait_cancellable("expected", "https://id.example", Some(&worker_cancellation))
        });
        cancellation.cancel();
        assert_eq!(worker.join().unwrap(), Err(IdentityError::Cancelled));
    }

    #[test]
    fn cancelled_response_and_pause_do_not_publish_success_or_wait() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        let cancellation = PredictionCancellation::default();
        cancellation.cancel();
        let deadline = Instant::now() + Duration::from_secs(2);
        assert_eq!(
            respond(&mut server, true, deadline, Some(&cancellation)),
            Err(IdentityError::Cancelled)
        );
        assert_eq!(
            pause(deadline, Some(&cancellation)),
            Err(IdentityError::Cancelled)
        );
        drop(server);
        let mut response = Vec::new();
        client.read_to_end(&mut response).unwrap();
        assert!(response.is_empty());
        assert_eq!(
            IdentityError::Cancelled.to_string(),
            "Suzaku OIDC login was cancelled"
        );
    }
}
