use anchor_lang::prelude::*;
use oculi::{log, LogLevel};

declare_id!("A9JmauNdWCwE28QagA7stEGiKTBMXMxRnjY2zcy6M5bs");

#[program]
pub mod sample_program {
    use super::*;

    pub fn do_something_with_msg(
        _ctx: Context<DoSomething>,
        amount: u64,
        user: Pubkey,
    ) -> Result<()> {
        msg!(
            "level: info, event: swap_executed, amount: {}, user: {}",
            amount,
            user
        );
        Ok(())
    }

    pub fn do_something_with_oculi(
        _ctx: Context<DoSomething>,
        amount: u64,
        user: Pubkey,
    ) -> Result<()> {
        log!(LogLevel::Info, "just log", SwapExecuted { amount, user, str: "hello".to_string() });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct DoSomething {}

pub struct SwapExecuted {
    pub amount: u64,
    pub user: Pubkey,
    pub str: String,
}
