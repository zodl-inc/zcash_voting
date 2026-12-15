//! Snapshot branch IDs that select Ironwood voting notes.

use super::super::*;

#[cfg(feature = "lrz")]
#[test]
fn nu8_is_inactive_on_regtest_and_selects_ironwood() {
    use crate::backend::zcash_protocol::consensus::{NetworkUpgrade, Parameters};
    use crate::types::Network;

    assert_eq!(
        Network::Regtest.activation_height(NetworkUpgrade::Nu8),
        None
    );
    let protocol = VotingShieldedProtocol::for_branch_id(BranchId::Nu8).unwrap();
    assert_eq!(protocol, VotingShieldedProtocol::Ironwood);
    assert_eq!(protocol.bundle_version(), BundleVersion::ironwood_v3());
    assert_eq!(protocol.note_version(), NoteVersion::V3);
}

/// A snapshot height on the NU8 branch of a network that activates NU8 selects Ironwood.
#[cfg(feature = "lrz")]
#[test]
fn a_testnet_height_on_the_nu8_branch_selects_ironwood() {
    use crate::backend::zcash_protocol::consensus::{NetworkUpgrade, Parameters};
    use crate::types::Network;

    let nu8 = Network::Testnet
        .activation_height(NetworkUpgrade::Nu8)
        .expect("Testnet activates NU8");
    assert_eq!(BranchId::for_height(&Network::Testnet, nu8), BranchId::Nu8);
    assert_eq!(
        VotingShieldedProtocol::for_height(&Network::Testnet, nu8).unwrap(),
        VotingShieldedProtocol::Ironwood
    );
}

#[test]
fn accepts_nu6_3_and_nu7_ironwood_branches() {
    for branch_id in [BranchId::Nu6_3, BranchId::Nu7] {
        let protocol = VotingShieldedProtocol::for_branch_id(branch_id).unwrap();
        assert_eq!(protocol, VotingShieldedProtocol::Ironwood);
        assert_eq!(protocol.bundle_version(), BundleVersion::ironwood_v3());
        assert_eq!(protocol.note_version(), NoteVersion::V3);
    }

    for branch_id in [BranchId::Nu6_2, BranchId::Sapling] {
        let err = VotingShieldedProtocol::for_branch_id(branch_id).unwrap_err();
        assert!(
            matches!(err, VotingError::InvalidInput { .. }),
            "unexpected error for {branch_id:?}: {err:?}"
        );
    }
}
