use crate::backend::zcash_protocol::{
    consensus::{BlockHeight, NetworkUpgrade, Parameters},
    zip315::{Epoch, Parameters as _},
};

use super::Network;

#[test]
fn the_epoch_follows_the_activation_heights() {
    for (network, height, epoch) in [
        (Network::Mainnet, 419_199, None),
        (Network::Mainnet, 419_200, Some(Epoch::Zip205)),
        (Network::Mainnet, 1_687_104, Some(Epoch::Zip252)),
        (Network::Mainnet, 3_684_999, Some(Epoch::Zip252)),
        (Network::Mainnet, 3_685_000, Some(Epoch::Zip219)),
        (Network::Testnet, 4_726_000, Some(Epoch::Zip219)),
        (Network::Regtest, 0, None),
        (Network::Regtest, 1, Some(Epoch::Zip252)),
        (Network::Regtest, u32::MAX, Some(Epoch::Zip252)),
    ] {
        assert_eq!(
            network.epoch(BlockHeight::from_u32(height)),
            epoch,
            "{network:?} at {height}"
        );
    }
}

/// The regtest epochs are written out, so a change of these heights has to
/// change them too.
#[test]
fn regtest_starts_with_unified_addresses_and_has_no_nu8() {
    let height_of = |upgrade| Network::Regtest.activation_height(upgrade);

    assert_eq!(
        height_of(NetworkUpgrade::Sapling),
        height_of(NetworkUpgrade::Nu5)
    );
    assert_eq!(height_of(NetworkUpgrade::Nu8), None);
}
