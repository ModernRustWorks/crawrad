//! The fingerprint of some bytes: 32 bytes that change completely when any of them does.

use std::fmt;

use sha2::{Digest, Sha256};

/// A SHA-256 fingerprint. Nobody knows how to find bytes that give a chosen one, except by
/// trying: that is what mining is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hash(pub [u8; 32]);

impl Hash {
    /// The fingerprint of `parts`, one after the other.
    pub fn of(parts: &[&[u8]]) -> Self {
        let mut hasher = Sha256::new();
        for part in parts {
            hasher.update(part);
        }
        Hash(hasher.finalize().into())
    }

    /// One fingerprint for a whole list: each two make one, until one is left. It is called
    /// a Merkle tree, and with it a chain can prove that something is in a block without
    /// showing the rest.
    pub fn of_all(mut hashes: Vec<Hash>) -> Self {
        if hashes.is_empty() {
            return Hash::default();
        }
        while hashes.len() > 1 {
            hashes = hashes
                .chunks(2)
                .map(|two| Hash::of(&[&two[0].0, &two[two.len() - 1].0]))
                .collect();
        }
        hashes[0]
    }

    /// How many bits are zero at the beginning. One more is twice as hard to find.
    pub fn leading_zeros(&self) -> u32 {
        let mut zeros = 0;
        for byte in self.0 {
            zeros += byte.leading_zeros();
            if byte != 0 {
                break;
            }
        }
        zeros
    }

    /// The first letters, enough to recognise it on the screen.
    pub fn short(&self) -> String {
        self.to_string()[..10].to_string()
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}
