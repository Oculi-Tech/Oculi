use anchor_lang::prelude::*;
use oculi::{log, LogLevel};

declare_id!("Bhf9E7kVVCavZHoy38hCB9vRMRDDSESRXVhDpRvAPErx");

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
        let event = SwapExecuted { amount, user };
        log!(LogLevel::Info, "swap_executed", event);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct DoSomething {}

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct SwapExecuted {
    pub amount: u64,
    pub user: Pubkey,
}
