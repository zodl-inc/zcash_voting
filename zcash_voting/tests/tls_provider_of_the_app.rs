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
async fn the_transport_uses_the_apps_provider() {
    // `ring`'s own provider offers three groups, so one alone is recognisable.
    CryptoProvider {
        kx_groups: vec![ring::kx_group::SECP384R1],
        ..ring::default_provider()
    }
    .install_default()
    .unwrap();

    assert_eq!(
        groups_offered_by_transport(&HyperTransport::new()).await,
        [NamedGroup::secp384r1]
    );
    assert_eq!(
        groups_offered_by_lightwalletd_channel().await,
        [NamedGroup::secp384r1]
    );
}
