use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked};
use bitcode_core::elgamal::Ciphertext;

use crate::errors::BitcodeError;
use crate::events::Shielded;
use crate::state::*;

#[derive(Accounts)]
pub struct Shield<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::authority = owner)]
    pub source: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, has_one = mint)]
    pub vault: Account<'info, Vault>,
    #[account(
        init_if_needed,
        payer = owner,
        associated_token::mint = mint,
        associated_token::authority = vault,
        associated_token::token_program = token_program,
    )]
    pub vault_tokens: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Shield>, amount: u64) -> Result<()> {
    require!(amount > 0, BitcodeError::AmountTooSmall);
    require!(amount <= bitcode_core::elgamal::MAX_PLAINTEXT, BitcodeError::Overflow);

    transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.source.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.vault_tokens.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        amount,
        ctx.accounts.mint.decimals,
    )?;

    // A public deposit is added homomorphically: S += amount·G.
    let vault = &mut ctx.accounts.vault;
    let current = Ciphertext::from_bytes(&vault.ciphertext).map_err(|_| BitcodeError::InvalidCiphertext)?;
    vault.ciphertext = current.add_plain(amount).to_bytes();
    vault.nonce += 1;
    emit!(Shielded { vault: vault.key(), amount });
    Ok(())
}
