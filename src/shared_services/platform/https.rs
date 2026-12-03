//! Explicit same-origin HTTPS transport, independent of model/provider adapters.
//!
//! Construct and use on a synchronous worker, never on the input/UI thread or
//! inside a Tokio runtime. Each request owns and shuts down its async runtime,
//! so cancellation also retires connection-driver tasks and their sockets.
//! It cannot retract transmitted data, stop remote work/billing, or abort an OS
//! DNS resolver already running on Tokio's blocking pool.
use crate::prediction::PredictionCancellation;
use reqwest::{Client, Url, header::HeaderValue};
use std::{
    future::Future,
    net::{IpAddr, SocketAddr},
    task::Poll,
    time::{Duration, Instant},
};

pub const MAX_RESPONSE_BYTES: usize = 128 * 1024;
pub const MAX_REQUEST_BYTES: usize = 16 * 1024;
pub const MAX_HEADER_BYTES: usize = 32 * 1024;
pub const MAX_HEADER_FIELDS: usize = 64;
const MAX_CA_BYTES: usize = 64 * 1024;
const POLL_INTERVAL: Duration = Duration::from_millis(25);
const DEFAULT_PATHS: [&str; 5] = [
    "/.well-known/openid-configuration",
    "/inference/v1/capabilities",
    "/inference/v1/permissions",
    "/inference/v1/candidates",
    "/inference/v1/translations",
];

/// Static error categories only: no URL, headers, tokens, body or source errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpError {
    InvalidConfig,
    InvalidEndpoint,
    InvalidRequest,
    InvalidHeader,
    UnsupportedContext,
    Unavailable,
    Timeout,
    Cancelled,
    HeadersTooLarge,
    ResponseTooLarge,
    InvalidResponse,
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidConfig => "shared_https_invalid_config",
            Self::InvalidEndpoint => "shared_https_invalid_endpoint",
            Self::InvalidRequest => "shared_https_invalid_request",
            Self::InvalidHeader => "shared_https_invalid_header",
            Self::UnsupportedContext => "shared_https_requires_sync_worker",
            Self::Unavailable => "shared_https_unavailable",
            Self::Timeout => "shared_https_timeout",
            Self::Cancelled => "shared_https_cancelled",
            Self::HeadersTooLarge => "shared_https_headers_too_large",
            Self::ResponseTooLarge => "shared_https_response_too_large",
            Self::InvalidResponse => "shared_https_invalid_response",
        })
    }
}

impl std::error::Error for HttpError {}

/// Public CA bytes and an optional diagnostic DNS override, never credentials.
/// Deliberately not Debug/Serialize. Fields cannot bypass validation.
#[derive(Clone)]
pub struct HttpsConfig {
    origin: Url,
    certificates: Vec<reqwest::Certificate>,
    connect_ip: Option<IpAddr>,
    allowed_paths: Vec<String>,
}

