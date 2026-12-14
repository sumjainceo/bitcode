use anchor_lang::prelude::*;

use crate::errors::BitcodeError;
use crate::events::EpochAnchored;
use crate::state::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct RecordAnchorArgs {
    pub epoch: u32,
    pub root: [u8; 32],
    /// Bitcoin txid (internal byte order) carrying the OP_RETURN commitment.
    pub btc_txid: [u8; 32],
    pub btc_height: u32,
    pub manifests: u32,
}

#[derive(Accounts)]
#[instruction(args: RecordAnchorArgs)]
pub struct RecordAnchor<'info> {
    #[account(mut, address = config.anchor_authority @ BitcodeError::Unauthorized)]
    pub authority: Signer<'info>,
    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = authority,
        space = 8 + Epoch::INIT_SPACE,
        seeds = [EPOCH_SEED, &args.epoch.to_le_bytes()],
        bump
    )]
    pub epoch: Account<'info, Epoch>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RecordAnchor>, args: RecordAnchorArgs) -> Result<()> {
    let cfg = &mut ctx.accounts.config;
    require!(args.epoch == cfg.last_epoch + 1, BitcodeError::EpochOutOfOrder);
    cfg.last_epoch = args.epoch;

    let e = &mut ctx.accounts.epoch;
    e.epoch = args.epoch;
    e.root = args.root;
    e.btc_txid = args.btc_txid;
    e.btc_height = args.btc_height;
    e.manifests = args.manifests;
    e.recorded_slot = Clock::get()?.slot;
    e.bump = ctx.bumps.epoch;

    emit!(EpochAnchored {
        epoch: args.epoch,
        root: args.root,
        btc_txid: args.btc_txid,
        btc_height: args.btc_height,
    });
    Ok(())
}
