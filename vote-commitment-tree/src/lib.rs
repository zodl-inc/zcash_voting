//! Append-only Poseidon Merkle tree for the Vote Commitment Tree (Gov Steps V1).
//!
//! This tree holds both **Vote Authority Notes (VANs)** and **Vote Commitments (VCs)** as leaves.
//! Domain separation (DOMAIN_VAN / DOMAIN_VC) is applied when *constructing* leaf values
//! (in circuits / chain); this crate stores and hashes already-committed field elements.
//!
//! Insertion order (per cosmos-sdk-messages-spec):
//! - `MsgDelegateVote` → append 1 leaf (VAN)
//! - `MsgCastVote` → append 2 leaves (new VAN, then VC)
//!
//! ## Architecture
//!
//! The crate is split into server and client layers with a sync API boundary:
//!
//! - **Shared types** ([`MerkleHashVote`], [`Anchor`], [`MerklePath`]) — used by both sides.
//! - **[`TreeServer`]** — authoritative full tree: append, checkpoint, serve data via [`TreeSyncApi`].
//! - **[`TreeClient`]** — sparse tree: sync from server, mark positions, generate witnesses.
//! - **[`TreeSyncApi`]** — trait defining the communication boundary (in-process for POC,
//!   maps to Cosmos SDK endpoints in production).
//!
//! The tree types are generic over the voting curve `C`. The caller chooses a type that
//! implements [`voting_traits::VotingCurve`].
//!
//! Built on `incrementalmerkletree` / `shardtree` (same crates that back Orchard's
//! note commitment tree), with two substitutions:
//! - **Hash:** Poseidon (no layer tagging) instead of Sinsemilla
//! - **Empty leaf:** `poseidon_hash(0, 0)` instead of the field element 2

// -- Modules ---------------------------------------------------------------

mod anchor;
pub mod client;
mod hash;
pub mod kv_shard_store;
pub mod memory_server;
mod path;
pub mod serde;
pub mod server;
pub mod sync_api;

// -- Re-exports (public API) -----------------------------------------------

/// The tree API used by this crate, independent of the selected Orchard backend.
pub use incrementalmerkletree;

pub use anchor::Anchor;
pub use client::{SyncError, SyncLimits, TreeClient};
pub use hash::{MerkleHashVote, TREE_CAPACITY, TREE_DEPTH};
pub use path::{MerklePath, MERKLE_PATH_BYTES};
pub use server::{AppendFromKvError, MemoryTreeServer, SyncableServer, TreeServer};
pub use sync_api::TreeSyncApi;

// -- Shared utilities ------------------------------------------------------

use imt_tree::hasher::PoseidonHasher;
use voting_traits::VotingCurve;

/// Domain tag for Vote Commitments (matches `orchard::vote_proof::circuit::DOMAIN_VC`).
pub const DOMAIN_VC: u64 = 1;

/// Poseidon hash of two field elements (delegates to imt-tree for circuit consistency).
///
/// The caller names the curve, as in `poseidon_hash::<Curve>(left, right)`.
#[inline]
pub fn poseidon_hash<C: VotingCurve>(left: C::Base, right: C::Base) -> C::Base {
    imt_tree::poseidon_hash::<C>(left, right)
}

/// Poseidon hash of six field elements (`ConstantLength<6>`, width 3, rate 2).
///
/// The caller names the curve, as in `poseidon_hash_6::<Curve>(a, b, c, d, e, f)`.
pub fn poseidon_hash_6<C: VotingCurve>(
    a: C::Base,
    b: C::Base,
    c: C::Base,
    d: C::Base,
    e: C::Base,
    f: C::Base,
) -> C::Base {
    PoseidonHasher::<C>::new().hash_fixed([a, b, c, d, e, f])
}