impl HttpsConfig {
    pub fn new(origin: &str) -> Result<Self, HttpError> {
        if origin.is_empty()
            || origin.len() > 2048
            || !origin.is_ascii()
            || origin
                .bytes()
                .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control())
            || origin.contains(['@', '?', '#', '\\'])
        {
            return Err(HttpError::InvalidConfig);
        }
        // Check lexical paths too: Url normalizes /./ and encoded dot segments.
        let (_, authority) = origin.split_once("://").ok_or(HttpError::InvalidConfig)?;
        if authority
            .split_once('/')
            .is_some_and(|(_, tail)| !tail.is_empty())
        {
            return Err(HttpError::InvalidConfig);
        }
        let origin = Url::parse(origin).map_err(|_| HttpError::InvalidConfig)?;
        if origin.scheme() != "https"
            || origin.host_str().is_none()
            || !origin.username().is_empty()
            || origin.password().is_some()
            || origin.port() == Some(0)
            || origin.path() != "/"
            || origin.query().is_some()
            || origin.fragment().is_some()
        {
            return Err(HttpError::InvalidConfig);
        }
        Ok(Self {
            origin,
            certificates: Vec::new(),
            connect_ip: None,
            allowed_paths: DEFAULT_PATHS.into_iter().map(str::to_owned).collect(),
        })
    }

    /// Adds only explicitly supplied public trust anchors. Built-in public roots
    /// remain enabled; hostname verification and TLS are never disabled.
    pub fn with_public_ca_pem(mut self, pem: Vec<u8>) -> Result<Self, HttpError> {
        if pem.is_empty()
            || pem.len() > MAX_CA_BYTES
            || pem
                .windows(b"PRIVATE KEY".len())
                .any(|window| window == b"PRIVATE KEY")
        {
            return Err(HttpError::InvalidConfig);
        }
        let certificates =
            reqwest::Certificate::from_pem_bundle(&pem).map_err(|_| HttpError::InvalidConfig)?;
        if certificates.is_empty() || certificates.len() > 16 {
            return Err(HttpError::InvalidConfig);
        }
        self.certificates = certificates;
        Ok(self)
    }

    /// Overrides connection DNS only; URL Host, TLS SNI and certificate identity
    /// stay bound to the configured origin. This is not a browser DNS change.
    pub fn with_connect_ip(mut self, address: IpAddr) -> Self {
        self.connect_ip = Some(address);
        self
    }

    /// The trusted discovery adapter may register an exact same-origin JWKS or
    /// token URL/path. This method performs no discovery or trust verification.
    pub fn with_discovered_endpoint(mut self, endpoint: &str) -> Result<Self, HttpError> {
        let path = self.checked_path(endpoint)?;
        if !self.allowed_paths.contains(&path) {
            if self.allowed_paths.len() >= DEFAULT_PATHS.len() + 2 {
                return Err(HttpError::InvalidEndpoint);
            }
            self.allowed_paths.push(path);
        }
        Ok(self)
    }

    fn checked_path(&self, endpoint: &str) -> Result<String, HttpError> {
        if endpoint.is_empty()
            || endpoint.len() > 2048
            || !endpoint.is_ascii()
            || endpoint
                .bytes()
                .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control())
            || endpoint.contains(['?', '#', '\\', '%', '@'])
        {
            return Err(HttpError::InvalidEndpoint);
        }
        let path = if endpoint.starts_with('/') {
            endpoint
        } else {
            let url = Url::parse(endpoint).map_err(|_| HttpError::InvalidEndpoint)?;
            if url.origin() != self.origin.origin()
                || !url.username().is_empty()
                || url.password().is_some()
                || url.query().is_some()
                || url.fragment().is_some()
            {
                return Err(HttpError::InvalidEndpoint);
            }
            // Extract before Url's path normalization, then validate below.
            endpoint
                .split_once("://")
                .and_then(|(_, authority)| authority.find('/').map(|i| &authority[i..]))
                .ok_or(HttpError::InvalidEndpoint)?
        };
        if path == "/"
            || path.starts_with("//")
            || path.ends_with('/')
            || path
                .split('/')
                .skip(1)
                .any(|part| part.is_empty() || matches!(part, "." | ".."))
            || !path
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte))
        {
            return Err(HttpError::InvalidEndpoint);
        }
        Ok(path.to_owned())
    }

    fn endpoint(&self, path: &str) -> Result<Url, HttpError> {
        // Request methods require the exact registered path, not arbitrary URLs.
        let canonical = self.checked_path(path)?;
        if canonical != path || !self.allowed_paths.contains(&canonical) {
            return Err(HttpError::InvalidEndpoint);
        }
        self.origin
            .join(path)
            .map_err(|_| HttpError::InvalidEndpoint)
    }
}

/// No Debug/Serialize: a successful token exchange body contains credentials.
pub struct HttpResponse {
    pub status: u16,
    pub request_id: Option<String>,
    pub cache_control: Option<String>,
    pub body: Vec<u8>,
}

/// A validated transport factory. Construction performs no network I/O. No
/// client/pool, worker runtime or credential outlives an individual request.
pub struct HttpsTransport {
    config: HttpsConfig,
}

impl HttpsTransport {
    pub fn new(config: HttpsConfig) -> Result<Self, HttpError> {
        if tokio::runtime::Handle::try_current().is_ok() {
            return Err(HttpError::UnsupportedContext);
        }
        Ok(Self { config })
    }

    pub fn get(
        &self,
        path: &str,
        access_token: Option<&str>,
        timeout: Duration,
        cancellation: Option<&PredictionCancellation>,
    ) -> Result<HttpResponse, HttpError> {
        self.request(path, None, access_token, None, timeout, cancellation)
    }

