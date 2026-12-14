//! Canonical launch manifest encoding.
//!
//! A manifest is the immutable description of a token launch. Its SHA-256
//! digest is what the creator signs with their Bitcoin key and what becomes a
//! leaf in the epoch Merkle tree.
//!
//! ```text
//! "BCM1" | creator[32] | mint[32] | u8 len | name | u8 len | symbol
//!        | u16le len | uri | btc_pubkey[33] | slot u64le
//! ```

use alloc::vec::Vec;
use sha2::{Digest, Sha256};

use crate::merkle::Hash;
use crate::{Error, Result};

/// Manifest magic / version tag.
pub const MANIFEST_TAG: [u8; 4] = *b"BCM1";
/// Maximum token name length in bytes.
pub const MAX_NAME_LEN: usize = 32;
/// Maximum ticker length in bytes.
pub const MAX_SYMBOL_LEN: usize = 10;
/// Maximum metadata URI length in bytes.
pub const MAX_URI_LEN: usize = 200;

/// A token launch description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchManifest<'a> {
    /// Solana address of the creator wallet.
    pub creator: [u8; 32],
    /// Solana address of the SPL mint.
    pub mint: [u8; 32],
    /// Human readable token name.
    pub name: &'a str,
    /// Ticker symbol, upper-case ASCII.
    pub symbol: &'a str,
    /// Off-chain metadata URI.
    pub uri: &'a str,
    /// Compressed secp256k1 public key of the creator's Bitcoin wallet.
    pub btc_pubkey: [u8; 33],
    /// Solana slot at which the launch was created.
    pub slot: u64,
}

impl LaunchManifest<'_> {
    /// Validates field lengths and the ticker alphabet.
    pub fn validate(&self) -> Result<()> {
        let ok = !self.name.is_empty()
            && self.name.len() <= MAX_NAME_LEN
            && !self.symbol.is_empty()
            && self.symbol.len() <= MAX_SYMBOL_LEN
            && self.symbol.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            && self.uri.len() <= MAX_URI_LEN
            && matches!(self.btc_pubkey[0], 0x02 | 0x03);
        if ok {
            Ok(())
        } else {
            Err(Error::InvalidPayload)
        }
    }

    /// Canonical byte encoding.
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut out =
            Vec::with_capacity(4 + 64 + 4 + self.name.len() + self.symbol.len() + self.uri.len() + 41);
        out.extend_from_slice(&MANIFEST_TAG);
        out.extend_from_slice(&self.creator);
        out.extend_from_slice(&self.mint);
        out.push(self.name.len() as u8);
        out.extend_from_slice(self.name.as_bytes());
        out.push(self.symbol.len() as u8);
        out.extend_from_slice(self.symbol.as_bytes());
        out.extend_from_slice(&(self.uri.len() as u16).to_le_bytes());
        out.extend_from_slice(self.uri.as_bytes());
        out.extend_from_slice(&self.btc_pubkey);
        out.extend_from_slice(&self.slot.to_le_bytes());
        Ok(out)
    }

    /// SHA-256 digest of the canonical encoding.
    pub fn digest(&self) -> Result<Hash> {
        Ok(Sha256::digest(self.encode()?).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> LaunchManifest<'static> {
        let mut pk = [0x11u8; 33];
        pk[0] = 0x02;
        LaunchManifest {
            creator: [1; 32],
            mint: [2; 32],
            name: "Orange Pill",
            symbol: "OPILL",
            uri: "ipfs://bafy.../opill.json",
            btc_pubkey: pk,
            slot: 312_000_000,
        }
    }

    #[test]
    fn encoding_is_deterministic() {
        assert_eq!(sample().digest().unwrap(), sample().digest().unwrap());
        assert_eq!(&sample().encode().unwrap()[..4], b"BCM1");
    }

    #[test]
    fn any_field_change_changes_digest() {
        let mut m = sample();
        let d = m.digest().unwrap();
        m.slot += 1;
        assert_ne!(d, m.digest().unwrap());
    }

    #[test]
    fn rejects_bad_symbol_and_key() {
        let mut m = sample();
        m.symbol = "opill";
        assert!(m.validate().is_err());
        let mut m = sample();
        m.btc_pubkey[0] = 0x04;
        assert!(m.validate().is_err());
    }
}
