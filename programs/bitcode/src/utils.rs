use anchor_lang::prelude::*;
use anchor_lang::solana_program::secp256k1_recover::secp256k1_recover;
use bitcode_core::btcsig::{approval_message, signed_message_digest, CompactSignature};

use crate::errors::BitcodeError;

/// Verifies a BIP-137 signature over the Bitcode approval message using the
/// native `secp256k1_recover` syscall and compares with the compressed key.
pub fn verify_btc_approval(
    mint: &[u8; 32],
    manifest_digest: &[u8; 32],
    signature: &[u8; 65],
    btc_pubkey: &[u8; 33],
) -> Result<()> {
    let sig = CompactSignature::parse(signature).map_err(|_| BitcodeError::InvalidBitcoinSignature)?;
    let msg = approval_message(mint, manifest_digest);
    let digest = signed_message_digest(msg.as_bytes());
    let recovered = secp256k1_recover(&digest, sig.recovery_id, &sig.rs)
        .map_err(|_| BitcodeError::InvalidBitcoinSignature)?;
    // Syscall returns the uncompressed X || Y (64 bytes). Compress it.
    let raw = recovered.to_bytes();
    let mut compressed = [0u8; 33];
    compressed[0] = if raw[63] & 1 == 0 { 0x02 } else { 0x03 };
    compressed[1..].copy_from_slice(&raw[..32]);
    require!(&compressed == btc_pubkey, BitcodeError::InvalidBitcoinSignature);
    Ok(())
}