    pub fn post_json(
        &self,
        path: &str,
        body: &[u8],
        access_token: Option<&str>,
        idempotency_key: Option<&str>,
        timeout: Duration,
        cancellation: Option<&PredictionCancellation>,
    ) -> Result<HttpResponse, HttpError> {
        self.request(
            path,
            Some((body, "application/json")),
            access_token,
            idempotency_key,
            timeout,
            cancellation,
        )
    }

    pub fn post_form(
        &self,
        path: &str,
        form_body: &[u8],
        timeout: Duration,
        cancellation: Option<&PredictionCancellation>,
    ) -> Result<HttpResponse, HttpError> {
        self.request(
            path,
            Some((form_body, "application/x-www-form-urlencoded")),
            None,
            None,
            timeout,
            cancellation,
        )
    }

    fn request(
        &self,
        path: &str,
        body: Option<(&[u8], &'static str)>,
        access_token: Option<&str>,
        idempotency_key: Option<&str>,
        timeout: Duration,
        cancellation: Option<&PredictionCancellation>,
    ) -> Result<HttpResponse, HttpError> {
        let deadline = Instant::now()
            .checked_add(timeout)
            .filter(|_| !timeout.is_zero())
            .ok_or(HttpError::Timeout)?;
        check(deadline, cancellation)?;
        if tokio::runtime::Handle::try_current().is_ok() {
            return Err(HttpError::UnsupportedContext);
        }
        let endpoint = self.config.endpoint(path)?;
        if body.is_some_and(|(bytes, _)| bytes.len() > MAX_REQUEST_BYTES) {
            return Err(HttpError::InvalidRequest);
        }
        let method = if body.is_some() {
            reqwest::Method::POST
        } else {
            reqwest::Method::GET
        };
        let transport = RequestTransport::new(&self.config)?;
        let mut request = transport
            .client
            .request(method, endpoint)
            .header("Accept", "application/json")
            .header("Accept-Encoding", "identity");
        if let Some(token) = access_token {
            if token.is_empty()
                || token.len() > 8192
                || !token.bytes().all(|byte| byte.is_ascii_graphic())
            {
                return Err(HttpError::InvalidHeader);
            }
            let mut value = HeaderValue::from_str(&format!("Bearer {token}"))
                .map_err(|_| HttpError::InvalidHeader)?;
            value.set_sensitive(true);
            request = request.header(reqwest::header::AUTHORIZATION, value);
        }
        if let Some(key) = idempotency_key {
            if key.is_empty() || key.len() > 128 || !key.bytes().all(|byte| byte.is_ascii_graphic())
            {
                return Err(HttpError::InvalidHeader);
            }
            request = request.header(
                "Idempotency-Key",
                HeaderValue::from_str(key).map_err(|_| HttpError::InvalidHeader)?,
            );
        }
        if let Some((bytes, content_type)) = body {
            request = request
                .header("Content-Type", content_type)
                .body(bytes.to_owned());
        }
        check(deadline, cancellation)?;
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or(HttpError::Timeout)?;
        let request = request
            .timeout(remaining)
            .build()
            .map_err(|_| HttpError::InvalidRequest)?;
        let result = transport.runtime.get().block_on(await_response(
            async {
                let mut response = transport.client.execute(request).await.map_err(map_error)?;
                let headers = response.headers();
                // Reqwest/hyper's HTTP/1 parser has a separate finite buffer. This
                // tighter application bound applies after parsing, before body read.
                let bytes = headers
                    .iter()
                    .try_fold(0usize, |size, (name, value)| {
                        size.checked_add(name.as_str().len() + value.as_bytes().len() + 4)
                    })
                    .ok_or(HttpError::HeadersTooLarge)?;
                if headers.len() > MAX_HEADER_FIELDS || bytes > MAX_HEADER_BYTES {
                    return Err(HttpError::HeadersTooLarge);
                }
                let request_id = single_header(headers, "x-request-id", 128)?;
                let cache_control = single_header(headers, "cache-control", 1024)?;
                let declared_length = single_header(headers, "content-length", 20)?
                    .map(|value| {
                        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                            return Err(HttpError::InvalidResponse);
                        }
                        value.parse::<u64>().map_err(|_| HttpError::InvalidResponse)
                    })
                    .transpose()?;
                if declared_length.is_some_and(|length| length > MAX_RESPONSE_BYTES as u64) {
                    return Err(HttpError::ResponseTooLarge);
                }
                if single_header(headers, "content-encoding", 64)?
                    .is_some_and(|value| !value.eq_ignore_ascii_case("identity"))
                {
                    return Err(HttpError::InvalidResponse);
                }
                let status = response.status().as_u16();
                let mut body = Vec::new();
                while let Some(chunk) = response.chunk().await.map_err(map_error)? {
                    if chunk.len() > MAX_RESPONSE_BYTES.saturating_sub(body.len()) {
                        return Err(HttpError::ResponseTooLarge);
                    }
                    body.extend_from_slice(&chunk);
                }
                if declared_length.is_some_and(|length| length != body.len() as u64) {
                    return Err(HttpError::InvalidResponse);
                }
                Ok(HttpResponse {
                    status,
                    request_id,
                    cache_control,
                    body,
                })
            },
            deadline,
            cancellation,
        ));
        // Dropping only the request/Response future does not necessarily close
        // hyper's independently spawned connection driver. Retire this request's
        // entire async task set before returning, without polling arbitrary
        // sleeps or waiting for an unabortable blocking DNS operation.
        drop(transport);
        check(deadline, cancellation)?;
        result
    }
}

