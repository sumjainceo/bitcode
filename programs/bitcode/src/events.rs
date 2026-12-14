use anchor_lang::prelude::*;

#[event]
pub struct TokenIssued {
    pub mint: Pubkey,
    pub creator: Pubkey,
    pub btc_pubkey: [u8; 33],
    pub manifest_digest: [u8; 32],
    pub slot: u64,
}

#[event]
pub struct VaultOpened {
    pub vault: Pubkey,
    pub mint: Pubkey,
    pub btc_pubkey: [u8; 33],
}

#[event]
pub struct Shielded {
    pub vault: Pubkey,
    pub amount: u64,
}

#[event]
pub struct ConfidentialTransferred {
    pub from_vault: Pubkey,
    pub to_vault: Pubkey,
    /// Shared randomness commitment `r·G` of both legs.
    pub r_commitment: [u8; 33],
}

#[event]
pub struct Traded {
    pub mint: Pubkey,
    pub trader: Pubkey,
    pub is_buy: bool,
    pub sats: u64,
    pub tokens: u64,
    pub fee_sats: u64,
    pub virtual_sats: u64,
    pub virtual_tokens: u64,
}

#[event]
pub struct PairGraduated {
    pub mint: Pubkey,
    pub real_sats: u64,
}

#[event]
pub struct EpochAnchored {
    pub epoch: u32,
    pub root: [u8; 32],
    pub btc_txid: [u8; 32],
    pub btc_height: u32,
}
