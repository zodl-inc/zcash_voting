# Migrating from 5.2 to 5.3

Version 5.3 keeps the 5.2 voting lifecycle, wire formats, vote-tree encoding,
voting-sidecar schema, and Rust 1.97 minimum. It moves the wallet facade from
`zakura-wallet-lib 0.1.0-rc9.2` to `0.1.0-rc9.6`, which raises the minimum
wallet crate versions on both backends. Read the section for your backend.

This branch goes further than release 5.3.0 on both backends. Its package version
stays `5.3.0`, so a client selects the branch with a `[patch.crates-io]` entry
for `zcash_voting`. Start with [Patch entries to copy](#patch-entries-to-copy).

## Patch entries to copy

Cargo does not apply the patches of a dependency. A client copies the three
entries of the `[patch.crates-io]` section in this workspace's root `Cargo.toml`
into its own workspace root, with the same commits, and adds its own entry for
`zcash_voting`. The entries are the same for the default Zakura backend, for
`lrz` and for a client that offers a choice of both:

| Entries | What a client does |
| --- | --- |
| `voting-circuits`, `voting-crypto-deps`, `zakura-wallet-lib` | copies them |
| Every crate of zakura-wallet-libraries that the client names itself, for example `zakura-client-backend`, `zakura-client-sqlite` or `zakura-pczt` | adds an entry with the commit of `zakura-wallet-lib` |

`zcash_voting` requires `rusqlite 0.42`. A dependency graph links one SQLite, and
the published `zakura-wallet-lib 0.1.0-rc9.6` leads to `rusqlite` 0.37 with both
backends. So the entries are not optional:

- without them, Cargo finds no version of `libsqlite3-sys` that fits and stops. A
  client that uses `rusqlite` itself moves to 0.42 too;
- a client that names `zakura-client-sqlite` without an entry for it gets the
  same conflict, because the release on crates.io needs `rusqlite` 0.37;
- when another crate of zakura-wallet-libraries that the client names has no
  entry, for example `zakura-pczt`, Cargo can resolve, but the build has two
  copies of that crate, whose types differ;
- without the entry for `voting-circuits` or `voting-crypto-deps`, Cargo takes that
  crate from crates.io, and the build reports no error. Only when an `lrz`
  client lacks both entries does it not compile.

The librustzcash crates need no entry. They come from crates.io, most of them as
pre-releases, which `zcash_voting` and `zakura-wallet-lib` require exactly. A client
that names one of those crates itself requires the same pre-release, for example
`zcash_client_sqlite = "=0.25.0-pre.0"`. The versions are in
[LRZ backend on the NU8 release generation](#lrz-backend-on-the-nu8-release-generation).
With an older version:

- `zcash_client_sqlite 0.24.0` needs `rusqlite` 0.37, so Cargo finds no solution
  for SQLite;
- of another crate, for example `zcash_protocol 0.12`, an `lrz` build links two
  copies, whose types differ.

Do not mix instances of the wallet types from different sources. The entries go
once releases of these crates exist that work together.

## Wallet crates follow the facade

`zcash_voting::backend` re-exports the wallet crates selected by
`zakura-wallet-lib` (`zcash_client_backend`, `zcash_client_sqlite`,
`zcash_keys`, `orchard`, `pczt`, and `zcash_primitives`). Those re-exports are
part of this crate's public API. The Zakura wallet crates are pre-releases, and
a requirement such as `0.1.0-rc9.2` also accepts newer pre-releases like rc9.6,
even though their APIs differ.

That is why 5.3 is a minor release: it raises the minimum within a range that
5.2.0 already accepts. A fresh resolution of `zcash_voting =5.2.0` on the
default backend already selects `zakura-client-backend` and
`zakura-client-sqlite` `0.1.0-rc9.6`. If your application uses the wallet
crates directly, pin them to the versions you have tested, or keep your
lockfile, rather than relying on the `zcash_voting` version alone.

## LRZ backend

Release 5.3.0 requires the stable upstream wallet releases for the `lrz`
backend, instead of accepting their pre-releases. This branch replaces that
table with the one in
[LRZ backend on the NU8 release generation](#lrz-backend-on-the-nu8-release-generation).
The table of release 5.3.0:

| Dependency | Version |
| --- | --- |
| zcash_voting | 5.3.0 |
| zakura-wallet-lib | 0.1.0-rc9.6 |
| orchard | 0.16 |
| zcash_primitives | 0.31 |
| zcash_protocol | 0.11 |
| zcash_client_backend | 0.25 |
| zcash_client_sqlite | 0.23 |
| zcash_keys | 0.17 |
| pczt | 0.10 |

Clients already building against these stable releases need no other change.
Clients still on an upstream pre-release must move to the stable release first.
The stable releases changed some APIs relative to their pre-releases, for
example `zcash_primitives` replaced the `TxDigests` struct with an enum and
replaced the free `sighash::signature_hash` function with a method on
precomputed sighash data. Consult the upstream changelogs for the full list.

### LRZ backend on the NU8 release generation

This branch moves the `lrz` backend from the stable releases in the table above
to the librustzcash NU8 generation. Its librustzcash crates are pre-releases.
librustzcash can still change the migrations of the wallet database before the
final `zcash_client_sqlite 0.25.0`, so open only throwaway wallets with this
backend.

| Dependency | Version | Source |
| --- | --- | --- |
| orchard | 0.17 | crates.io |
| rusqlite | 0.42 | crates.io |
| zcash_protocol | =0.13.0-pre.0 | crates.io |
| zcash_keys | =0.19.0-pre.0 | crates.io |
| zcash_primitives | =0.33.0-pre.0 | crates.io |
| zcash_client_backend | =0.27.0-pre.0 | crates.io |
| zcash_client_sqlite | =0.25.0-pre.0 | crates.io |
| pczt | =0.12.0-pre.0 | crates.io |
| voting-circuits | 0.14.0 | zodl-inc/voting-circuits, commit `391c9763` |
| voting-crypto-deps | 0.4.0 | zodl-inc/voting-circuits, commit `391c9763` |
| zakura-wallet-lib | 0.1.0-rc9.6 | zodl-inc/zakura-wallet-libraries, commit `f1271c45` |

A client copies the entries of the last three, as in
[Patch entries to copy](#patch-entries-to-copy). The librustzcash crates that
this workspace reaches only through the crates above come from crates.io too:
`zcash_address` 0.16.0-pre.0, `zcash_pool_migration` 0.4.0-pre.0, `zip321`
0.12.0-pre.0, `zcash_transparent` 0.13.2, `zcash_encoding` 0.6.1, `equihash` 0.3.1
and `f4jumble` 0.1.2.

The published `voting-circuits`, `voting-crypto-deps` and `zakura-wallet-lib`
releases require orchard 0.16 for the `lrz` backend. The pinned commit of
`voting-circuits` and `voting-crypto-deps` holds the same releases with the `lrz`
requirements moved, and the three verification-key fingerprints of
`voting-circuits` are unchanged. The pinned commit of `zakura-wallet-lib` moves
the `lrz` requirements too, and brings changes that are in no release: `rusqlite
0.42` for both backends, and a newer Tor client for the default one (see
[Zakura backend](#zakura-backend)).

Source changes a client can see:

- The network of a `WalletDb` that a client passes to voting has the bound
  `zcash_voting::backend::WalletParameters`. On this backend that is
  `zcash_protocol::consensus::Parameters` and
  `zcash_protocol::zip315::Parameters`. `zcash_voting::Network` and the networks
  of `zcash_protocol` have both. A client with its own network type implements
  the second trait, which returns the ZIP 315 address epoch at a height:

  ```rust
  use zcash_protocol::{
      consensus::{self, BlockHeight},
      zip315,
  };

  impl zip315::Parameters for MyNetwork {
      fn epoch(&self, height: BlockHeight) -> Option<zip315::Epoch> {
          match self {
              Self::Main => consensus::Network::MainNetwork.epoch(height),
              Self::Test => consensus::Network::TestNetwork.epoch(height),
          }
      }
  }
  ```

  A client's own function that is generic over that network and calls voting
  takes `WalletParameters` as its bound, instead of `consensus::Parameters`. It
  then compiles on both backends.
- From NU8 on, librustzcash shows an account with an Orchard key at an address
  without a Sapling receiver. Opening a wallet database applies the
  `expose_default_addresses` migration, which cannot be undone, so an older
  version of the app must not open the wallet afterwards.
- A wallet database that already stores a Unified Full Viewing Key with a
  post-quantum item (typecode `0x04`) no longer opens: `init_wallet_db` fails for
  the whole database, not only for that account. See
  [Existing wallet databases](#existing-wallet-databases).
- `PoolType::Transparent` holds a `TransparentPool`, and `PoolType::TRANSPARENT`
  is removed. The changelog of `zakura-wallet-lib` at the pinned commit lists
  the other changes of the re-exported crates.
- `UnifiedSpendingKey::orchard` returns an `Option` in these librustzcash
  pre-releases.
- `extract_pczt_sighash` returns `VotingError::InvalidInput` for a version 7
  PCZT. A version 7 transaction signs each action over its own digest and has
  no shared shielded sighash. Voting keeps the fixed version 6 signing profile.
- `extract_pczt_sighash` checks the `user_address` of each output against the
  network that the PCZT's `coin_type` names (testnet for coin type 1, which
  regtest shares), and returns `VotingError::Internal` for a PCZT whose
  `coin_type` names no network or with an output whose `user_address` does not
  match. Voting's own PCZTs pass.
- `NetworkUpgrade::Nu8` exists. It has no activation height on regtest in this
  crate. A voting snapshot on the NU8 branch is accepted as an Ironwood
  snapshot, and the delegation transaction keeps its version 6 / NU6.3 signing
  profile. The default Zakura backend pins releases that do not know NU8.

## Zakura backend

The default backend now requires these Zakura wallet releases:

| Dependency | Version |
| --- | --- |
| zcash_voting | 5.3.0 |
| zakura-wallet-lib | 0.1.0-rc9.6 |
| zakura-client-backend | 0.1.0-rc9.6 |
| zakura-client-sqlite | 0.1.0-rc9.6 |
| zakura-pczt | 0.1.0-rc9 |

This branch takes `zakura-wallet-lib`, and with it the three wallet crates in the
table, from zodl-inc/zakura-wallet-libraries at commit `f1271c45`. A client
copies three entries, and adds one with that commit for each crate of
zakura-wallet-libraries that it names itself, as in
[Patch entries to copy](#patch-entries-to-copy).
Against the releases in the table, that commit changes:

- `zakura-client-sqlite` uses `rusqlite 0.42`, so a client that uses `rusqlite`
  itself moves to 0.42.
- `WalletDb::transactionally_with_extension` replaces a SQLite authorizer that
  the app has set on the connection, and does not restore it.
- The Tor client of `zakura-client-backend` uses `arti-client 0.49`. The feature
  `tor` uses the `aws-lc-rs` provider of Rustls instead of `ring`. `tor-ring`
  keeps `ring`, and `tor-custom-provider` leaves the choice to the app.
- `tor` and `tor-ring` also choose the provider that Tonic uses for direct TLS
  connections when the process has none. With `zcash_voting` in the build that is
  `ring`: voting enables it for Tonic, and Tonic prefers it when it has both. It
  stays so until the app installs a provider or creates the Tor client, which
  installs its own for the whole process, with `tor` that is `aws-lc-rs`.
- With `tor`, a build with `zcash_voting` links both providers. Another client of
  the app that relies on the default provider of Rustls, for example one built with
  `hyper-rustls`, then panics while the process has none. An app with such a client
  installs a provider at its start. Enabling `tor-ring` instead of `tor` helps only
  when none of the app's other crates links `aws-lc-rs`, which `hyper-rustls` does
  with its default features.
- The HTTP functions of the Tor client always send the `Host` header of the request
  URL, and discard one that the app sets.

Voting's functions that take a `WalletDb` have the bound
`zcash_voting::backend::WalletParameters`. On this backend every type with
`zcash_protocol::consensus::Parameters` has it, so nothing changes for a client
that builds for this backend alone.

The Zakura Common 4.0.0 crates, `voting-circuits 0.14.0`,
`voting-crypto-deps 0.4.0`, `vote-commitment-tree 0.8.1`, and
`vote-commitment-tree-client 0.10.1` are unchanged from 5.2.0.

A client with a direct dependency on a crate of zakura-wallet-libraries takes that
crate from the same commit too, and not from crates.io:

- add a `[patch.crates-io]` entry with commit `f1271c45` for each of them, for
  example `zakura-client-backend`, `zakura-client-sqlite` or `zakura-pczt`, with
  either backend. An entry that points at another wallet-libraries commit moves to
  this one;
- require a version that the one at that commit meets. An exact pin on another,
  such as `zakura-client-backend = "=0.1.0-rc9.4"`, does not take the entry.

The rc9.3 through rc9.6 releases change wallet APIs. `zcash_voting` itself does
not use the changed APIs, so this matters only if your application calls them
directly. Some of the earlier APIs below were themselves added in rc9.4, so
apply the rows that match the calls your application makes. The main
adaptations are:

| Earlier rc9 releases | From rc9.6 |
| --- | --- |
| Scanning with one-time IVKs (`scan_cached_blocks_with_one_time_ivks`, `decrypt_transaction_with_one_time_ivks`, `OneTimeIvkRead`, `OneTimeIvkWrite`) | Ordinary sync scans with account keys. Private payment recovery runs through the bounded PIR lookup queue in `one_time_ivk::restore`. |
| `WitnessRequest`, `WitnessAnswer`, `RecoveryStatus::witnesses`, `WalletDb::record_one_time_witness`, `WalletDb::refresh_one_time_witness` | Witness payloads arrive with each lookup record and are stored by `WalletDb::record_one_time_lookup`. |
| `WalletDb::record_one_time_filters` | `WalletDb::record_one_time_filter_span`, which returns a `FilterOutcome`. |
| `WalletDb::set_one_time_recovery_enabled` | `WalletDb::enable_one_time_recovery`. Recovery can no longer be paused. |
| `WalletDb::begin_one_time_recovery(.., direct)` | `WalletDb::begin_one_time_recovery(.., complete)`. Direct catch-up is gone. |
| `ambassador` delegation of the wallet data traits under `test-dependencies` | Implement the traits on your wrapper type directly. |

The released changelogs have the complete list:
[`zakura-client-backend`](https://github.com/zakura-core/wallet-libraries/blob/5164faa8176afc77063e32bd7ded475cb3f79f88/librustzcash/zcash_client_backend/CHANGELOG.md),
[`zakura-client-sqlite`](https://github.com/zakura-core/wallet-libraries/blob/5164faa8176afc77063e32bd7ded475cb3f79f88/librustzcash/zcash_client_sqlite/CHANGELOG.md),
and [`zakura-wallet-lib`](https://github.com/zakura-core/wallet-libraries/blob/5164faa8176afc77063e32bd7ded475cb3f79f88/wallet-lib/CHANGELOG.md).

## Existing wallet databases

`zcash_voting` does not create or migrate the wallet database. It opens the
application's existing connection with `WalletDb::from_connection`, so the
application's own `zakura-client-sqlite` upgrade applies the rc9.6 migrations.

Those migrations include `one_time_reset`, which drops one-time recovery
candidates and progress and cannot be reverted. It does not rebuild use
markers, receive windows, or bootstrap lookups, so `zakura-client-sqlite`
recommends recreating development wallets that hold one-time data, and some
databases from earlier development builds no longer open. Back up wallet
databases before upgrading, and qualify an existing supported database through
open, migration, synchronization, and voting round recovery before shipping.
The voting sidecar database is unaffected.

With the `lrz` backend, the application's `zcash_client_sqlite` upgrade applies
the migrations. Until the final `zcash_client_sqlite 0.25.0`, open only throwaway
wallets with it, because librustzcash can still change them. An account can also
stop the database from opening.
`zcash_client_sqlite 0.24.0` imports a Unified Full Viewing Key that holds a
post-quantum item (typecode `0x04`) and stores it. `zcash_client_sqlite
0.25.0-pre.0`, which this branch uses, refuses such a key, at import and in a
stored account.
`init_wallet_db` then fails for the whole database. What the failed upgrade leaves
behind depends on the encoding in which 0.24.0 stored the key:

- Revision 0: a check before the migrations refuses the key. The debug output of
  the error has `Unable to parse UFVK for account ...`; its message names only the
  migration adapter. The failed upgrade changes nothing, so the earlier version of
  the application still opens the file.
- Revision 2, for example a key with an expiry height: the check accepts the key,
  and the migration `expose_default_addresses` fails later. The debug output of the
  error has `UnsupportedViewingKeyItem`. The migrations before it stay committed,
  so the database is partly upgraded. Restore the backup, even if the earlier
  version of the application still opens the file: the schema is no longer the one
  that version expects.

Remove such an account with the earlier version before the upgrade.

## Staying on 5.2

The 5.2.x line keeps the `zakura-wallet-lib 0.1.0-rc9.2` facade and receives
semver-compatible fixes. Staying on it does not by itself keep earlier Zakura
wallet crates, as described in
[Wallet crates follow the facade](#wallet-crates-follow-the-facade). To keep an
earlier wallet stack, stay on 5.2.x and keep your wallet crate pins or lockfile
until you are ready to move to 5.3. 5.3 cannot resolve with wallet crates older
than rc9.6.
