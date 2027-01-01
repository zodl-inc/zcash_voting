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
async fn an_app_can_install_its_provider_after_voting_started() {
    groups_offered_by_transport(&HyperTransport::new()).await;
    groups_offered_by_lightwalletd_channel().await;

    let installed = CryptoProvider {
        kx_groups: vec![ring::kx_group::SECP384R1],
        ..ring::default_provider()
    }
    .install_default();

    assert!(installed.is_ok(), "voting installed a provider first");
    assert_eq!(
        groups_offered_by_transport(&HyperTransport::new()).await,
        [NamedGroup::secp384r1]
    );
    assert_eq!(
        groups_offered_by_lightwalletd_channel().await,
        [NamedGroup::secp384r1]
    );
}
