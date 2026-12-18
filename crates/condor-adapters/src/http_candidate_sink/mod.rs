pub mod fake;

mod body;

use std::time::Duration;

use condor_engine::{Candidate, CandidateSink, CandidateSource, SubmitError};
use ureq::Agent;
use ureq::tls::TlsConfig;

const PATH: &str = "/ingestion/submit-candidates";
const TIMEOUT: Duration = Duration::from_secs(15);
const TOO_MANY_REQUESTS: u16 = 429;

/// `POST {base}/ingestion/submit-candidates` on `condor-backend`, JSON, no credentials, over
/// TLS (see `tls`). Never logs what it sends.
pub struct HttpCandidateSink {
    url: String,
    agent: Agent,
}

impl HttpCandidateSink {
    /// `base` comes from the build (`CONDOR_API_BASE`), e.g. `https://api.example.org`.
    pub fn new(base: &str) -> Self {
        let agent = Agent::config_builder()
            .tls_config(tls())
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .user_agent("condor-mobile")
            .build()
            .into();
        Self {
            url: format!("{}{PATH}", base.trim_end_matches('/')),
            agent,
        }
    }
}

/// The platform's TLS and trust store.
#[cfg(not(target_os = "android"))]
fn tls() -> TlsConfig {
    TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build()
}

/// rustls with the roots shipped in the library: Android's trust store is only reachable from Java.
#[cfg(target_os = "android")]
// ring is deprecated for lacking post-quantum, but aws-lc adds 1.4 MB per processor to the app.
#[allow(deprecated)]
fn tls() -> TlsConfig {
    // ureq takes the process's provider; an error only means one is already set.
    let _ = rustls::crypto::ring::default_provider().install_default();
    TlsConfig::default()
}

impl CandidateSink for HttpCandidateSink {
    fn submit(&mut self, source: CandidateSource, batch: &[Candidate]) -> Result<u32, SubmitError> {
        let mut response = self
            .agent
            .post(&self.url)
            .header("Content-Type", "application/json")
            .send(body::encode(source, batch))
            .map_err(|_| SubmitError::Unavailable)?;
        match response.status().as_u16() {
            200..=299 => Ok(response
                .body_mut()
                .read_to_string()
                .ok()
                .and_then(|text| body::accepted(&text))
                .unwrap_or_else(|| u32::try_from(batch.len()).unwrap_or(u32::MAX))),
            TOO_MANY_REQUESTS => Err(SubmitError::Unavailable),
            400..=499 => Err(SubmitError::Rejected),
            _ => Err(SubmitError::Unavailable),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;

    use condor_engine::Domain;

    use super::*;

    /// A one-request HTTP server on localhost: answers `status` and `reply`, and hands back
    /// the request line, the headers and the body it got.
    fn server(status: u16, reply: &'static str) -> (String, mpsc::Receiver<(String, String)>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let (sent, received) = mpsc::channel();
        thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                if line == "\r\n" {
                    break;
                }
                head.push_str(&line);
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let mut stream = stream;
            write!(
                stream,
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            )
            .unwrap();
            sent.send((head, String::from_utf8(body).unwrap())).unwrap();
        });
        (base, received)
    }

    fn batch() -> Vec<Candidate> {
        vec![Candidate::new(
            Domain::parse("tienda-nueva.test").unwrap(),
            None,
            1_797_171_900,
        )]
    }

    #[test]
    fn posts_the_contract_and_reads_how_many_were_accepted() {
        let (base, received) = server(
            200,
            r#"{"ok":true,"data":{"accepted":1},"error":null,"meta":{}}"#,
        );
        let mut sink = HttpCandidateSink::new(&format!("{base}/"));
        assert_eq!(sink.submit(CandidateSource::Browsing, &batch()), Ok(1));
        let (head, body) = received.recv().unwrap();
        assert!(head.starts_with("POST /ingestion/submit-candidates HTTP/1.1"));
        assert!(
            head.to_ascii_lowercase()
                .contains("content-type: application/json")
        );
        assert_eq!(
            body,
            r#"{"source":"browsing","items":[{"domain":"tienda-nueva.test","hour":"2026-12-13T14:00:00Z"}]}"#
        );
    }

    #[test]
    fn a_client_error_rejects_the_batch() {
        let (base, _received) = server(
            400,
            r#"{"ok":false,"data":null,"error":{"code":"invalid","message":"x"},"meta":{}}"#,
        );
        let mut sink = HttpCandidateSink::new(&base);
        assert_eq!(
            sink.submit(CandidateSource::Browsing, &batch()),
            Err(SubmitError::Rejected)
        );
    }

    #[test]
    fn too_many_requests_means_try_later() {
        let (base, _received) = server(
            429,
            r#"{"ok":false,"data":null,"error":{"code":"tooManyRequests","message":"x"},"meta":{}}"#,
        );
        let mut sink = HttpCandidateSink::new(&base);
        assert_eq!(
            sink.submit(CandidateSource::Browsing, &batch()),
            Err(SubmitError::Unavailable)
        );
    }

    #[test]
    fn a_server_error_means_try_later() {
        let (base, _received) = server(503, "");
        let mut sink = HttpCandidateSink::new(&base);
        assert_eq!(
            sink.submit(CandidateSource::Browsing, &batch()),
            Err(SubmitError::Unavailable)
        );
    }

    #[test]
    fn no_server_means_try_later() {
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let mut sink = HttpCandidateSink::new(&format!("http://127.0.0.1:{port}"));
        assert_eq!(
            sink.submit(CandidateSource::Browsing, &batch()),
            Err(SubmitError::Unavailable)
        );
    }
}
