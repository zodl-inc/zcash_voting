//! Remote client library for the Zally vote commitment tree.
//!
//! Provides [`HttpTreeSyncApi`] — an HTTP implementation of the
//! [`TreeSyncApi`](vote_commitment_tree::TreeSyncApi) trait that connects to
//! a running Zally chain node's REST API.
//!
//! The program `vote-tree-cli`, in its own package, and `zcash_voting` use
//! this library.

#[cfg(feature = "http")]
pub mod http_sync_api;
pub mod transport;
#[cfg(feature = "http")]
pub mod types;
