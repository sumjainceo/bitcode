use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;
use bitcode_core::fees::FeeSchedule;

use crate::errors::BitcodeError;
use crate::state::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializeArgs {
    pub anchor_authority: Pubkey,
    pub proof_attestor: Pubkey,
    pub treasury: Pubkey,
    pub protocol_fee_bps: u16,
    pub creator_fee_bps: u16,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE, seeds = [CONFIG_SEED], bump)]
    pub config: Account<'info, Config>,
    /// Wrapped BTC mint used as the quote asset.
    pub btc_mint: InterfaceAccount<'info, Mint>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Initialize>, args: InitializeArgs) -> Result<()> {
    FeeSchedule { protocol_bps: args.protocol_fee_bps, creator_bps: args.creator_fee_bps }
        .validate()
        .map_err(|_| BitcodeError::InvalidFee)?;
    let c = &mut ctx.accounts.config;
    c.admin = ctx.accounts.admin.key();
    c.anchor_authority = args.anchor_authority;
    c.proof_attestor = args.proof_attestor;
    c.btc_mint = ctx.accounts.btc_mint.key();
    c.treasury = args.treasury;
    c.protocol_fee_bps = args.protocol_fee_bps;
    c.creator_fee_bps = args.creator_fee_bps;
    c.tokens_issued = 0;
    c.last_epoch = 0;
    c.bump = ctx.bumps.config;
    Ok(())
}
