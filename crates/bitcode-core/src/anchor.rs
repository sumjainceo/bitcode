//! Bitcoin anchor payloads.
//!
//! An anchor commits an epoch's Merkle root to the Bitcoin blockchain inside a
//! standard, prunable `OP_RETURN` output. The payload is 41 bytes, well within
//! the 80-byte standardness limit:
//!
//! ```text
//! offset  size  field
//! 0       4     magic    "BTCD"
//! 4       1     version  0x01
//! 5       4     epoch    big-endian u32
//! 9       32    merkle root
//! ```
//!
//! The resulting script is `OP_RETURN OP_PUSHBYTES_41 <payload>`.

use crate::merkle::Hash;
use crate::{Error, Result};

/// Payload magic bytes.
pub const MAGIC: [u8; 4] = *b"BTCD";
/// Current payload version.
pub const VERSION: u8 = 1;
/// Encoded payload length in bytes.
pub const PAYLOAD_LEN: usize = 41;
/// Length of the full `OP_RETURN` script.
pub const SCRIPT_LEN: usize = PAYLOAD_LEN + 2;

const OP_RETURN: u8 = 0x6a;

/// A decoded anchor commitment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    /// Sequential epoch number.
    pub epoch: u32,
    /// Merkle root of every launch manifest in the epoch.
    pub root: Hash,
}

impl Anchor {
    /// Encodes the 41-byte payload.
    pub fn to_payload(&self) -> [u8; PAYLOAD_LEN] {
        let mut out = [0u8; PAYLOAD_LEN];
        out[..4].copy_from_slice(&MAGIC);
        out[4] = VERSION;
        out[5..9].copy_from_slice(&self.epoch.to_be_bytes());
        out[9..].copy_from_slice(&self.root);
        out
    }

    /// Encodes the full `OP_RETURN` locking script.
    pub fn to_script(&self) -> [u8; SCRIPT_LEN] {
        let mut out = [0u8; SCRIPT_LEN];
        out[0] = OP_RETURN;
        out[1] = PAYLOAD_LEN as u8; // OP_PUSHBYTES_41
        out[2..].copy_from_slice(&self.to_payload());
        out
    }

    /// Decodes a 41-byte payload.
    pub fn from_payload(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != PAYLOAD_LEN || bytes[..4] != MAGIC || bytes[4] != VERSION {
            return Err(Error::InvalidPayload);
        }
        let epoch = u32::from_be_bytes([bytes[5], bytes[6], bytes[7], bytes[8]]);
        let mut root = [0u8; 32];
        root.copy_from_slice(&bytes[9..]);
        Ok(Anchor { epoch, root })
    }

    /// Decodes an `OP_RETURN` script produced by [`Anchor::to_script`].
    pub fn from_script(script: &[u8]) -> Result<Self> {
        if script.len() != SCRIPT_LEN || script[0] != OP_RETURN || script[1] as usize != PAYLOAD_LEN {
            return Err(Error::InvalidPayload);
        }
        Self::from_payload(&script[2..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let a = Anchor { epoch: 42, root: [7u8; 32] };
        assert_eq!(Anchor::from_script(&a.to_script()).unwrap(), a);
        assert_eq!(Anchor::from_payload(&a.to_payload()).unwrap(), a);
    }

    #[test]
    fn fits_standard_op_return() {
        const { assert!(PAYLOAD_LEN <= 80) };
    }

    #[test]
    fn golden_prefix() {
        let s = Anchor { epoch: 1, root: [0u8; 32] }.to_script();
        assert_eq!(&s[..11], &[0x6a, 0x29, b'B', b'T', b'C', b'D', 0x01, 0, 0, 0, 1]);
    }

    #[test]
    fn rejects_bad_magic_and_version() {
        let mut p = Anchor { epoch: 1, root: [1; 32] }.to_payload();
        p[0] = b'X';
        assert_eq!(Anchor::from_payload(&p), Err(Error::InvalidPayload));
        let mut p = Anchor { epoch: 1, root: [1; 32] }.to_payload();
        p[4] = 2;
        assert_eq!(Anchor::from_payload(&p), Err(Error::InvalidPayload));
        assert_eq!(Anchor::from_payload(&p[..40]), Err(Error::InvalidPayload));
    }
}
