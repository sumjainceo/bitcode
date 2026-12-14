use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;
use bitcode_core::elgamal::{Ciphertext, PublicKey};

use crate::errors::BitcodeError;
use crate::events::VaultOpened;
use crate::state::*;

#[derive(Accounts)]
#[instruction(btc_pubkey: [u8; 33])]
pub struct OpenVault<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(seeds = [TOKEN_SEED, mint.key().as_ref()], bump = token.bump)]
    pub token: Account<'info, BitcodeToken>,
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        // The vault address is derived from the Bitcoin key: anyone can
        // compute where a Bitcoin holder's encrypted balance lives.
        seeds = [VAULT_SEED, mint.key().as_ref(), &btc_pubkey[1..]],
        bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<OpenVault>, btc_pubkey: [u8; 33]) -> Result<()> {
    // Reject keys that are not valid curve points.
    PublicKey::from_sec1(&btc_pubkey).map_err(|_| BitcodeError::InvalidCiphertext)?;
    let v = &mut ctx.accounts.vault;
    v.mint = ctx.accounts.mint.key();
    v.btc_pubkey = btc_pubkey;
    v.ciphertext = Ciphertext::zero().to_bytes();
    v.nonce = 0;
    v.bump = ctx.bumps.vault;
    emit!(VaultOpened { vault: v.key(), mint: v.mint, btc_pubkey });
    Ok(())
}
