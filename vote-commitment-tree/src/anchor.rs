//! Anchor type for committed vote commitment tree roots.

use ff::PrimeField as _;
use incrementalmerkletree::{Hashable, Level};
use voting_traits::VotingCurve;

use crate::hash::{MerkleHashVote, TREE_DEPTH};

// ---------------------------------------------------------------------------
// Anchor
// ---------------------------------------------------------------------------

/// A committed vote commitment tree root at a specific block height.
///
/// This is the value that ZKP #2 and ZKP #3 verify Merkle inclusion proofs
/// against. It is an element of the base field of the curve `C`.
#[derive(Eq, PartialEq, Clone, Copy, Debug)]
pub struct Anchor<C: VotingCurve>(C::Base);

impl<C: VotingCurve> From<MerkleHashVote<C>> for Anchor<C> {
    fn from(hash: MerkleHashVote<C>) -> Self {
        Anchor(hash.0)
    }
}

impl<C: VotingCurve> Anchor<C> {
    /// Create an anchor from a raw field element.
    pub fn from_fp(value: C::Base) -> Self {
        Anchor(value)
    }

    /// The anchor of the empty vote commitment tree.
    pub fn empty_tree() -> Self {
        Anchor(MerkleHashVote::<C>::empty_root(Level::from(TREE_DEPTH as u8)).0)
    }

    /// Extract the inner field element.
    pub fn inner(&self) -> C::Base {
        self.0
    }

    /// Serialize to canonical 32-byte little-endian representation.
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_repr()
    }

    /// Deserialize from 32 bytes. Returns `None` for non-canonical encodings.
    pub fn from_bytes(bytes: [u8; 32]) -> Option<Self> {
        Option::from(C::Base::from_repr(bytes).map(Anchor))
    }
}
