//! Oculi — structured, self-describing Anchor events for Solana programs.
//!
//! ## Why this exists
//!
//! Solana programs rely on `msg!` for observability, but `msg!` performs string
//! formatting on-chain. For a swap instruction logging an amount and a pubkey,
//! `msg!` costs roughly 11,000 CU. Oculi replaces that with a single
//! `emit!` call over a compact, self-describing encoding, cutting the same
//! log entry to ~1,500-1,600 CU — an ~85% reduction — while remaining
//! decodable off-chain without a schema (field names and types travel with
//! the data).
//!
//! The emitted events are standard Anchor events, visible as `Program data:`
//! entries in transaction metadata.
//!
//! ## Logging levels
//!
//! Oculi provides five logging macros with increasing severity:
//!
//! - `log_trace!()` — Fine-grained tracing; useful only during active development.
//! - `log_debug!()` — Internal state snapshots for diagnosing logic bugs.
//! - `log_info!()` — Confirmation that the instruction completed a meaningful step.
//! - `log_warn!()` — Something unexpected happened but the instruction can continue.
//! - `log_error!()` — A specific operation failed (though the instruction may recover).
//!
//! ## Quick start
//!
//! The payload must be written inline at the call site — either a struct
//! literal or a bare `{ key: value }` list. No derive is required; the
//! literal is never actually constructed, only its field names/values are
//! encoded. Supported field types: `u8/u16/u32/u64/u128`, `i8/i16/i32/i64`,
//! `bool`, `String`/`&str`, and `Pubkey`.
//!
//! ```rust,ignore
//! use anchor_lang::prelude::*;
//! use oculi::{log_info, log_warn};
//!
//! pub struct SwapExecuted {
//!     pub amount: u64,
//!     pub user: Pubkey,
//! }
//!
//! pub fn swap(ctx: Context<Swap>, amount: u64) -> Result<()> {
//!     log_info!("swap_executed", SwapExecuted {
//!         amount,
//!         user: ctx.accounts.user.key(),
//!     });
//!     Ok(())
//! }
//! ```
//!
//! ## Feature flags
//!
//! | Flag | Default | Effect |
//! |------|---------|--------|
//! | `devnet-only` | off | Compiles out all `emit!` calls. Enable in mainnet builds. |
//! | `no-entrypoint` | off | Passes through to `anchor-lang/no-entrypoint`. |

#![deny(missing_docs)]
#![deny(clippy::unwrap_used)]

pub mod encoding;
pub mod event;
pub mod level;
mod macros;

pub use encoding::*;
pub use event::OculiEvent;
pub use level::LogLevel;

/// Semi-private API used by the `log!` macro family.
///
/// Items in this module are not covered by semver stability guarantees.
/// Do not call them directly.
#[doc(hidden)]
pub mod __private {
    use super::OculiEvent;

    /// Emits `event` via Anchor's `emit!` infrastructure.
    ///
    /// When the `devnet-only` feature is enabled this is a no-op, so the
    /// entire logging path — including payload serialization — is compiled out
    /// by the macro before this function is even called.
    #[cfg(not(feature = "devnet-only"))]
    #[inline(always)]
    pub fn emit_event(event: OculiEvent) {
        anchor_lang::prelude::emit!(event);
    }

    /// No-op variant active when `devnet-only` feature is enabled.
    ///
    /// The macro passes a fully constructed `OculiEvent` here, but since
    /// this function is a no-op, LLVM eliminates the call and all upstream
    /// allocations during optimization.
    #[cfg(feature = "devnet-only")]
    #[inline(always)]
    pub fn emit_event(_event: OculiEvent) {}
}
