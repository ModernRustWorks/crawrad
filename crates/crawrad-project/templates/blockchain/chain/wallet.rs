//! Who owns what: a pair of keys. The public one is the address, the secret one signs.

use std::fmt;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

use super::hash::Hash;

/// Where coins can be sent: a public key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address(pub [u8; 32]);

impl Address {
    /// The first letters, enough to recognise it on the screen.
    pub fn short(&self) -> String {
        self.to_string()[..10].to_string()
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Hash(self.0).fmt(f)
    }
}

/// A secret key. Whoever has it can spend what its address received, and nobody can give it
/// back if it is lost.
pub struct Wallet {
    key: SigningKey,
}

impl Wallet {
    /// A new one, with a key nobody has.
    pub fn new() -> Result<Self, String> {
        let mut secret = [0; 32];
        getrandom::fill(&mut secret).map_err(|error| error.to_string())?;
        Ok(Wallet {
            key: SigningKey::from_bytes(&secret),
        })
    }

    pub fn address(&self) -> Address {
        Address(self.key.verifying_key().to_bytes())
    }

    /// A signed transfer. `number` is how many this wallet has sent before: with it, the
    /// same transfer cannot be used twice.
    pub fn send(&self, to: Address, amount: u64, number: u64) -> Transfer {
        let mut transfer = Transfer {
            from: Some(self.address()),
            to,
            amount,
            number,
            signature: Vec::new(),
        };
        let signature = self.key.sign(&transfer.id().0);
        transfer.signature = signature.to_bytes().to_vec();
        transfer
    }
}

/// Coins that change hands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    /// Who pays. `None` in the reward of a block, whose coins are new.
    pub from: Option<Address>,
    pub to: Address,
    pub amount: u64,
    pub number: u64,
    pub signature: Vec<u8>,
}

impl Transfer {
    /// The new coins of the block at `height`, for whoever mined it.
    pub fn reward(to: Address, amount: u64, height: u64) -> Self {
        Transfer {
            from: None,
            to,
            amount,
            number: height,
            signature: Vec::new(),
        }
    }

    /// The fingerprint of what it says. The signature signs this, so it is not in it.
    pub fn id(&self) -> Hash {
        let from = self.from.map_or([0; 32], |from| from.0);
        Hash::of(&[
            &from,
            &self.to.0,
            &self.amount.to_le_bytes(),
            &self.number.to_le_bytes(),
        ])
    }

    /// Whether the owner of the coins signed exactly this.
    pub fn is_signed(&self) -> bool {
        let Some(from) = self.from else { return false };
        let (Ok(key), Ok(signature)) = (
            VerifyingKey::from_bytes(&from.0),
            Signature::from_slice(&self.signature),
        ) else {
            return false;
        };
        key.verify_strict(&self.id().0, &signature).is_ok()
    }
}
