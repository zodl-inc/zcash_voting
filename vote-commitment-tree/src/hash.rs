//! Vote commitment tree hash types: [`MerkleHashVote`] and tree constants.
//!
//! These types are shared between the server and client sides of the vote commitment tree.

use std::iter;

use ff::{Field as _, PrimeField as _};
use incrementalmerkletree::{Hashable, Level};
use voting_traits::VotingCurve;

use crate::poseidon_hash;

/// Fixed depth of the Vote Commitment Tree (2^24 ≈ 16.7M leaf capacity).
///
/// Reduced from Zcash's depth 32 (~4.3B) because governance voting produces
/// far fewer leaves than a full shielded pool. Each voter generates 1 leaf per
/// delegation + 2 per vote, so even 10K voters × 50 proposals = ~1M leaves per
/// round — well within 2^24. This saves 8 Poseidon hashes per ZKP proof
/// (~2,000 fewer constraints) and shrinks Merkle paths from 1,028 to 772 bytes.
pub const TREE_DEPTH: usize = 24;

/// Number of leaves addressable by the Vote Commitment Tree.
///
/// Valid zero-based leaf positions are strictly less than this capacity.
pub const TREE_CAPACITY: u64 = 1 << TREE_DEPTH;

/// Shard height for the underlying `ShardTree` (each shard covers 2^4 = 16 leaves).
pub(crate) const SHARD_HEIGHT: u8 = 4;

/// Maximum number of checkpoints retained by the tree.
pub(crate) const MAX_CHECKPOINTS: usize = 1000;

/// The roots of empty subtrees at each level, from a leaf to the whole tree.
///
/// The root at level 0 is `poseidon_hash(0, 0)`. Each other root is the hash of
/// two copies of the root one level below.
fn empty_roots<C: VotingCurve>() -> &'static [C::Base] {
    C::vote_tree_empty_roots().get_or_init(|| {
        iter::successors(
            Some(poseidon_hash::<C>(C::Base::ZERO, C::Base::ZERO)),
            |root| Some(poseidon_hash::<C>(*root, *root)),
        )
        .take(TREE_DEPTH + 1)
        .collect()
    })
}

// ---------------------------------------------------------------------------
// MerkleHashVote
// ---------------------------------------------------------------------------

/// Leaf and internal node digest for the vote commitment tree.
///
/// Wraps an element of the base field of the curve `C`. Implements `Hashable` so it plugs
/// directly into `incrementalmerkletree` / `shardtree`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MerkleHashVote<C: VotingCurve>(pub(crate) C::Base);

impl<C: VotingCurve> MerkleHashVote<C> {
    /// Create a digest from a raw field element (e.g. a VAN or VC commitment).
    pub fn from_fp(value: C::Base) -> Self {
        MerkleHashVote(value)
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
    pub fn from_bytes(bytes: &[u8; 32]) -> Option<Self> {
        Option::from(C::Base::from_repr(*bytes).map(MerkleHashVote))
    }
}

impl<C: VotingCurve> Hashable for MerkleHashVote<C> {
    fn empty_leaf() -> Self {
        MerkleHashVote(poseidon_hash::<C>(C::Base::ZERO, C::Base::ZERO))
    }

    /// Poseidon(left, right) — no layer tagging (unlike Orchard's Sinsemilla
    /// which prepends the level index).
    fn combine(_level: Level, left: &Self, right: &Self) -> Self {
        MerkleHashVote(poseidon_hash::<C>(left.0, right.0))
    }

    fn empty_root(level: Level) -> Self {
        MerkleHashVote(empty_roots::<C>()[usize::from(level)])
    }
}
