//! The voting curve that the selected backend provides, and the tree types at
//! that curve.

/// The curve that this crate uses wherever a tree or PIR type is generic.
pub(crate) type SelectedCurve = voting_crypto_deps::Pallas;

pub(crate) type HttpTreeSyncApi =
    vote_commitment_tree_client::http_sync_api::HttpTreeSyncApi<SelectedCurve>;
pub(crate) type MemoryTreeServer = vote_commitment_tree::MemoryTreeServer<SelectedCurve>;
pub(crate) type MerkleHashVote = vote_commitment_tree::MerkleHashVote<SelectedCurve>;
pub(crate) type MerklePath = vote_commitment_tree::MerklePath<SelectedCurve>;
pub(crate) type TreeClient = vote_commitment_tree::TreeClient<SelectedCurve>;
