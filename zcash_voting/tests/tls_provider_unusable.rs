//! The provider is process-wide, so this file holds a single test.

use std::time::Duration;

use rustls::crypto::{ring, CryptoProvider};
use zcash_voting::{HelperTransport, HyperTransport};

#[tokio::test]
async fn an_unusable_provider_of_the_app_fails_the_request() {
    CryptoProvider {
        cipher_suites: Vec::new(),
        ..ring::default_provider()
    }
    .install_default()
    .unwrap();

    let error = HelperTransport::get(
        &HyperTransport::new(),
        "https://helper.example",
        Duration::from_secs(1),
    )
    .await
    .expect_err("no TLS connection is possible without a cipher suite");

    assert!(
        error.to_string().contains("no usable cipher suites"),
        "{error}"
    );
}