// Field order drops Client first, then the runtime and all of its async drivers.
// The guard also covers errors during Client/request construction.
struct RequestTransport {
    client: Client,
    runtime: RequestRuntime,
}

struct RequestRuntime(Option<tokio::runtime::Runtime>);

impl RequestRuntime {
    fn get(&self) -> &tokio::runtime::Runtime {
        self.0.as_ref().expect("owned request runtime is live")
    }
}

impl Drop for RequestRuntime {
    fn drop(&mut self) {
        if let Some(runtime) = self.0.take() {
            // Cancels/drops async tasks and closes their sockets synchronously;
            // unlike Runtime::drop, never waits indefinitely for blocking DNS.
            runtime.shutdown_background();
        }
    }
}

impl RequestTransport {
    fn new(config: &HttpsConfig) -> Result<Self, HttpError> {
        let runtime = RequestRuntime(Some(
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|_| HttpError::Unavailable)?,
        ));
        let mut builder = Client::builder()
            .https_only(true)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .referer(false)
            .http1_only()
            .no_gzip()
            .no_brotli()
            .no_deflate()
            .no_zstd()
            .connect_timeout(Duration::from_secs(5));
        for certificate in &config.certificates {
            builder = builder.add_root_certificate(certificate.clone());
        }
        if let Some(ip) = config.connect_ip {
            let host = config.origin.host_str().ok_or(HttpError::InvalidConfig)?;
            builder = builder.resolve(
                host,
                SocketAddr::new(
                    ip,
                    config
                        .origin
                        .port_or_known_default()
                        .ok_or(HttpError::InvalidConfig)?,
                ),
            );
        }
        let client = {
            let _entered = runtime.get().enter();
            builder.build().map_err(|_| HttpError::InvalidConfig)?
        };
        Ok(Self { client, runtime })
    }
}

fn single_header(
    headers: &reqwest::header::HeaderMap,
    name: &str,
    limit: usize,
) -> Result<Option<String>, HttpError> {
    let mut values = headers.get_all(name).iter();
    let Some(value) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() || value.as_bytes().len() > limit {
        return Err(HttpError::InvalidResponse);
    }
    let text = value.to_str().map_err(|_| HttpError::InvalidResponse)?;
    if text
        .bytes()
        .any(|byte| !byte.is_ascii_graphic() && byte != b' ')
    {
        return Err(HttpError::InvalidResponse);
    }
    Ok(Some(text.to_owned()))
}

fn map_error(error: reqwest::Error) -> HttpError {
    if error.is_timeout() {
        HttpError::Timeout
    } else if error.is_connect() {
        HttpError::Unavailable
    } else {
        HttpError::InvalidResponse
    }
}

