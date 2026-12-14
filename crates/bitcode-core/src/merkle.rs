//! Domain-separated SHA-256 Merkle tree.
//!
//! Bitcode batches launch manifests into epochs. Each epoch produces a Merkle
//! root that is committed to Bitcoin (see [`crate::anchor`]). Any holder can
//! later prove that a launch was part of an anchored epoch with an
//! `O(log n)` inclusion proof.
//!
//! * leaf   = `SHA256(0x00 || data)`
//! * node   = `SHA256(0x01 || left || right)`
//! * an odd node at the end of a level is promoted unchanged (no duplication,
//!   which avoids the CVE-2012-2459 style ambiguity of Bitcoin's own tree).

use alloc::vec::Vec;
use sha2::{Digest, Sha256};

use crate::{Error, Result};

/// A 32-byte hash.
pub type Hash = [u8; 32];

const LEAF_PREFIX: u8 = 0x00;
const NODE_PREFIX: u8 = 0x01;

/// Hashes raw leaf data.
pub fn hash_leaf(data: &[u8]) -> Hash {
    let mut h = Sha256::new();
    h.update([LEAF_PREFIX]);
    h.update(data);
    h.finalize().into()
}

/// Hashes two child nodes.
pub fn hash_node(left: &Hash, right: &Hash) -> Hash {
    let mut h = Sha256::new();
    h.update([NODE_PREFIX]);
    h.update(left);
    h.update(right);
    h.finalize().into()
}

/// Position of a sibling in an inclusion proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Sibling is on the left.
    Left,
    /// Sibling is on the right.
    Right,
}

/// One step of an inclusion proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProofStep {
    /// Sibling hash.
    pub hash: Hash,
    /// Which side the sibling sits on.
    pub side: Side,
}

/// A fully materialised Merkle tree.
#[derive(Debug, Clone)]
pub struct MerkleTree {
    levels: Vec<Vec<Hash>>,
}

impl MerkleTree {
    /// Builds a tree from already-hashed leaves.
    pub fn from_leaves(leaves: Vec<Hash>) -> Self {
        let mut levels = Vec::new();
        if leaves.is_empty() {
            return MerkleTree { levels };
        }
        levels.push(leaves);
        while levels.last().map(|l| l.len()).unwrap_or(0) > 1 {
            let prev = levels.last().unwrap();
            let next: Vec<Hash> = prev
                .chunks(2)
                .map(|pair| match pair {
                    [l, r] => hash_node(l, r),
                    [single] => *single,
                    _ => unreachable!(),
                })
                .collect();
            levels.push(next);
        }
        MerkleTree { levels }
    }

    /// Builds a tree from raw leaf payloads.
    pub fn from_data<I, D>(items: I) -> Self
    where
        I: IntoIterator<Item = D>,
        D: AsRef<[u8]>,
    {
        Self::from_leaves(items.into_iter().map(|d| hash_leaf(d.as_ref())).collect())
    }

    /// Root hash, or all zeroes for an empty tree.
    pub fn root(&self) -> Hash {
        self.levels.last().and_then(|l| l.first().copied()).unwrap_or([0u8; 32])
    }

    /// Number of leaves.
    pub fn len(&self) -> usize {
        self.levels.first().map(|l| l.len()).unwrap_or(0)
    }

    /// `true` if the tree has no leaves.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Inclusion proof for the leaf at `index`.
    pub fn proof(&self, mut index: usize) -> Option<Vec<ProofStep>> {
        if index >= self.len() {
            return None;
        }
        let mut steps = Vec::new();
        for level in &self.levels[..self.levels.len() - 1] {
            let sibling = index ^ 1;
            if sibling < level.len() {
                let side = if sibling < index { Side::Left } else { Side::Right };
                steps.push(ProofStep { hash: level[sibling], side });
            }
            index /= 2;
        }
        Some(steps)
    }
}

/// Verifies that `leaf` is included under `root`.
pub fn verify(leaf: &Hash, proof: &[ProofStep], root: &Hash) -> Result<()> {
    let computed = proof.iter().fold(*leaf, |acc, step| match step.side {
        Side::Left => hash_node(&step.hash, &acc),
        Side::Right => hash_node(&acc, &step.hash),
    });
    if &computed == root {
        Ok(())
    } else {
        Err(Error::InvalidProof)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;

    #[test]
    fn single_leaf_root_is_leaf_hash() {
        let t = MerkleTree::from_data(["bitcode"]);
        assert_eq!(t.root(), hash_leaf(b"bitcode"));
        assert!(t.proof(0).unwrap().is_empty());
    }

    #[test]
    fn known_vector() {
        let t = MerkleTree::from_data(["a", "b", "c"]);
        let ab = hash_node(&hash_leaf(b"a"), &hash_leaf(b"b"));
        assert_eq!(t.root(), hash_node(&ab, &hash_leaf(b"c")));
    }

    #[test]
    fn every_proof_verifies_for_many_sizes() {
        for n in 1..=33usize {
            let data: Vec<_> = (0..n).map(|i| format!("launch-{i}")).collect();
            let t = MerkleTree::from_data(&data);
            for (i, d) in data.iter().enumerate() {
                let p = t.proof(i).unwrap();
                verify(&hash_leaf(d.as_bytes()), &p, &t.root()).unwrap();
            }
        }
    }

    #[test]
    fn tampered_leaf_fails() {
        let t = MerkleTree::from_data(["a", "b", "c", "d"]);
        let p = t.proof(2).unwrap();
        assert_eq!(verify(&hash_leaf(b"x"), &p, &t.root()), Err(Error::InvalidProof));
    }

    #[test]
    fn leaf_and_node_domains_differ() {
        let l = hash_leaf(b"a");
        assert_ne!(hash_leaf(&[l, l].concat()), hash_node(&l, &l));
    }
}
