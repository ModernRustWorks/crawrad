//! A blockchain small enough to read in one sitting, and complete enough to work.
//!
//! Read the files in this order:
//!
//! 1. `hash.rs`: the fingerprint that ties everything together.
//! 2. `wallet.rs`: who owns what, and how a transfer proves it.
//! 3. `block.rs`: a page of transfers, tied to the page before.
//! 4. `ledger.rs`: the rules, the balances and the mining.
//!
//! It is made to learn from. It has no network, and nothing in it is money.

pub mod block;
pub mod hash;
pub mod ledger;
pub mod wallet;

pub use block::Block;
pub use hash::Hash;
pub use ledger::{Fault, Ledger, REWARD};
pub use wallet::{Address, Transfer, Wallet};

#[cfg(test)]
#[path = "../../test/chain/test.rs"]
mod test;
