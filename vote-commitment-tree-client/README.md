# vote-commitment-tree-client

HTTP client for syncing and verifying the [vote commitment tree](../vote-commitment-tree) against a running Zcash shielded-voting chain node.

Provides the library functions `zcash_voting` uses to incrementally pull new leaves from the chain after each delegation or cast-vote. The program `vote-tree-cli`, for operator-level inspection, is in [its own package](../vote-tree-cli) of this workspace.

The crate is generic over the voting curve and depends on no cryptography
backend. The caller chooses a type that implements
`voting_traits::VotingCurve`, for example `voting_crypto_deps::Pallas`.

The feature `http` enables the modules `http_sync_api` and `types`.

## Library

```rust
use vote_commitment_tree_client::Client;

let client = Client::new("https://vote1.example.com")?;
let leaves = client.leaves(round_id, from_height, to_height).await?;
```

## License

Dual-licensed under MIT or Apache-2.0. See [LICENSE-MIT](../LICENSE-MIT) and [LICENSE-APACHE](../LICENSE-APACHE).
