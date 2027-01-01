//! The provider is process-wide, so this file holds a single test.

use std::time::Duration;

use rustls::crypto::{ring, CryptoProvider};
use zcash_voting::{DirectRoute, HelperTransport, HelperTransportError, HyperTransport, RouteHttp};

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

    // `Transport` is the class that lets a submission be repeated: the request
    // never left. The other classes would mean that it may have.
    let HelperTransportError::Transport(message) = error else {
        panic!("not a failure before dispatch: {error:?}");
    };
    assert!(message.contains("no usable cipher suites"), "{message}");

    // Such a route sets up no connection, so a failure that arrives late is
    // not an expired connection budget, and must not be repeated as one.
    assert!(!DirectRoute::new().enforces_connect_timeout());
}
