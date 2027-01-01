//! Checked by the compiler: a client that opens its wallet database with
//! [`Network`] can create an account in it on the selected backend.

use rusqlite::Connection;
use voting_crypto_deps::rand::rngs::OsRng;

use crate::backend::{
    zcash_client_backend::data_api::WalletWrite,
    zcash_client_sqlite::{util::SystemClock, WalletDb},
    WalletParameters,
};

use super::Network;

const fn creates_accounts<W: WalletWrite>() {}
const fn reads_wallets<P: WalletParameters>() {}

const _: () = creates_accounts::<WalletDb<Connection, Network, SystemClock, OsRng>>();
const _: () = reads_wallets::<Network>();
