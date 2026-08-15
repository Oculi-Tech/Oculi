# Oculi

[![crates.io](https://img.shields.io/crates/v/oculi.svg)](https://crates.io/crates/oculi)
[![docs.rs](https://img.shields.io/docsrs/oculi)](https://docs.rs/oculi)
[![license](https://img.shields.io/crates/l/oculi.svg)](./LICENSE)

**Structured, self-describing Anchor events — a drop-in replacement for `msg!` that costs ~87% fewer compute units.**

`msg!` formats strings on-chain. Logging a swap (an amount and a pubkey) costs roughly **11,000 CU** per call. Oculi encodes the same data into an Anchor event instead, for **~1,350 CU** — and unlike a plain Borsh struct, the encoding is self-describing: field names and types travel with the data, so a decoder doesn't need to know the original Rust struct:

```text
Standard msg!       10907 CU
Oculi log!            1350 CU   (87.62% cheaper)
```

The event lands as a `Program data:` log in the transaction metadata. No string formatting, no `serde`, no dynamic dispatch — just direct, monomorphized field writes.

## Install

```toml
[dependencies]
oculi = "0.2"
anchor-lang = "0.30"
```

Tested against `anchor-lang` 0.30.x. MSRV: **Rust 1.75**.

## Quick start

Write the payload **inline** at the call site — a struct literal or a bare `{ key: value }` list both work. No derive needed: the literal is never actually constructed, only its field names/values are read and encoded directly.

```rust
use anchor_lang::prelude::*;
use oculi::log_info;

pub struct SwapExecuted {
    pub amount: u64,
    pub user: Pubkey,
}

pub fn swap(ctx: Context<Swap>, amount: u64) -> Result<()> {
    log_info!("swap_executed", SwapExecuted {
        amount,
        user: ctx.accounts.user.key(),
    });
    Ok(())
}
```

Supported field types: `u8/u16/u32/u64/u128`, `i8/i16/i32/i64`, `bool`, `String`/`&str`, `Pubkey`. An unsupported field type is a compile error, not a runtime failure. Nested structs, `Vec<T>`, `Option<T>`, and enums aren't supported yet.

A pre-built variable (`log_info!("x", my_payload)`) is **not** accepted — the macro pattern-matches the literal token shape at the call site, so the payload must be written inline.

## Log levels

Each level has a convenience macro that wraps the core `log!` with the level pre-set:

| Macro | Level | Typical use |
|-------|-------|-------------|
| `log_debug!(name, payload)` | `Debug` | Verbose internal state snapshots |
| `log_info!(name, payload)`  | `Info`  | Milestones indexers should consume |
| `log_warn!(name, payload)`  | `Warn`  | Recoverable anomalies monitors should alert on |
| `log_error!(name, payload)` | `Error` | A sub-operation failed but the instruction recovered |

For the most verbose `Trace` level, call the core macro directly:

```rust
use oculi::{log, LogLevel};

log!(LogLevel::Trace, "fn_enter", FnEnter { instruction: 1 });
```

## Zero overhead in production: `devnet-only`

Enable the `devnet-only` feature in your mainnet build and every `log!` — including payload encoding — is compiled out to a no-op. The compiler eliminates the entire logging path, so you pay **nothing** for log statements you leave in the code.

```toml
# mainnet / production
oculi = { version = "0.2", features = ["devnet-only"] }

# devnet / test — logging active
oculi = "0.2"
```

| Feature | Default | Effect |
|---------|---------|--------|
| `devnet-only`   | off | Compiles out all `emit!` calls. Enable for mainnet. |
| `no-entrypoint` | off | Forwards to `anchor-lang/no-entrypoint` for CPI dependents. |

## Decoding events off-chain

The outer event envelope is Borsh-encoded by Anchor with an 8-byte discriminator (that part is Anchor's own doing, unrelated to the payload). The payload itself is self-describing — no schema required:

```text
[discriminator: 8][level: 1][name_len: 4 LE][name: n][payload_len: 4 LE][payload: m]

payload = [field_count: 1]
  repeated field_count times:
    [key_len: 1][key: utf8][type_tag: 1][value: fixed-width, shape depends on type_tag]
```

Type tags: `0=u8 1=u16 2=u32 3=u64 4=u128 5=i8 6=i16 7=i32 8=i64 9=bool 10=string(len-prefixed) 11=Pubkey(32 bytes)`.

Decoding in TypeScript — no knowledge of the original struct required:

```typescript
const logs = txDetails?.meta?.logMessages ?? [];
const dataLog = logs.find((l) => l.includes("Program data: "));
const buffer = Buffer.from(dataLog!.split("Program data: ")[1], "base64");

let offset = 8;                              // skip 8-byte Anchor discriminator
const level = buffer.readUInt8(offset);      offset += 1;
const nameLen = buffer.readUInt32LE(offset); offset += 4;
const eventName = buffer.subarray(offset, offset + nameLen).toString("utf8");
offset += nameLen;
const payloadLen = buffer.readUInt32LE(offset); offset += 4;
const payloadBytes = buffer.subarray(offset, offset + payloadLen);

// Generic decode: read field_count, then loop key/type_tag/value — works for
// any event, since the wire format carries its own shape.
const fieldCount = payloadBytes.readUInt8(0);
let o = 1;
const payload: Record<string, unknown> = {};
for (let i = 0; i < fieldCount; i++) {
  const keyLen = payloadBytes.readUInt8(o); o += 1;
  const key = payloadBytes.subarray(o, o + keyLen).toString("utf8"); o += keyLen;
  const typeTag = payloadBytes.readUInt8(o); o += 1;
  // ...switch on typeTag to read the right width; see full example in tests/oculi_workspace.ts
}
```

See [`tests/oculi_workspace.ts`](./tests/oculi_workspace.ts) for a complete, working decoder covering every type tag.

The `LogLevel` discriminants are stable: `Trace=0`, `Debug=1`, `Info=2`, `Warn=3`, `Error=4`. They are part of the public API and won't change without a major version bump.

## API

| Export | Kind | Description |
|--------|------|-------------|
| `log!` | macro | Core macro; takes a `LogLevel`, an event name, and an inline payload |
| `log_debug!` / `log_info!` / `log_warn!` / `log_error!` | macros | Level-specific wrappers over `log!` |
| `LogLevel` | enum | Severity level; `#[repr(u8)]` with stable discriminants |
| `OculiEvent` | struct | The Anchor event type emitted by every `log!` call |
| `OculiEncodeValue` | trait | Implemented for each supported field type; encodes one value onto the wire |

Full documentation: **[docs.rs/oculi](https://docs.rs/oculi)**.

## Contributing

Issues and PRs welcome at [github.com/Oculi-logs/Oculi](https://github.com/Oculi-logs/Oculi). See [CONTRIBUTING.md](./CONTRIBUTING.md) for local setup, how to run tests/benchmarks/the example program, and PR guidelines.

## License

MIT — see [LICENSE](./LICENSE).
