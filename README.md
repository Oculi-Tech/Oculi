# ⚡ SolTrace
**Structured, CU-efficient Logging for Solana Programs**

SolTrace replaces standard `msg!` string-formatting with raw, strictly-typed binary Anchor events. It solves the impending logging crisis on Solana by allowing developers to maintain production observability while massively reducing Compute Unit (CU) costs.

## ⚠️ The Problem

Solana developers rely almost entirely on the `msg!` macro for debugging and indexer parsing. However, as high-frequency protocols scale, **string formatting on-chain has become far too expensive**. 

Proposals like P-Token are pushing to remove `msg!` logs completely to save compute. If this passes, the Solana ecosystem will lose its primary debugging mechanism with no low-friction replacement, fundamentally breaking downstream observability and indexers.

## 🛠️ The Solution

SolTrace intercepts this problem by providing a drop-in Rust macro (`sol_log!`) that swaps out expensive text formatting for highly efficient binary serialization.

Under the hood, `sol_log!` utilizes **Borsh serialization** to pack structured arguments, bypasses string allocations entirely, and natively emits them leveraging Anchor's underlying event infra.

### Expected Results
Instead of paying **~11,000 CU** to stitch strings together, SolTrace can log the exact same data variables for **~780 CU**, delivering **93% Compute Savings**.

---

## 📂 Repository Structure

The code is organized into an standard Anchor workspace, which isolates the production-ready Rust crate from our simulated benchmarking suite.

```text
├── soltrace/               # [CORE] The Open-Source framework & `sol_log!` macro
├── programs/
│   └── sample_program/     # The benchmark environment simulating heavy token swaps
├── tests/
│   └── soltrace_workspace.ts # The Web3.js script that manually extracts/decodes binary payloads
└── Anchor.toml             # Configuration & testing profiles
```

## 🚀 Running the Benchmark

You can locally run our automated SBF benchmark to recreate the 93% compute savings yourself. 

### Prerequisites
- Node.js & Yarn
- Rust toolchain
- Local `solana-test-validator` running in the background.

### Steps
1. Navigate to the root directory.
2. Build the BPF/SBF program:
```bash
cargo build-sbf --manifest-path programs/sample_program/Cargo.toml
```
3. Boot up your local test ledger (in a separate terminal):
```bash
solana-test-validator --reset
```
4. Deploy the benchmark program:
```bash
solana program deploy target/deploy/sample_program.so
```
5. Run the transaction dispatcher & decoder:
```bash
yarn install
env ANCHOR_PROVIDER_URL=http://localhost:8899 ANCHOR_WALLET=~/.config/solana/id.json npx ts-mocha -p ./tsconfig.json tests/soltrace_workspace.ts
```

---

## 🔬 Benchmark Results

The Typescript test suite deploys two distinct swap executions carrying the identical variable weight (`user` and `amount`).

```text
========================================
         Compute Unit Benchmark         
========================================
Standard msg!:     11086 CU
SolTrace sol_log!: 781 CU
Savings:           10305 CU (92.96%) ✅
========================================
```

Not only does this drop the compute footprint, but the Typescript benchmark explicitly deserializes the SolTrace payload off-chain to mathematically prove the logged binary conforms flawlessly to the expected type schema. 

## 📦 Using SolTrace in your Program

*(Note: Pending release to `crates.io`. Currently loadable via relative git/path reference)*

```rust
use anchor_lang::prelude::*;
use soltrace::{sol_log, LogLevel};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct SwapExecuted {
    pub amount: u64,
    pub user: Pubkey,
}

pub fn execute_swap(ctx: Context<Swap>, amount: u64) -> Result<()> {
    // Highly efficient, structured, typed logging.
    sol_log!(LogLevel::Info, "swap_executed", SwapExecuted {
        amount,
        user: ctx.accounts.user.key()
    });

    Ok(())
}
```
