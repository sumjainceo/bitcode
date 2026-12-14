//! # Bitcode program
//!
//! Solana program implementing the Bitcode scheme:
//!
//! 1. **Issue**   – a token is created only with a valid signature from the
//!    creator's Bitcoin key over its manifest (BIP-137, `secp256k1_recover`).
//! 2. **Encrypt** – holders move tokens into vaults whose balances are
//!    ElGamal ciphertexts under their Bitcoin public key (BCE).
//! 3. **Pair**    – every token opens a market against wrapped BTC.
//! 4. **Anchor**  – the anchoring authority records the Bitcoin transaction
//!    that commits each epoch's manifest Merkle root.

use anchor_lang::prelude::*;

pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;
pub mod utils;

use instructions::*;

declare_id!("3Urx51dnSm8DdzQxDgYWAqyEF8LQU3bDtGD56x3SifcH");

#[program]
pub mod bitcode {
    use super::*;

    /// One-time protocol configuration.
    pub fn initialize(ctx: Context<Initialize>, args: InitializeArgs) -> Result<()> {
        instructions::initialize::handler(ctx, args)
    }

    /// Issues a new Bitcode token authorized by a Bitcoin signature.
    pub fn issue_token(ctx: Context<IssueToken>, args: IssueTokenArgs) -> Result<()> {
        instructions::issue_token::handler(ctx, args)
    }

    /// Opens an encrypted vault bound to a Bitcoin public key.
    pub fn open_vault(ctx: Context<OpenVault>, btc_pubkey: [u8; 33]) -> Result<()> {
        instructions::open_vault::handler(ctx, btc_pubkey)
    }

    /// Moves public SPL tokens into an encrypted vault.
    pub fn shield(ctx: Context<Shield>, amount: u64) -> Result<()> {
        instructions::shield::handler(ctx, amount)
    }

    /// Transfers an encrypted amount between two vaults.
    pub fn confidential_transfer(ctx: Context<ConfidentialTransfer>, args: TransferArgs) -> Result<()> {
        instructions::confidential_transfer::handler(ctx, args)
    }

    /// Buys tokens from the BTC pair with wrapped BTC.
    pub fn buy(ctx: Context<Trade>, sats_in: u64, min_tokens_out: u64) -> Result<()> {
        instructions::trade::buy(ctx, sats_in, min_tokens_out)
    }

    /// Sells tokens into the BTC pair for wrapped BTC.
    pub fn sell(ctx: Context<Trade>, tokens_in: u64, min_sats_out: u64) -> Result<()> {
        instructions::trade::sell(ctx, tokens_in, min_sats_out)
    }

    /// Records the Bitcoin transaction that anchors an epoch root.
    pub fn record_anchor(ctx: Context<RecordAnchor>, args: RecordAnchorArgs) -> Result<()> {
        instructions::record_anchor::handler(ctx, args)
    }
}
