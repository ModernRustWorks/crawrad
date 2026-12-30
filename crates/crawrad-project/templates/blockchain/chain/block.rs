//! A page of transfers. It carries the fingerprint of the page before, so changing an old
//! page changes every one after it.

use super::hash::Hash;
use super::wallet::Transfer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// Its place in the chain, from 0.
    pub height: u64,
    /// The fingerprint of the block before.
    pub previous: Hash,
    /// When it was made, in seconds since 1970.
    pub time: u64,
    pub transfers: Vec<Transfer>,
    /// The number that was searched for, so that the fingerprint begins with enough zeros.
    pub proof: u64,
}

impl Block {
    /// The fingerprint of everything in it.
    pub fn hash(&self) -> Hash {
        self.hash_with(self.transfers_hash(), self.proof)
    }

    /// Tries `tries` numbers, from the one it has, and says whether it found the proof. In
    /// steps, so that a program can show how it goes and stop when it wants.
    pub fn search(&mut self, difficulty: u32, tries: u64) -> bool {
        let transfers = self.transfers_hash();
        for _ in 0..tries {
            if self.hash_with(transfers, self.proof).leading_zeros() >= difficulty {
                return true;
            }
            self.proof = self.proof.wrapping_add(1);
        }
        false
    }

    fn transfers_hash(&self) -> Hash {
        let each = self
            .transfers
            .iter()
            .map(|transfer| Hash::of(&[&transfer.id().0, &transfer.signature]))
            .collect();
        Hash::of_all(each)
    }

    fn hash_with(&self, transfers: Hash, proof: u64) -> Hash {
        Hash::of(&[
            &self.height.to_le_bytes(),
            &self.previous.0,
            &self.time.to_le_bytes(),
            &transfers.0,
            &proof.to_le_bytes(),
        ])
    }
}
