# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **Breaking:** `log!` (and `log_debug!`/`log_info!`/`log_warn!`/`log_error!`) no longer Borsh-serialize the payload. Payloads are now encoded with a self-describing binary format (field name + type tag + value per field) that decodes off-chain without knowing the original Rust struct. Compute cost: ~1,350–1,600 CU (was ~766–781 CU for Borsh), still ~85–88% cheaper than `msg!`.
- **Breaking:** the payload must be written inline at the call site (a struct literal or a bare `{ key: value }` list) — a pre-built variable is no longer accepted, since the macro now pattern-matches the literal syntax instead of evaluating an expression.
- **Breaking:** payload fields are limited to `u8/u16/u32/u64/u128`, `i8/i16/i32/i64`, `bool`, `String`/`&str`, and `Pubkey`. Nested structs, `Vec<T>`, `Option<T>`, and enums aren't supported yet; an unsupported field type is now a compile error.
- **Removed:** the `__oculi_serialization_error` sentinel event. The new encoding is infallible for supported field types, so there's no runtime failure path left to report.
- Payload structs no longer need `#[derive(AnchorSerialize, AnchorDeserialize)]` — the macro never constructs the type.

## [0.1.0] - 2026-06-15

Initial release of Oculi.

### Added

- `log!` macro: emits a Borsh-serialized `OculiEvent` via Anchor's `emit!` infrastructure
- `LogLevel` enum with `Trace`, `Debug`, `Info`, `Warn`, `Error` variants; discriminants are stable and encoded as `u8` in the wire format
- `OculiEvent` Anchor event struct with `level`, `event_name`, and `payload` fields
- Convenience macros: `log_debug!`, `log_info!`, `log_warn!`, `log_error!` (for `Trace`, call `log!(LogLevel::Trace, ...)` directly)
- `devnet-only` feature flag: compiles out all `emit!` calls for mainnet builds
- `no-entrypoint` feature flag: passes through to `anchor-lang/no-entrypoint`
- Serialization-failure observability: on `BorshSerialize` failure, emits an error event with `event_name = "__oculi_serialization_error"` instead of panicking or silently dropping
- Compute unit benchmark: 781 CU vs 11,086 CU for equivalent `msg!` output (92.96% reduction)
- MSRV: Rust 1.75
