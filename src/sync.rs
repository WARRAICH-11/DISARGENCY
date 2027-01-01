//! One explicit two-way exchange. Tokens stay in HTTPS headers and are never
//! forwarded on redirects. The endpoint must enforce conditional object writes.
use super::*;
use std::time::Duration;
const MAX: u64 = 16 * 1024 * 1024;
impl Vault {
    pub fn sync(&mut self, url: &str, token: &str, secret: &str) -> Result<usize> {
        let uri: ureq::http::Uri = url.parse().map_err(|_| anyhow!("Invalid server address"))?;
        ensure!(
            uri.scheme_str() == Some("https")
                && uri.host().is_some()
                && !url.contains(['@', '#', '?'])
                && uri.path() != "/",
            "Use a dedicated HTTPS object URL without credentials or parameters"
        );
        ensure!(
            !token.is_empty() && token.bytes().all(|b| b.is_ascii_graphic()),
            "Enter a device token"
        );
        ensure!(
            secret.chars().count() >= 12,
            "Use at least 12 characters for the shared transfer password"
        );
        self.check_transfer_password(secret)?;
        let agent = client(40);
        self.exchange(&agent, url, token, secret)
    }

    fn exchange(
        &mut self,
        agent: &ureq::Agent,
        url: &str,
        token: &str,
        secret: &str,
    ) -> Result<usize> {
        let bearer = format!("Bearer {token}");
        let mut response = agent
            .get(url)
            .header("Authorization", &bearer)
            .header("Cache-Control", "no-store")
            .call()
            .map_err(|_| anyhow!("Secure connection failed. Check the network and endpoint"))?;
        let (header, value, added) = match response.status().as_u16() {
            404 => ("If-None-Match", "*".to_owned(), 0),
            200 => {
                let tag = response
                    .headers()
                    .get("etag")
                    .and_then(|s| s.to_str().ok())
                    .unwrap_or("");
                ensure!(
                    tag.len() > 2
                        && tag.starts_with('"')
                        && tag.ends_with('"')
                        && !tag[1..tag.len() - 1].contains('"'),
                    "A strong ETag is required"
                );
                let tag = tag.to_owned();
                let bytes = response.body_mut().with_config().limit(MAX).read_to_vec()?;
                ("If-Match", tag, self.import_bytes(&bytes, secret)?)
            }
            n => anyhow::bail!("Server refused download ({n})"),
        };
        let body = self.bundle(secret)?;
        ensure!(body.len() as u64 <= MAX, "Snapshot exceeds 16 MiB");
        let result = agent
            .put(url)
            .header("Authorization", &bearer)
            .header(header, value.as_str())
            .header("Content-Type", "application/octet-stream")
            .send(body.as_slice())
            .map_err(|_| anyhow!("Upload unconfirmed. Retry to merge again"))?;
        match result.status().as_u16() {
            200 | 201 | 204 => Ok(added),
            412 => anyhow::bail!("Concurrent update. Retry to merge before publishing"),
            n => anyhow::bail!("Upload failed ({n}). Imported notes remain local"),
        }
    }
}

pub(crate) fn client(timeout: u64) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .unversioned_rustls_crypto_provider(std::sync::Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(timeout)))
        .build()
        .new_agent()
}

#[cfg(test)]
mod transport_tests {
    use super::*;

    // The fixture creates one local TLS endpoint and trusts its temporary
    // certificate for this isolated agent only. Production uses WebPKI roots.
    #[test]
    fn encrypted_https_exchange() -> Result<()> {
        let mut a = Vault::unlock(":memory:", "test local password A")?;
        let key = "independent test transfer password";
        for url in [
            "http://localhost/test",
            "https://user@localhost/test",
            "https://localhost/test?token=in-url",
            "https://localhost/",
        ] {
            assert!(a.sync(url, "active", key).is_err());
        }
        assert!(a.sync("https://localhost/test", "", key).is_err());
        let Ok(url) = std::env::var("FIELD_TEST_LOOPBACK_URL") else {
            // Invoked by tests/https_test.py, which owns the ephemeral server.
            return Ok(());
        };
        ensure!(url.starts_with("https://localhost:"), "Loopback only");
        let pem = fs::read(std::env::var("FIELD_TEST_LOOPBACK_CERT")?)?;
        let cert = ureq::tls::Certificate::from_pem(&pem)?;
        let tls = ureq::tls::TlsConfig::builder()
            .unversioned_rustls_crypto_provider(std::sync::Arc::new(
                rustls::crypto::ring::default_provider(),
            ))
            .root_certs(ureq::tls::RootCerts::new_with_certs(&[cert]))
            .build();
        let agent = ureq::Agent::config_builder()
            .tls_config(tls)
            .https_only(true)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(10)))
            .proxy(None)
            .build()
            .new_agent();
        let mut b = Vault::unlock(":memory:", "test local password B")?;
        for (db, text) in [(&mut a, "پانی"), (&mut b, "ماء")] {
            db.save(Note {
                concern: text.into(),
                reviewed: true,
                ..Default::default()
            })?;
        }
        assert_eq!(a.exchange(&agent, &url, "active", key)?, 0);
        assert!(b.exchange(&agent, &url, "revoked", key).is_err());
        assert!(
            b.exchange(&agent, &url, "active", "wrong test transfer password")
                .is_err()
        );
        assert_eq!(b.list()?.len(), 1);
        assert_eq!(b.exchange(&agent, &url, "active", key)?, 1);
        assert_eq!(a.exchange(&agent, &url, "active", key)?, 1);
        assert_eq!(b.exchange(&agent, &url, "active", key)?, 0);
        assert_eq!(a.list()?.len(), 2);
        Ok(())
    }
}
