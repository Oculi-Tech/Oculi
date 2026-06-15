# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
