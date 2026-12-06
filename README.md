# blockbatch

[![CI](https://github.com/OumarLAM/blockbatch/actions/workflows/ci.yml/badge.svg)](https://github.com/OumarLAM/blockbatch/actions/workflows/ci.yml)

**A restartable Bitcoin block indexer in Rust, built like a banking batch job.**

In my day job I write batch jobs for a bank with Spring Batch: they process large volumes in chunks, commit as they go, and must restart after a crash without losing or duplicating a single record. blockbatch applies the same discipline to the Bitcoin blockchain:

- it reads blocks from a Bitcoin Core node over JSON-RPC,
- stores blocks, transactions and outputs (the UTXO set) in PostgreSQL,
- commits **N blocks per database transaction, together with a checkpoint**, so a crash never leaves the index half-written,
- detects **chain reorganizations** and rolls back to the fork point before re-indexing.

> 🚧 **Work in progress.** See the [roadmap](#roadmap) for what works today.

## How it works

```
 Bitcoin Core (regtest)                 blockbatch                        PostgreSQL
 ┌──────────────────┐   getblockhash   ┌──────────────────────────┐     ┌──────────────┐
 │                  │ ───────────────▶ │ 1. read checkpoint       │ ◀── │ checkpoint   │
 │  best chain      │   getblock       │ 2. reorg? → roll back    │     │ blocks       │
 │  0 … tip         │ ───────────────▶ │ 3. plan next batch       │     │ transactions │
 │                  │                  │ 4. BEGIN                 │     │ outputs      │
 └──────────────────┘                  │      insert N blocks     │ ──▶ │              │
                                       │      update checkpoint   │     │              │
                                       │    COMMIT                │     │              │
                                       └──────────────────────────┘     └──────────────┘
```

The key rule: **a batch's data and the checkpoint are written in the same transaction**. If the process is killed in the middle of a batch, PostgreSQL rolls everything back and the next run resumes from the last checkpoint.

| Module | Role |
|---|---|
| `src/batch.rs` | Pure batch planning (which heights next?), unit-tested |
| `src/indexer.rs` | The batch loop and the transactional commit |
| `src/reorg.rs` | Reorg detection and rollback |
| `src/node.rs` | Bitcoin Core JSON-RPC client |
| `src/db.rs` | Schema migration and checkpoint reads |
| `migrations/001_schema.sql` | Tables: `blocks`, `transactions`, `outputs`, `checkpoint` |

## Run it locally

Requirements: Rust (stable), Docker with Compose.

```bash
# 1. Start a regtest node and PostgreSQL
docker compose up -d

# 2. Create a wallet, mine 101 blocks, make a few transactions
./scripts/regtest.sh setup
./scripts/regtest.sh send 5

# 3. Index, then check the status
cargo run -- index
cargo run -- status

# Keep indexing new blocks every 5 seconds
cargo run -- index --follow 5
```

Try the two scenarios blockbatch is built for:

```bash
# Crash in the middle of a batch: kill it, restart it, nothing is lost or duplicated
cargo run -- --batch-size 10 index   # press Ctrl+C while it runs
cargo run -- index

# Chain reorganization: replace the last 3 blocks with 4 new ones
./scripts/regtest.sh reorg 3
cargo run -- index
```

Configuration comes from flags or environment variables (see `.env.example` and `cargo run -- --help`).

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Roadmap

- [x] Project setup: regtest + PostgreSQL stack, schema, RPC client, CLI, CI
- [x] Batch planning, unit-tested
- [x] Batch loop: blocks and checkpoint committed in one transaction
- [ ] Store transactions and outputs, mark spent outputs (`indexer::store_transactions`)
- [ ] Integration test: kill the indexer mid-batch, restart, verify no gap and no duplicate
- [ ] Reorg detection: find the fork point (`reorg::detect`)
- [ ] Reorg rollback: delete abandoned blocks, un-spend their inputs, move the checkpoint (`reorg::rollback_to`)
- [ ] Integration test: provoke a reorg in regtest and verify the index matches the node
- [ ] Small REST API: balance and UTXOs of an address
- [ ] Metrics: blocks per second, batch duration

## License

MIT
