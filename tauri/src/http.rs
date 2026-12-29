use std::sync::{Arc, OnceLock};

/// The version of the app for the `User-Agent` header, after [`set_app_version()`].
static APP_VERSION: OnceLock<String> = OnceLock::new();

/// Sets the version of the app that all later clients send in the `User-Agent` header.
///
/// Only the first call has an effect. Without a call, as in unit tests, the clients send the
/// version of this crate, which is `0.0.0` in all builds.
pub fn set_app_version(version: String) {
    APP_VERSION.get_or_init(|| version);
}

/// Returns the `User-Agent` header, which gives server operators the app version and a contact link.
///
/// It does not contain the platform or the device, to protect the privacy of the pilot.
fn user_agent(version: &str) -> String {
    format!("Updraft/{version} (+https://github.com/Turbo87/updraft)")
}

/// Returns a client builder that identifies the app in the `User-Agent` header and trusts the
/// bundled Mozilla root certificates.
///
/// The certificate verifier of the platform would need a setup through the JVM on Android.
pub fn client() -> reqwest::ClientBuilder {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    let provider = rustls::crypto::aws_lc_rs::default_provider();
    let tls = rustls::ClientConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .expect("`aws-lc-rs` supports the default TLS versions")
        .with_root_certificates(roots)
        .with_no_client_auth();
    let version = APP_VERSION.get().map_or(env!("CARGO_PKG_VERSION"), |v| v);
    reqwest::Client::builder()
        .use_preconfigured_tls(tls)
        .user_agent(user_agent(version))
}

pub async fn read_bounded_body(
    mut response: reqwest::Response,
    limit: usize,
    limit_message: &'static str,
) -> anyhow::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        anyhow::ensure!(bytes.len() + chunk.len() <= limit, limit_message);
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use flate2::{Compression, write::GzEncoder};
    use std::io::Write;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn chunked_response(body: &'static [u8]) -> reqwest::Response {
        let (_, response) = exchange("Transfer-Encoding: chunked", body.to_vec()).await;
        response
    }

    async fn exchange(header: &str, body: Vec<u8>) -> (String, reqwest::Response) {
        let head = format!("HTTP/1.1 200 OK\r\n{header}\r\nConnection: close\r\n\r\n");
        let listener = assert_ok!(tokio::net::TcpListener::bind("127.0.0.1:0").await);
        let address = assert_ok!(listener.local_addr());
        let server = tokio::spawn(async move {
            let (mut stream, _) = assert_ok!(listener.accept().await);
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(assert_ok!(stream.read_u8().await));
            }
            assert_ok!(stream.write_all(head.as_bytes()).await);
            assert_ok!(stream.write_all(&body).await);
            assert_ok!(String::from_utf8(request))
        });
        let url = format!("http://{address}/");
        let response = assert_ok!(assert_ok!(client().build()).get(url).send().await);
        (assert_ok!(server.await), response)
    }

    #[tokio::test]
    async fn identifies_the_app_in_each_request() {
        let (request, _) = exchange("Content-Length: 0", Vec::new()).await;
        let user_agent = request
            .lines()
            .find_map(|line| line.strip_prefix("user-agent: "));
        let expected = "Updraft/0.0.0 (+https://github.com/Turbo87/updraft)";
        claims::assert_some_eq!(user_agent, expected);
    }

    #[test]
    fn names_the_commit_of_a_nightly_build() {
        assert_eq!(
            user_agent("0.0.0-nightly.20261222+76b4eac"),
            "Updraft/0.0.0-nightly.20261222+76b4eac (+https://github.com/Turbo87/updraft)"
        );
    }

    #[tokio::test]
    async fn bounds_the_accumulated_body_across_chunks() {
        for limit in [3, 4, 5] {
            let response = chunked_response(b"2\r\nab\r\n2\r\ncd\r\n0\r\n\r\n").await;
            let result = read_bounded_body(response, limit, "Too many bytes").await;
            if limit < 4 {
                assert_eq!(assert_err!(result).to_string(), "Too many bytes");
            } else {
                assert_eq!(assert_ok!(result), b"abcd");
            }
        }
    }

    #[tokio::test]
    async fn rejects_incomplete_bodies_instead_of_returning_partial_bytes() {
        let response = chunked_response(b"2\r\nab\r\n2\r\nc").await;
        let error = assert_err!(read_bounded_body(response, 4, "Too many bytes").await);
        claims::assert_some!(error.downcast_ref::<reqwest::Error>());
    }

    #[tokio::test]
    async fn requests_gzip_and_bounds_the_decompressed_body() {
        let body = vec![b' '; 100_000];
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        assert_ok!(encoder.write_all(&body));
        let compressed = assert_ok!(encoder.finish());
        claims::assert_lt!(compressed.len(), 1_000);

        for limit in [body.len() - 1, body.len()] {
            let (request, response) = exchange("Content-Encoding: gzip", compressed.clone()).await;
            assert!(request.contains("accept-encoding: gzip\r\n"), "{request}");
            let result = read_bounded_body(response, limit, "Too many bytes").await;
            if limit < body.len() {
                assert_eq!(assert_err!(result).to_string(), "Too many bytes");
            } else {
                assert_eq!(assert_ok!(result), body);
            }
        }
    }
}
