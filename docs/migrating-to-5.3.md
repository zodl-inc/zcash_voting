# Migrating from 5.2 to 5.3

Version 5.3 keeps the 5.2 voting lifecycle, wire formats, vote-tree encoding,
voting-sidecar schema, and Rust 1.97 minimum. It moves the wallet facade from
`zakura-wallet-lib 0.1.0-rc9.2` to `0.1.0-rc9.6`, which raises the minimum
wallet crate versions on both backends. Read the section for your backend.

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
[LRZ backend on the NU8 pre-releases](#lrz-backend-on-the-nu8-pre-releases).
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

### LRZ backend on the NU8 pre-releases

This branch moves the `lrz` backend from the stable releases in the table above
to the librustzcash NU8 generation. The package version stays
`5.3.0`, so a client selects the branch with a `[patch.crates-io]` entry for
`zcash_voting`.

| Dependency | Version | Source |
| --- | --- | --- |
| orchard | 0.17 | crates.io |
| zcash_protocol | 0.12 | librustzcash `794d6269` |
| zcash_keys | 0.18 | librustzcash `794d6269` |
| zcash_primitives | 0.32 | librustzcash `794d6269` |
| zcash_client_backend | 0.25 | librustzcash `794d6269` |
| zcash_client_sqlite | 0.23 | librustzcash `794d6269` |
| pczt | 0.10 | librustzcash `794d6269` |
| voting-circuits | 0.14.0 | zodl-inc/voting-circuits, branch `feature/librustzcash-nu8-pre` |
| voting-crypto-deps | 0.4.0 | zodl-inc/voting-circuits, branch `feature/librustzcash-nu8-pre` |
| zakura-wallet-lib | 0.1.0-rc9.6 | zodl-inc/zakura-wallet-libraries, branch `feature/librustzcash-nu8-pre` |

`zcash_protocol`, `zcash_keys`, `zcash_primitives` and `orchard` are released
at these versions, but `zcash_client_backend`, `zcash_client_sqlite` and `pczt`
have no release built on them, and librustzcash `794d6269c812870759240d6d3b0f301a5c6ec52e`
(the head of the `nu8-optimistic` branch, which builds on `main`) still carries
their released version numbers. Every librustzcash crate therefore comes from
that one revision. The
requirements are carets on the released versions, so the patch entries for the
released crates apply now and can be dropped when the other three are
released. The published
`voting-circuits`, `voting-crypto-deps` and `zakura-wallet-lib` releases require
orchard 0.16 for the `lrz` backend; the two branches hold the same releases
with the `lrz` requirements moved. The three verification-key fingerprints of
`voting-circuits` are unchanged.

Cargo does not apply the patches of a dependency. A client must copy every
entry of the `[patch.crates-io]` section in this workspace's root `Cargo.toml`
into its own workspace root, with the same revisions, and add its own entry for
`zcash_voting`. A client that already patches the librustzcash crates must use
the same librustzcash revision for all of them. Do not mix registry and Git
instances of the wallet types.

The root patches name only the librustzcash crates that this workspace names.
`zcash_address`, `zcash_transparent`, `zcash_encoding`, `zcash_pool_migration`,
`zip321`, `equihash` and `f4jumble` follow them by path. A client that names
one of those crates itself adds a patch entry for it, at the same revision.

A client of the default Zakura backend needs the entries too. `zakura-wallet-lib`
names `zakura-client-backend`, `zakura-client-sqlite` and `zakura-pczt` by path,
so `Cargo.lock` records them, and `zakura-filters`, `zakura-one-time-ivk` and
`zakura-pir-protocol` behind them, at the patched revision. Their sources are
those of the published releases. Without the patch, Cargo drops those lock
entries and resolves newer Zakura releases that do not build together.

Source changes a client can see:

- `UnifiedSpendingKey::orchard` returns an `Option` in this librustzcash
  revision.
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

The Zakura Common 4.0.0 crates, `voting-circuits 0.14.0`,
`voting-crypto-deps 0.4.0`, `vote-commitment-tree 0.8.1`, and
`vote-commitment-tree-client 0.10.1` are unchanged from 5.2.0.

Move direct dependencies on the Zakura wallet crates, including any
`[patch.crates-io]` entries that point at a wallet-libraries commit, to
releases compatible with the table above in the same change. An exact pin on
an earlier release, such as `zakura-client-backend = "=0.1.0-rc9.4"`, does not
resolve with 5.3.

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

## Staying on 5.2

The 5.2.x line keeps the `zakura-wallet-lib 0.1.0-rc9.2` facade and receives
semver-compatible fixes. Staying on it does not by itself keep earlier Zakura
wallet crates, as described in
[Wallet crates follow the facade](#wallet-crates-follow-the-facade). To keep an
earlier wallet stack, stay on 5.2.x and keep your wallet crate pins or lockfile
until you are ready to move to 5.3. 5.3 cannot resolve with wallet crates older
than rc9.6.
