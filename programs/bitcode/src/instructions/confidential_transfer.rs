use anchor_lang::prelude::*;
use anchor_lang::solana_program::secp256k1_recover::secp256k1_recover;
use bitcode_core::btcsig::{signed_message_digest, CompactSignature};
use bitcode_core::elgamal::Ciphertext;

use crate::errors::BitcodeError;
use crate::events::ConfidentialTransferred;
use crate::state::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct TransferArgs {
    /// Amount encrypted under the sender's Bitcoin key.
    pub debit: [u8; 66],
    /// Same amount, same randomness, encrypted under the recipient's key.
    pub credit: [u8; 66],
    /// BIP-137 signature by the sender's Bitcoin key over the transfer intent.
    pub sender_signature: [u8; 65],
}

#[derive(Accounts)]
pub struct ConfidentialTransfer<'info> {
    pub fee_payer: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    /// Attests the equality and range proofs off-chain (devnet phase, see
    /// docs/security.md). Replaced by on-chain sigma-proof verification in v0.6.
    #[account(address = config.proof_attestor @ BitcodeError::Unauthorized)]
    pub proof_attestor: Signer<'info>,
    #[account(mut)]
    pub from_vault: Account<'info, Vault>,
    #[account(mut, constraint = to_vault.mint == from_vault.mint @ BitcodeError::Unauthorized)]
    pub to_vault: Account<'info, Vault>,
}

/// The text a sender signs in their Bitcoin wallet.
pub fn transfer_intent(
    from: &Pubkey,
    to: &Pubkey,
    nonce: u64,
    debit: &[u8; 66],
    credit: &[u8; 66],
) -> Vec<u8> {
    let mut m = b"Bitcode transfer v1\n".to_vec();
    m.extend_from_slice(from.as_ref());
    m.extend_from_slice(to.as_ref());
    m.extend_from_slice(&nonce.to_le_bytes());
    m.extend_from_slice(debit);
    m.extend_from_slice(credit);
    m
}

pub fn handler(ctx: Context<ConfidentialTransfer>, args: TransferArgs) -> Result<()> {
    let from = &ctx.accounts.from_vault;
    let to = &ctx.accounts.to_vault;
    require_keys_neq!(from.key(), to.key(), BitcodeError::Unauthorized);

    // 1. The Bitcoin key that owns the source vault authorizes this exact transfer.
    let intent = transfer_intent(&from.key(), &to.key(), from.nonce, &args.debit, &args.credit);
    let digest = signed_message_digest(&intent);
    let sig =
        CompactSignature::parse(&args.sender_signature).map_err(|_| BitcodeError::InvalidBitcoinSignature)?;
    let raw = secp256k1_recover(&digest, sig.recovery_id, &sig.rs)
        .map_err(|_| BitcodeError::InvalidBitcoinSignature)?
        .to_bytes();
    let mut compressed = [0u8; 33];
    compressed[0] = if raw[63] & 1 == 0 { 0x02 } else { 0x03 };
    compressed[1..].copy_from_slice(&raw[..32]);
    require!(compressed == from.btc_pubkey, BitcodeError::InvalidBitcoinSignature);

    // 2. Both legs must share the randomness commitment R.
    let debit = Ciphertext::from_bytes(&args.debit).map_err(|_| BitcodeError::InvalidCiphertext)?;
    let credit = Ciphertext::from_bytes(&args.credit).map_err(|_| BitcodeError::InvalidCiphertext)?;
    require!(debit.r == credit.r, BitcodeError::InvalidTransferProof);

    // 3. Homomorphic update of both encrypted balances.
    let from_bal = Ciphertext::from_bytes(&from.ciphertext).map_err(|_| BitcodeError::InvalidCiphertext)?;
    let to_bal = Ciphertext::from_bytes(&to.ciphertext).map_err(|_| BitcodeError::InvalidCiphertext)?;

    let from = &mut ctx.accounts.from_vault;
    from.ciphertext = from_bal.sub(&debit).to_bytes();
    from.nonce += 1;
    let to = &mut ctx.accounts.to_vault;
    to.ciphertext = to_bal.add(&credit).to_bytes();
    to.nonce += 1;

    emit!(ConfidentialTransferred {
        from_vault: ctx.accounts.from_vault.key(),
        to_vault: ctx.accounts.to_vault.key(),
        r_commitment: args.debit[..33].try_into().unwrap(),
    });
    Ok(())
}
