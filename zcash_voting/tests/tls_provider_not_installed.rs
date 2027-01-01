//! The provider is process-wide, so this file holds a single test.

#[path = "support/client_hello.rs"]
mod client_hello;

use client_hello::{groups_offered_by_lightwalletd_channel, groups_offered_by_transport};
use rustls::{
    crypto::{ring, CryptoProvider},
    NamedGroup,
};
use zcash_voting::HyperTransport;

#[tokio::test]
async fn starting_the_transport_installs_no_provider() {
    let ring_groups: Vec<NamedGroup> = ring::default_provider()
        .kx_groups
        .iter()
        .map(|group| group.name())
        .collect();

    let transport = HyperTransport::new();
    assert!(
        CryptoProvider::get_default().is_none(),
        "building the transport installed a provider"
    );

    assert_eq!(groups_offered_by_transport(&transport).await, ring_groups);
    assert!(
        CryptoProvider::get_default().is_none(),
        "an HTTPS request installed a provider"
    );

    assert_eq!(groups_offered_by_lightwalletd_channel().await, ring_groups);
    assert!(
        CryptoProvider::get_default().is_none(),
        "opening a lightwalletd channel installed a provider"
    );
}
