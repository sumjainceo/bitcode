use anchor_lang::prelude::*;

pub const CONFIG_SEED: &[u8] = b"config";
pub const TOKEN_SEED: &[u8] = b"token";
pub const VAULT_SEED: &[u8] = b"vault";
pub const PAIR_SEED: &[u8] = b"pair";
pub const EPOCH_SEED: &[u8] = b"epoch";

/// Global protocol configuration.
#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    /// Key allowed to record Bitcoin anchors.
    pub anchor_authority: Pubkey,
    /// Key allowed to attest confidential transfer proofs (devnet phase).
    pub proof_attestor: Pubkey,
    /// Wrapped BTC mint used as the quote asset of every pair.
    pub btc_mint: Pubkey,
    pub treasury: Pubkey,
    pub protocol_fee_bps: u16,
    pub creator_fee_bps: u16,
    pub tokens_issued: u64,
    pub last_epoch: u32,
    pub bump: u8,
}

/// A token issued through Bitcode.
#[account]
#[derive(InitSpace)]
pub struct BitcodeToken {
    pub mint: Pubkey,
    pub creator: Pubkey,
    /// Compressed secp256k1 key of the creator's Bitcoin wallet.
    pub btc_pubkey: [u8; 33],
    pub manifest_digest: [u8; 32],
    pub issued_slot: u64,
    /// Epoch whose Bitcoin anchor contains this manifest (0 = pending).
    pub anchored_epoch: u32,
    pub bump: u8,
}

/// BTC pair state (mirrors `bitcode_core::curve::Curve`).
#[account]
#[derive(InitSpace)]
pub struct Pair {
    pub mint: Pubkey,
    pub virtual_sats: u64,
    pub virtual_tokens: u64,
    pub real_sats: u64,
    pub real_tokens: u64,
    pub graduated: bool,
    pub bump: u8,
}

impl Pair {
    pub fn to_curve(&self) -> bitcode_core::curve::Curve {
        bitcode_core::curve::Curve {
            virtual_sats: self.virtual_sats,
            virtual_tokens: self.virtual_tokens,
            real_sats: self.real_sats,
            real_tokens: self.real_tokens,
            graduated: self.graduated,
        }
    }

    pub fn apply(&mut self, c: &bitcode_core::curve::Curve) {
        self.virtual_sats = c.virtual_sats;
        self.virtual_tokens = c.virtual_tokens;
        self.real_sats = c.real_sats;
        self.real_tokens = c.real_tokens;
        self.graduated = c.graduated;
    }
}

/// An encrypted balance bound to a Bitcoin public key.
#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub mint: Pubkey,
    pub btc_pubkey: [u8; 33],
    /// ElGamal ciphertext `R || S` (66 bytes).
    pub ciphertext: [u8; 66],
    /// Monotonic counter, prevents proof replay.
    pub nonce: u64,
    pub bump: u8,
}

/// A Bitcoin anchor record.
#[account]
#[derive(InitSpace)]
pub struct Epoch {
    pub epoch: u32,
    pub root: [u8; 32],
    pub btc_txid: [u8; 32],
    pub btc_height: u32,
    pub manifests: u32,
    pub recorded_slot: u64,
    pub bump: u8,
}