fn check(
    deadline: Instant,
    cancellation: Option<&PredictionCancellation>,
) -> Result<(), HttpError> {
    if cancellation.is_some_and(PredictionCancellation::is_cancelled) {
        Err(HttpError::Cancelled)
    } else if Instant::now() >= deadline {
        Err(HttpError::Timeout)
    } else {
        Ok(())
    }
}

async fn await_response<T>(
    operation: impl Future<Output = Result<T, HttpError>>,
    deadline: Instant,
    cancellation: Option<&PredictionCancellation>,
) -> Result<T, HttpError> {
    let mut operation = std::pin::pin!(operation);
    let next_tick = || tokio::time::Instant::from_std(deadline.min(Instant::now() + POLL_INTERVAL));
    let mut tick = std::pin::pin!(tokio::time::sleep_until(next_tick()));
    std::future::poll_fn(|context| {
        if let Err(error) = check(deadline, cancellation) {
            return Poll::Ready(Err(error));
        }
        let result = operation.as_mut().poll(context);
        if let Err(error) = check(deadline, cancellation) {
            return Poll::Ready(Err(error));
        }
        if result.is_ready() {
            return result;
        }
        if tick.as_mut().poll(context).is_ready() {
            tick.as_mut().reset(next_tick());
            if tick.as_mut().poll(context).is_ready() {
                context.waker().wake_by_ref();
            }
        }
        Poll::Pending
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        sync::{Arc, mpsc},
        thread,
    };

    const HOST: &str = "id.silvortex.test";
    const PATH: &str = "/inference/v1/capabilities";
    type TlsStream = rustls::StreamOwned<rustls::ServerConnection, TcpStream>;

    fn fixture(
        handler: impl FnOnce(TlsStream) + Send + 'static,
        certificate_host: &str,
    ) -> (HttpsConfig, thread::JoinHandle<()>) {
        let certificate =
            rcgen::generate_simple_self_signed(vec![certificate_host.to_owned()]).unwrap();
        let pem = certificate.cert.pem().into_bytes();
        let server = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(
                vec![certificate.cert.der().clone()],
                rustls::pki_types::PrivatePkcs8KeyDer::from(certificate.key_pair.serialize_der())
                    .into(),
            )
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let thread = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(3);
            let socket = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error)
                        if error.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(2))
                    }
                    Err(error) => panic!("private TLS fixture accept failed: {error}"),
                }
            };
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            socket
                .set_write_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            handler(TlsStream::new(
                rustls::ServerConnection::new(Arc::new(server)).unwrap(),
                socket,
            ));
        });
        let config = HttpsConfig::new(&format!("https://{HOST}:{port}"))
            .unwrap()
            .with_public_ca_pem(pem)
            .unwrap()
            .with_connect_ip("127.0.0.1".parse().unwrap());
        (config, thread)
    }

    fn read_request(stream: &mut impl Read) -> std::io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        loop {
            let mut buffer = [0; 4096];
            let count = stream.read(&mut buffer)?;
            if count == 0 || bytes.len() + count > 256 * 1024 {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            bytes.extend_from_slice(&buffer[..count]);
            if let Some(split) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
                let header = std::str::from_utf8(&bytes[..split]).unwrap();
                let size = header
                    .lines()
                    .filter_map(|line| line.split_once(':'))
                    .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                    .map(|(_, value)| value.trim().parse::<usize>().unwrap())
                    .unwrap_or(0);
                if bytes.len() >= split + 4 + size {
                    return Ok(bytes);
                }
            }
        }
    }

    fn reply(stream: &mut impl Write, status: u16, headers: &str, body: &[u8]) {
        let head = format!("HTTP/1.1 {status} fixture\r\nConnection: close\r\n{headers}\r\n");
        let _ = stream
            .write_all(&[head.as_bytes(), body].concat())
            .and_then(|()| stream.flush());
    }

    #[test]
    fn config_rejects_unsafe_origins_paths_and_private_or_empty_ca_material() {
        for origin in [
            "http://id.silvortex.test",
            "https://user:secret@id.silvortex.test",
            "https://id.silvortex.test/?x=secret",
            "https://id.silvortex.test/#secret",
            "https://id.silvortex.test/path",
            "https://id.silvortex.test/.",
            "https://id.silvortex.test/%2e",
            "https://id.silvortex.test:0",
            " https://id.silvortex.test",
            "https://id.silvortex.test\\wrong",
        ] {
            assert!(HttpsConfig::new(origin).is_err());
        }
        let config = HttpsConfig::new("https://id.silvortex.test:3443").unwrap();
        for endpoint in [
            "https://other.test/jwks",
            "http://id.silvortex.test:3443/jwks",
            "//other.test/jwks",
            "/a/../jwks",
            "https://id.silvortex.test:3443/a/../jwks",
            "/%2ejwks",
            "/jwks?x=1",
            "/jwks#fragment",
            "/a//jwks",
            "/jwks/",
        ] {
            assert!(config.clone().with_discovered_endpoint(endpoint).is_err());
        }
        assert!(
            config
                .clone()
                .with_discovered_endpoint("https://id.silvortex.test:3443/oauth/jwks")
                .unwrap()
                .endpoint("/oauth/jwks")
                .is_ok()
        );
        assert!(config.clone().endpoint("/unregistered").is_err());
        assert!(
            config
                .endpoint("https://id.silvortex.test:3443/inference/v1/permissions")
                .is_err()
        );
        for pem in [
            Vec::new(),
            b"not a certificate".to_vec(),
            b"-----BEGIN PRIVATE KEY-----".to_vec(),
        ] {
            assert!(
                HttpsConfig::new("https://id.silvortex.test")
                    .unwrap()
                    .with_public_ca_pem(pem)
                    .is_err()
            );
        }
    }

    #[test]
    fn trusted_overridden_dns_keeps_original_tls_identity_and_returns_status_metadata_and_bytes() {
        let (config, server) = fixture(
            |mut stream| {
                let request = read_request(&mut stream).unwrap();
                let request = std::str::from_utf8(&request).unwrap();
                assert!(request.starts_with("GET /inference/v1/capabilities HTTP/1.1\r\n"));
                assert!(
                    request
                        .to_ascii_lowercase()
                        .contains("host: id.silvortex.test:")
                );
                assert!(!request.to_ascii_lowercase().contains("authorization:"));
                reply(
                    &mut stream,
                    503,
                    "Content-Length: 2\r\nX-Request-ID: synthetic-123\r\nCache-Control: no-store\r\n",
                    b"{}",
                );
            },
            HOST,
        );
        let transport = HttpsTransport::new(config).unwrap();
        let response = transport
            .get(PATH, None, Duration::from_secs(2), None)
            .unwrap();
        assert_eq!(response.status, 503);
        assert_eq!(response.request_id.as_deref(), Some("synthetic-123"));
        assert_eq!(response.cache_control.as_deref(), Some("no-store"));
        assert_eq!(response.body, b"{}");
        server.join().unwrap();
    }

    #[test]
    fn supplied_ca_never_bypasses_hostname_verification() {
        let (config, server) = fixture(
            |mut stream| {
                assert!(read_request(&mut stream).is_err());
            },
            "wrong.silvortex.test",
        );
        let transport = HttpsTransport::new(config).unwrap();
        assert!(matches!(
            transport.get(PATH, None, Duration::from_secs(2), None),
            Err(HttpError::Unavailable)
        ));
        server.join().unwrap();
    }

    #[test]
    fn json_and_token_form_have_distinct_headers_and_do_not_follow_redirects() {
        for form in [false, true] {
            let (config, server) = fixture(
                move |mut stream| {
                    let request = String::from_utf8(read_request(&mut stream).unwrap()).unwrap();
                    let header = request
                        .split_once("\r\n\r\n")
                        .unwrap()
                        .0
                        .to_ascii_lowercase();
                    if form {
                        assert!(header.starts_with("post /oauth/token http/1.1\r\n"));
                        assert!(header.contains("content-type: application/x-www-form-urlencoded"));
                        assert!(!header.contains("idempotency-key:"));
                        assert!(!header.contains("authorization:"));
                        assert!(request.ends_with("code=synthetic&code_verifier=synthetic"));
                    } else {
                        assert!(header.contains("content-type: application/json"));
                        assert!(header.contains("idempotency-key: synthetic-key"));
                        assert!(header.contains("authorization: bearer synthetic-access-token"));
                        assert!(request.ends_with("{}"));
                    }
                    reply(
                        &mut stream,
                        302,
                        "Location: https://not-contacted.invalid/\r\nContent-Length: 0\r\n",
                        b"",
                    );
                },
                HOST,
            );
            let config = config.with_discovered_endpoint("/oauth/token").unwrap();
            let transport = HttpsTransport::new(config).unwrap();
            let response = if form {
                transport.post_form(
                    "/oauth/token",
                    b"code=synthetic&code_verifier=synthetic",
                    Duration::from_secs(2),
                    None,
                )
            } else {
                transport.post_json(
                    "/inference/v1/candidates",
                    b"{}",
                    Some("synthetic-access-token"),
                    Some("synthetic-key"),
                    Duration::from_secs(2),
                    None,
                )
            }
            .unwrap();
            assert_eq!(response.status, 302);
            server.join().unwrap();
        }
    }

    #[test]
    fn duplicate_metadata_truncated_length_and_response_budgets_are_rejected() {
        for (headers, body, expected) in [
            (
                "Content-Length: 2\r\nX-Request-ID: one\r\nX-Request-ID: two\r\n".to_owned(),
                b"{}".to_vec(),
                HttpError::InvalidResponse,
            ),
            (
                "Content-Length: 2\r\nCache-Control: no-store\r\nCache-Control: public\r\n"
                    .to_owned(),
                b"{}".to_vec(),
                HttpError::InvalidResponse,
            ),
            (
                "Content-Length: 9\r\n".to_owned(),
                b"{}".to_vec(),
                HttpError::InvalidResponse,
            ),
            (
                format!("Content-Length: {}\r\n", MAX_RESPONSE_BYTES + 1),
                Vec::new(),
                HttpError::ResponseTooLarge,
            ),
            (
                "Transfer-Encoding: chunked\r\n".to_owned(),
                format!(
                    "{:x}\r\n{}\r\n0\r\n\r\n",
                    MAX_RESPONSE_BYTES + 1,
                    "x".repeat(MAX_RESPONSE_BYTES + 1)
                )
                .into_bytes(),
                HttpError::ResponseTooLarge,
            ),
            (
                format!(
                    "Content-Length: 0\r\n{}",
                    (0..MAX_HEADER_FIELDS)
                        .map(|index| format!("X-Field-{index}: value\r\n"))
                        .collect::<String>()
                ),
                Vec::new(),
                HttpError::HeadersTooLarge,
            ),
            (
                format!(
                    "Content-Length: 0\r\nX-Pad: {}\r\n",
                    "a".repeat(MAX_HEADER_BYTES)
                ),
                Vec::new(),
                HttpError::HeadersTooLarge,
            ),
        ] {
            let (config, server) = fixture(
                move |mut stream| {
                    read_request(&mut stream).unwrap();
                    reply(&mut stream, 200, &headers, &body);
                },
                HOST,
            );
            let transport = HttpsTransport::new(config).unwrap();
            assert!(
                matches!(transport.get(PATH, None, Duration::from_secs(2), None), Err(error) if error == expected)
            );
            server.join().unwrap();
        }
    }

    #[test]
    fn cancellation_interrupts_waiting_for_headers_or_body_without_waiting_for_total_timeout() {
        for body_started in [false, true] {
            let (sent, received) = mpsc::channel();
            let (config, server) = fixture(
                move |mut stream| {
                    read_request(&mut stream).unwrap();
                    if body_started {
                        reply(&mut stream, 200, "Content-Length: 100\r\n", b"x");
                    }
                    sent.send(()).unwrap();
                    assert_client_closed(&mut stream);
                },
                HOST,
            );
            let cancellation = PredictionCancellation::default();
            let signal = cancellation.clone();
            let cancel = thread::spawn(move || {
                received.recv_timeout(Duration::from_secs(2)).unwrap();
                signal.cancel();
            });
            let transport = HttpsTransport::new(config).unwrap();
            let started = Instant::now();
            assert!(matches!(
                transport.get(PATH, None, Duration::from_secs(2), Some(&cancellation)),
                Err(HttpError::Cancelled)
            ));
            assert!(started.elapsed() < Duration::from_secs(1));
            cancel.join().unwrap();
            server.join().unwrap();
        }
    }

    fn assert_client_closed(stream: &mut TlsStream) {
        let mut byte = [0];
        match stream.read(&mut byte) {
            Ok(0) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::UnexpectedEof
                        | std::io::ErrorKind::ConnectionReset
                        | std::io::ErrorKind::ConnectionAborted
                ) => {}
            other => panic!("request termination did not close the fixture connection: {other:?}"),
        }
    }

    #[test]
    fn total_deadline_includes_stalled_response_body() {
        let (config, server) = fixture(
            |mut stream| {
                read_request(&mut stream).unwrap();
                reply(&mut stream, 200, "Content-Length: 100\r\n", b"x");
                assert_client_closed(&mut stream);
            },
            HOST,
        );
        let transport = HttpsTransport::new(config).unwrap();
        let started = Instant::now();
        assert!(matches!(
            transport.get(PATH, None, Duration::from_millis(200), None),
            Err(HttpError::Timeout)
        ));
        assert!(started.elapsed() < Duration::from_secs(1));
        server.join().unwrap();
    }

    #[test]
    fn request_body_limit_is_exactly_16_kib_in_both_json_and_form_modes() {
        assert_eq!(MAX_REQUEST_BYTES, 16 * 1024);
        for form in [false, true] {
            let (config, server) = fixture(
                |mut stream| {
                    let request = read_request(&mut stream).unwrap();
                    let split = request
                        .windows(4)
                        .position(|part| part == b"\r\n\r\n")
                        .unwrap();
                    assert_eq!(request.len() - split - 4, MAX_REQUEST_BYTES);
                    reply(&mut stream, 200, "Content-Length: 0\r\n", b"");
                },
                HOST,
            );
            let transport =
                HttpsTransport::new(config.with_discovered_endpoint("/oauth/token").unwrap())
                    .unwrap();
            let exact = vec![b'x'; MAX_REQUEST_BYTES];
            let response = if form {
                transport.post_form("/oauth/token", &exact, Duration::from_secs(2), None)
            } else {
                transport.post_json(
                    "/inference/v1/candidates",
                    &exact,
                    None,
                    None,
                    Duration::from_secs(2),
                    None,
                )
            }
            .unwrap();
            assert_eq!(response.status, 200);
            server.join().unwrap();
            // This origin is intentionally not contacted: the one-byte-over
            // request must fail before dispatch in both content-type modes.
            let transport = HttpsTransport::new(
                HttpsConfig::new("https://never-resolved.invalid")
                    .unwrap()
                    .with_discovered_endpoint("/oauth/token")
                    .unwrap(),
            )
            .unwrap();
            let over = vec![b'x'; MAX_REQUEST_BYTES + 1];
            let result = if form {
                transport.post_form("/oauth/token", &over, Duration::from_secs(1), None)
            } else {
                transport.post_json(
                    "/inference/v1/candidates",
                    &over,
                    None,
                    None,
                    Duration::from_secs(1),
                    None,
                )
            };
            assert!(matches!(result, Err(HttpError::InvalidRequest)));
        }
    }

    #[test]
    fn pre_cancel_bad_headers_and_unregistered_paths_are_rejected_before_io() {
        let config = HttpsConfig::new("https://never-resolved.invalid").unwrap();
        let transport = HttpsTransport::new(config).unwrap();
        let cancellation = PredictionCancellation::default();
        cancellation.cancel();
        assert!(matches!(
            transport.get(PATH, None, Duration::from_secs(1), Some(&cancellation)),
            Err(HttpError::Cancelled)
        ));
        assert!(matches!(
            transport.get("/not-registered", None, Duration::from_secs(1), None),
            Err(HttpError::InvalidEndpoint)
        ));
        assert!(matches!(
            transport.get(
                PATH,
                Some("synthetic\r\nheader"),
                Duration::from_secs(1),
                None
            ),
            Err(HttpError::InvalidHeader)
        ));
        assert!(matches!(
            transport.post_json(
                PATH,
                b"{}",
                None,
                Some("bad key"),
                Duration::from_secs(1),
                None
            ),
            Err(HttpError::InvalidHeader)
        ));
        assert!(matches!(
            transport.get(PATH, None, Duration::ZERO, None),
            Err(HttpError::Timeout)
        ));
    }
}
