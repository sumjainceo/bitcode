use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{
    mint_to, set_authority, spl_token_2022::instruction::AuthorityType, Mint, MintTo, SetAuthority,
    TokenAccount, TokenInterface,
};
use bitcode_core::curve::{Curve, TOKEN_DECIMALS, TOTAL_SUPPLY};
use bitcode_core::manifest::LaunchManifest;

use crate::errors::BitcodeError;
use crate::events::TokenIssued;
use crate::state::*;
use crate::utils::verify_btc_approval;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct IssueTokenArgs {
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub btc_pubkey: [u8; 33],
    /// Slot committed in the manifest; must be recent.
    pub manifest_slot: u64,
    /// 65-byte BIP-137 signature from the creator's Bitcoin wallet.
    pub btc_signature: [u8; 65],
}

/// Maximum age of a signed manifest, in slots (~10 minutes).
pub const MAX_MANIFEST_AGE: u64 = 1_500;

#[derive(Accounts)]
pub struct IssueToken<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Box<Account<'info, Config>>,
    #[account(
        init,
        payer = creator,
        mint::decimals = TOKEN_DECIMALS,
        mint::authority = pair,
        mint::token_program = token_program,
    )]
    pub mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        init,
        payer = creator,
        space = 8 + BitcodeToken::INIT_SPACE,
        seeds = [TOKEN_SEED, mint.key().as_ref()],
        bump
    )]
    pub token: Box<Account<'info, BitcodeToken>>,
    #[account(
        init,
        payer = creator,
        space = 8 + Pair::INIT_SPACE,
        seeds = [PAIR_SEED, mint.key().as_ref()],
        bump
    )]
    pub pair: Box<Account<'info, Pair>>,
    #[account(
        init,
        payer = creator,
        associated_token::mint = mint,
        associated_token::authority = pair,
        associated_token::token_program = token_program,
    )]
    pub pair_token_vault: Box<InterfaceAccount<'info, TokenAccount>>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<IssueToken>, args: IssueTokenArgs) -> Result<()> {
    let now = Clock::get()?.slot;
    require!(
        args.manifest_slot <= now && now - args.manifest_slot <= MAX_MANIFEST_AGE,
        BitcodeError::InvalidManifest
    );

    let mint_key = ctx.accounts.mint.key();
    let manifest = LaunchManifest {
        creator: ctx.accounts.creator.key().to_bytes(),
        mint: mint_key.to_bytes(),
        name: &args.name,
        symbol: &args.symbol,
        uri: &args.uri,
        btc_pubkey: args.btc_pubkey,
        slot: args.manifest_slot,
    };
    let digest = manifest.digest().map_err(|_| BitcodeError::InvalidManifest)?;
    verify_btc_approval(&mint_key.to_bytes(), &digest, &args.btc_signature, &args.btc_pubkey)?;

    // Pair starts from canonical curve parameters.
    let pair = &mut ctx.accounts.pair;
    pair.mint = mint_key;
    pair.apply(&Curve::new());
    pair.bump = ctx.bumps.pair;

    // Mint the fixed supply into the pair vault, then burn the mint authority.
    let seeds: &[&[u8]] = &[PAIR_SEED, mint_key.as_ref(), &[pair.bump]];
    let signer = &[seeds];
    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.pair_token_vault.to_account_info(),
                authority: pair.to_account_info(),
            },
            signer,
        ),
        TOTAL_SUPPLY,
    )?;
    set_authority(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            SetAuthority {
                current_authority: pair.to_account_info(),
                account_or_mint: ctx.accounts.mint.to_account_info(),
            },
            signer,
        ),
        AuthorityType::MintTokens,
        None,
    )?;

    let token = &mut ctx.accounts.token;
    token.mint = mint_key;
    token.creator = ctx.accounts.creator.key();
    token.btc_pubkey = args.btc_pubkey;
    token.manifest_digest = digest;
    token.issued_slot = now;
    token.anchored_epoch = 0;
    token.bump = ctx.bumps.token;

    ctx.accounts.config.tokens_issued =
        ctx.accounts.config.tokens_issued.checked_add(1).ok_or(BitcodeError::Overflow)?;

    emit!(TokenIssued {
        mint: mint_key,
        creator: token.creator,
        btc_pubkey: args.btc_pubkey,
        manifest_digest: digest,
        slot: now,
    });
    Ok(())
}
