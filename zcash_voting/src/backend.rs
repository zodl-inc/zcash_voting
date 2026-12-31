//! Selected wallet and proving crates.
//!
//! Exactly one crate feature selects the concrete dependency family. This
//! module re-exports that family's crates under stable internal names so the
//! rest of the implementation remains backend-agnostic.

pub use voting_crypto_deps::{halo2_gadgets, halo2_proofs, pasta_curves};
pub use zakura_wallet_lib::{
    client_backend as zcash_client_backend, client_sqlite as zcash_client_sqlite,
    keys as zcash_keys, orchard, pczt, primitives as zcash_primitives,
};

#[cfg(feature = "lrz")]
pub use ::lrz_zcash_protocol as zcash_protocol;
#[cfg(feature = "zakura")]
pub use ::zcash_protocol;

/// The network parameters that reading a wallet database takes on the selected
/// backend.
///
/// Each function of this crate that takes a `WalletDb` has this bound on the
/// network of the database, so host code that is generic over it can call voting
/// on either backend. It has no methods, and no one implements it by hand: every
/// type with the traits below has it.
///
/// On this backend, `lrz`, a network type implements `consensus::Parameters`
/// and `zip315::Parameters`, both of [`zcash_protocol`]. The second one says
/// which defaults a wallet applies to a new address at a block height, and
/// `WalletDb` reads and writes a wallet only with it. [`crate::Network`] and
/// the networks of `zcash_protocol` have both.
#[cfg(feature = "lrz")]
pub trait WalletParameters:
    zcash_protocol::consensus::Parameters + zcash_protocol::zip315::Parameters
{
}

#[cfg(feature = "lrz")]
impl<P> WalletParameters for P where
    P: zcash_protocol::consensus::Parameters + zcash_protocol::zip315::Parameters
{
}

/// The network parameters that reading a wallet database takes on the selected
/// backend.
///
/// Each function of this crate that takes a `WalletDb` has this bound on the
/// network of the database, so host code that is generic over it can call voting
/// on either backend. It has no methods, and no one implements it by hand: every
/// type with the trait below has it.
///
/// On this backend, `zakura`, a network type implements
/// `consensus::Parameters` of [`zcash_protocol`]. The `lrz` backend requires
/// `zip315::Parameters` as well. [`crate::Network`] and the networks of
/// `zcash_protocol` have what the backend requires.
#[cfg(feature = "zakura")]
pub trait WalletParameters: zcash_protocol::consensus::Parameters {}

#[cfg(feature = "zakura")]
impl<P> WalletParameters for P where P: zcash_protocol::consensus::Parameters {}

/// Builds a non-expiring unified address containing only the supplied Orchard receiver.
pub(crate) fn orchard_unified_address(
    receiver: orchard::Address,
) -> Option<zcash_keys::address::UnifiedAddress> {
    #[cfg(feature = "zakura")]
    {
        zcash_keys::address::UnifiedAddress::from_receivers(Some(receiver), None, None)
    }
    #[cfg(feature = "lrz")]
    {
        zcash_keys::address::UnifiedAddress::from_receivers(Some(receiver), None, None, None, None)
    }
}

/// Returns the canonical 32-byte scalar encoding of a PCZT spend-authorization randomizer.
pub(crate) fn spend_auth_randomizer_bytes(
    randomizer: &voting_crypto_deps::SpendAuthRandomizer,
) -> [u8; 32] {
    #[cfg(feature = "zakura")]
    {
        randomizer.to_bytes()
    }
    #[cfg(feature = "lrz")]
    {
        use pasta_curves::group::ff::PrimeField;
        randomizer.to_repr()
    }
}

/// Encodes a viewing key for the selected network, returning unsupported encodings to callers.
pub(crate) fn encode_full_viewing_key<P: zcash_protocol::consensus::Parameters>(
    key: &zcash_keys::keys::UnifiedFullViewingKey,
    network: &P,
) -> Result<String, crate::types::VotingError> {
    #[cfg(feature = "zakura")]
    {
        Ok(key.encode(network))
    }
    #[cfg(feature = "lrz")]
    {
        key.encode(network)
            .map_err(|error| crate::types::VotingError::InvalidInput {
                message: format!("Cannot encode the unified full viewing key: {error:?}"),
            })
    }
}

/// Starts the Redactor role, returning PCZTs the LRZ backend rejects to callers.
///
/// The LRZ role checks the transaction-wide invariants of the PCZT; the Zakura role
/// accepts every parsed PCZT.
pub(crate) fn pczt_redactor(
    pczt: pczt::Pczt,
) -> Result<pczt::roles::redactor::Redactor, crate::types::VotingError> {
    #[cfg(feature = "zakura")]
    {
        Ok(pczt::roles::redactor::Redactor::new(pczt))
    }
    #[cfg(feature = "lrz")]
    {
        pczt::roles::redactor::Redactor::new(pczt).map_err(|error| {
            crate::types::VotingError::InvalidInput {
                message: format!("PCZT is invalid for redaction: {error:?}"),
            }
        })
    }
}

/// Starts the Updater role on a PCZT that a test built.
#[cfg(test)]
pub(crate) fn pczt_updater(pczt: pczt::Pczt) -> pczt::roles::updater::Updater {
    #[cfg(feature = "zakura")]
    {
        pczt::roles::updater::Updater::new(pczt)
    }
    #[cfg(feature = "lrz")]
    {
        pczt::roles::updater::Updater::new(pczt).expect("a test PCZT is valid")
    }
}
