# Contributing to Oculi

Thanks for taking the time to contribute! This document covers local setup, how to run the
test suite, benchmarks, and the example program, and what we expect from a pull request.

## Project layout

```
crates/oculi/         core proc-macro crate — the library published to crates.io
programs/benchmark/   on-chain Anchor program used to measure compute-unit savings
examples/token_swap/  example Anchor program showing oculi used in a real instruction
tests/                Anchor/mocha (TypeScript) integration tests against programs/benchmark
```

If you're only changing `crates/oculi`, you don't need the Solana/Anchor toolchain — plain
`cargo` is enough. You only need the full toolchain below when touching `programs/`,
`examples/`, or `tests/`.

## Prerequisites

| Tool | Version | Notes |
|------|---------|-------|
| Rust | 1.75+ (see [rust-toolchain.toml](./rust-toolchain.toml)) | `rustup show` to check |
| Solana CLI | 2.x+ | `sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"` |
| Anchor CLI | 0.30.x | `cargo install --git https://github.com/coral-xyz/anchor avm --locked && avm install 0.30.1 && avm use 0.30.1` |
| Node.js | 20 LTS or 22 LTS | needed for the mocha test suite; very new Node majors (24+) are known to break `ts-mocha`/`yargs` here — use `nvm use 20` if you hit `ReferenceError: require is not defined` |
| Yarn | 1.x (classic) | `corepack enable` or `npm i -g yarn` |

## Setting up locally

```bash
git clone https://github.com/Oculi-logs/Oculi.git
cd Oculi
yarn install
```

Generate a local wallet if you don't already have one, and fund it on devnet:

```bash
solana-keygen new --outfile ~/.config/solana/id.json
solana config set --url devnet
solana airdrop 2
```

## Running things

### Core crate (unit + doc tests)

No Anchor toolchain needed:

```bash
cargo test --manifest-path crates/oculi/Cargo.toml
cargo fmt --check --manifest-path crates/oculi/Cargo.toml
cargo clippy --manifest-path crates/oculi/Cargo.toml -- -D warnings
```

This is exactly what CI runs — make sure it's green before opening a PR.

### Example program

`examples/token_swap` builds like any Anchor program and is meant to be read, not necessarily
deployed:

```bash
anchor build -p token_swap
```

### Benchmark program + integration tests

`programs/benchmark` and `tests/oculi_workspace.ts` measure `oculi`'s compute-unit savings
against `msg!` on a real cluster. You can run this against **localnet** or **devnet**:

```bash
# Localnet (spins up a local validator, builds, deploys, and runs the tests)
anchor test

# Devnet (program must already be deployed under an authority you control — see below)
anchor build
anchor deploy --provider.cluster devnet
ANCHOR_PROVIDER_URL=https://api.devnet.solana.com \
ANCHOR_WALLET=~/.config/solana/id.json \
  yarn run ts-mocha -p ./tsconfig.json -t 1000000 "tests/**/*.ts"
```

Notes:
- `anchor keys sync` after changing the program ID (e.g. deploying a fresh keypair) — it updates
  `declare_id!` in `programs/benchmark/src/lib.rs` and `Anchor.toml` for you. Double-check it
  didn't drop unrelated `Anchor.toml` keys (it has, historically) before committing.
- Never commit a program's upgrade-authority keypair or `~/.config/solana/id.json`. `target/`
  (where deploy keypairs land) is already gitignored — keep it that way.

## Pull request guidelines

- **One logical change per PR.** Keep macro-crate changes, example changes, and benchmark
  changes in separate PRs unless they're inseparable (e.g. a macro API change that forces an
  example update).
- **Add a test when your change needs one.** A new macro, a new log level, a change to the
  wire format, or a bugfix all need a regression test in `crates/oculi/tests/` (or a doc test).
  A change with no observable behavior (docs, comments, CI config) doesn't need one — say so in
  the PR description if it's not obvious.
- **Test on localnet or devnet before requesting review** for anything touching
  `programs/benchmark`, `examples/token_swap`, or the wire format `crates/oculi` emits. Paste the
  command you ran and the result (e.g. the CU benchmark output, or `passing`/`failing` count)
  into the PR description — "it compiles" is not sufficient evidence for on-chain behavior.
- **Run `cargo fmt` and `cargo clippy -- -D warnings`** against `crates/oculi` before pushing;
  CI enforces both and will block merge otherwise.
- **Update the CHANGELOG** under an `## [Unreleased]` heading for any user-facing change to the
  public API (macros, `LogLevel`, `OculiEvent`, feature flags, wire format).
- Keep PR titles imperative and scoped, e.g. `fix: sentinel event omits payload length`, not
  `updates`.

## Reporting bugs / requesting features

Open an issue at [github.com/Oculi-logs/Oculi/issues](https://github.com/Oculi-logs/Oculi/issues).
For bugs, include: oculi version, `anchor-lang` version, a minimal repro (ideally a failing
test), and whether the issue reproduces on localnet, devnet, or both.

## Code of conduct

Be respectful, assume good faith, and keep discussion focused on the technical merits of a
change.
