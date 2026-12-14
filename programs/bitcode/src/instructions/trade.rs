use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked};
use bitcode_core::fees::FeeSchedule;

use crate::errors::BitcodeError;
use crate::events::{PairGraduated, Traded};
use crate::state::*;

#[derive(Accounts)]
pub struct Trade<'info> {
    #[account(mut)]
    pub trader: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Box<Account<'info, Config>>,
    #[account(seeds = [TOKEN_SEED, mint.key().as_ref()], bump = token.bump)]
    pub token: Box<Account<'info, BitcodeToken>>,
    #[account(mut, seeds = [PAIR_SEED, mint.key().as_ref()], bump = pair.bump)]
    pub pair: Box<Account<'info, Pair>>,
    pub mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(address = config.btc_mint)]
    pub btc_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut, associated_token::mint = mint, associated_token::authority = pair, associated_token::token_program = token_program)]
    pub pair_token_vault: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        init_if_needed,
        payer = trader,
        associated_token::mint = btc_mint,
        associated_token::authority = pair,
        associated_token::token_program = btc_token_program,
    )]
    pub pair_btc_vault: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut, token::mint = mint, token::authority = trader)]
    pub trader_tokens: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut, token::mint = btc_mint, token::authority = trader)]
    pub trader_btc: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut, token::mint = btc_mint, token::authority = config.treasury)]
    pub treasury_btc: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut, token::mint = btc_mint, token::authority = token.creator)]
    pub creator_btc: Box<InterfaceAccount<'info, TokenAccount>>,
    pub token_program: Interface<'info, TokenInterface>,
    pub btc_token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

impl<'info> Trade<'info> {
    fn fees(&self) -> FeeSchedule {
        FeeSchedule { protocol_bps: self.config.protocol_fee_bps, creator_bps: self.config.creator_fee_bps }
    }

    fn move_btc(
        &self,
        from: &InterfaceAccount<'info, TokenAccount>,
        to: &InterfaceAccount<'info, TokenAccount>,
        authority: AccountInfo<'info>,
        amount: u64,
        signer: &[&[&[u8]]],
    ) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        transfer_checked(
            CpiContext::new_with_signer(
                self.btc_token_program.to_account_info(),
                TransferChecked {
                    from: from.to_account_info(),
                    mint: self.btc_mint.to_account_info(),
                    to: to.to_account_info(),
                    authority,
                },
                signer,
            ),
            amount,
            self.btc_mint.decimals,
        )
    }

    fn move_tokens(
        &self,
        from: &InterfaceAccount<'info, TokenAccount>,
        to: &InterfaceAccount<'info, TokenAccount>,
        authority: AccountInfo<'info>,
        amount: u64,
        signer: &[&[&[u8]]],
    ) -> Result<()> {
        transfer_checked(
            CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                TransferChecked {
                    from: from.to_account_info(),
                    mint: self.mint.to_account_info(),
                    to: to.to_account_info(),
                    authority,
                },
                signer,
            ),
            amount,
            self.mint.decimals,
        )
    }
}

pub fn buy(ctx: Context<Trade>, sats_in: u64, min_tokens_out: u64) -> Result<()> {
    let a = &ctx.accounts;
    let mut curve = a.pair.to_curve();
    let q = curve.buy(sats_in, min_tokens_out, &a.fees()).map_err(BitcodeError::from)?;

    let trader = a.trader.to_account_info();
    a.move_btc(&a.trader_btc, &a.pair_btc_vault, trader.clone(), q.sats_to_curve, &[])?;
    a.move_btc(&a.trader_btc, &a.treasury_btc, trader.clone(), q.fee.protocol, &[])?;
    a.move_btc(&a.trader_btc, &a.creator_btc, trader, q.fee.creator, &[])?;

    let mint_key = a.mint.key();
    let seeds: &[&[u8]] = &[PAIR_SEED, mint_key.as_ref(), &[a.pair.bump]];
    a.move_tokens(&a.pair_token_vault, &a.trader_tokens, a.pair.to_account_info(), q.tokens_out, &[seeds])?;

    let pair = &mut ctx.accounts.pair;
    pair.apply(&curve);
    emit!(Traded {
        mint: mint_key,
        trader: ctx.accounts.trader.key(),
        is_buy: true,
        sats: q.sats_to_curve,
        tokens: q.tokens_out,
        fee_sats: q.fee.total(),
        virtual_sats: pair.virtual_sats,
        virtual_tokens: pair.virtual_tokens,
    });
    if q.graduates {
        emit!(PairGraduated { mint: mint_key, real_sats: pair.real_sats });
    }
    Ok(())
}

pub fn sell(ctx: Context<Trade>, tokens_in: u64, min_sats_out: u64) -> Result<()> {
    let a = &ctx.accounts;
    let mut curve = a.pair.to_curve();
    let q = curve.sell(tokens_in, min_sats_out, &a.fees()).map_err(BitcodeError::from)?;

    a.move_tokens(&a.trader_tokens, &a.pair_token_vault, a.trader.to_account_info(), tokens_in, &[])?;

    let mint_key = a.mint.key();
    let seeds: &[&[u8]] = &[PAIR_SEED, mint_key.as_ref(), &[a.pair.bump]];
    let pair_ai = a.pair.to_account_info();
    a.move_btc(&a.pair_btc_vault, &a.trader_btc, pair_ai.clone(), q.sats_out, &[seeds])?;
    a.move_btc(&a.pair_btc_vault, &a.treasury_btc, pair_ai.clone(), q.fee.protocol, &[seeds])?;
    a.move_btc(&a.pair_btc_vault, &a.creator_btc, pair_ai, q.fee.creator, &[seeds])?;

    let pair = &mut ctx.accounts.pair;
    pair.apply(&curve);
    emit!(Traded {
        mint: mint_key,
        trader: ctx.accounts.trader.key(),
        is_buy: false,
        sats: q.sats_out,
        tokens: tokens_in,
        fee_sats: q.fee.total(),
        virtual_sats: pair.virtual_sats,
        virtual_tokens: pair.virtual_tokens,
    });
    Ok(())
}
