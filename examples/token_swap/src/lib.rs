//! Token swap example demonstrating Argus log levels in a realistic context.
//!
//! Copy the patterns here into your own program. The key points:
//! - Use `log!(LogLevel::Trace, ...)` at function boundaries during development —
//!   remove or gate with `devnet-only` before mainnet.
//! - Use `log_info!` for events that indexers should index.
//! - Use `log_warn!` for recoverable anomalies that off-chain monitors should alert on.

use anchor_lang::prelude::*;
use argus::{log, log_info, log_warn, LogLevel};

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

// ---------------------------------------------------------------------------
// Payload structs — every event has its own typed struct, which gives
// downstream decoders a stable schema to deserialize against.
// ---------------------------------------------------------------------------

/// Emitted at `Trace` level when the swap instruction is entered.
///
/// Useful during development to confirm the instruction was reached with the
/// expected arguments. Gate with `devnet-only` before mainnet to avoid paying
/// for trace logs in production.
#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct SwapEntered {
    /// The amount the caller requested.
    pub requested_amount: u64,
    /// The signer whose token accounts will be debited and credited.
    pub user: Pubkey,
}

/// Emitted at `Info` level after the swap price is calculated.
///
/// Info-level events are safe to emit in production — indexers and dashboards
/// should consume these to track fill prices and volume.
#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct SwapPriced {
    /// Tokens taken from the user.
    pub amount_in: u64,
    /// Tokens delivered to the user after fees.
    pub amount_out: u64,
    /// Fee in basis points applied to this fill.
    pub fee_bps: u16,
}

/// Emitted at `Warn` level when the final price deviates from the user's limit.
///
/// The swap still executes if it is within the slippage tolerance, but the
/// deviation is recorded so off-chain monitors can alert on unusual market
/// conditions before they become systematic.
#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct SlippageWarning {
    /// Price impact in basis points for this fill.
    pub actual_bps: u16,
    /// The caller's stated maximum acceptable slippage.
    pub limit_bps: u16,
}

// ---------------------------------------------------------------------------
// Program
// ---------------------------------------------------------------------------

#[program]
pub mod token_swap {
    use super::*;

    /// Swaps `amount` tokens from the user's input account to their output account.
    ///
    /// Three log events are emitted:
    /// 1. `swap_entered` — Trace, on entry, records the raw requested amount
    /// 2. `swap_priced`  — Info,  after pricing, records the fill details for indexers
    /// 3. `slippage_warning` — Warn, only when price impact exceeds half the limit
    pub fn swap(ctx: Context<Swap>, amount: u64, slippage_limit_bps: u16) -> Result<()> {
        // Trace: record the raw instruction arguments on entry.
        // This fires before any computation, so it captures exactly what arrived
        // on-chain — useful for correlating with the client-side request.
        log!(
            LogLevel::Trace,
            "swap_entered",
            SwapEntered {
                requested_amount: amount,
                user: ctx.accounts.user.key(),
            }
        );

        // --- simulate pricing logic ---
        let fee_bps: u16 = 30;
        let amount_out = amount
            .checked_mul(10_000 - fee_bps as u64)
            .and_then(|v| v.checked_div(10_000))
            .ok_or(ErrorCode::ArithmeticOverflow)?;
        let actual_slippage_bps: u16 = 12;

        // Info: emit the fill details after pricing is complete.
        // Indexers should use this event to build volume charts, track fees,
        // and compute protocol revenue. Every mainnet swap should emit this.
        log_info!(
            "swap_priced",
            SwapPriced {
                amount_in: amount,
                amount_out,
                fee_bps,
            }
        );

        // Warn: if price impact is more than half the user's stated tolerance,
        // emit a warning even though the trade is still within bounds.
        // Monitors watching for MEV or thin liquidity should alert on these.
        if actual_slippage_bps > slippage_limit_bps / 2 {
            log_warn!(
                "slippage_warning",
                SlippageWarning {
                    actual_bps: actual_slippage_bps,
                    limit_bps: slippage_limit_bps,
                }
            );
        }

        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Accounts
// ---------------------------------------------------------------------------

/// Accounts required by the `swap` instruction.
#[derive(Accounts)]
pub struct Swap<'info> {
    /// The wallet initiating the swap.
    #[account(mut)]
    pub user: Signer<'info>,
}

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[error_code]
pub enum ErrorCode {
    /// Amount is too large for the fee calculation to complete without overflow.
    #[msg("Arithmetic overflow in fee calculation")]
    ArithmeticOverflow,
}
