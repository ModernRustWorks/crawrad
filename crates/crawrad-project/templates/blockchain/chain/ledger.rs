//! The chain and its rules. Nobody writes a balance down: it is what the transfers say.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use super::block::Block;
use super::wallet::{Address, Transfer};

/// The new coins in each block, for whoever mined it.
pub const REWARD: u64 = 50;

/// Why a transfer is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Nothing,
    NotSigned,
    NotEnough { has: u64 },
    WrongNumber { expected: u64 },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Nothing => f.write_str("the amount is zero"),
            Refusal::NotSigned => f.write_str("the owner of the coins did not sign this"),
            Refusal::NotEnough { has } => write!(f, "there are only {has} coins to send"),
            Refusal::WrongNumber { expected } => {
                write!(f, "this is not the next transfer: number {expected} is")
            }
        }
    }
}

/// What is wrong with a block, and which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
    pub height: u64,
    pub kind: FaultKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultKind {
    /// It does not carry the fingerprint of the block before.
    Broken,
    /// Nobody did the work: the fingerprint has not enough zeros.
    NoProof,
    /// It does not give its reward once, first, and of the right size.
    WrongReward,
    Transfer(Refusal),
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "in block {}, ", self.height)?;
        match self.kind {
            FaultKind::Broken => f.write_str("the fingerprint of the block before is another"),
            FaultKind::NoProof => f.write_str("there is no proof of work"),
            FaultKind::WrongReward => f.write_str("the reward is not the one of the rules"),
            FaultKind::Transfer(refusal) => write!(f, "a transfer is wrong: {refusal}"),
        }
    }
}

/// The chain, and the transfers that wait for the next block.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Ledger {
    pub blocks: Vec<Block>,
    pub waiting: Vec<Transfer>,
    /// How many zero bits a fingerprint must begin with.
    pub difficulty: u32,
}

impl Ledger {
    /// An empty chain.
    pub fn new(difficulty: u32) -> Self {
        Ledger {
            blocks: Vec::new(),
            waiting: Vec::new(),
            difficulty,
        }
    }

    /// What `who` has in the blocks.
    pub fn balance(&self, who: Address) -> u64 {
        balance(self.mined(), who)
    }

    /// The number of the next transfer of `who`, counting the ones that wait.
    pub fn next_number(&self, who: Address) -> u64 {
        sent(self.mined().chain(&self.waiting), who)
    }

    /// Takes a transfer for the next block, if it keeps the rules.
    pub fn send(&mut self, transfer: Transfer) -> Result<(), Refusal> {
        allowed(&transfer, self.mined().chain(&self.waiting))?;
        self.waiting.push(transfer);
        Ok(())
    }

    /// The next block, with the reward and what waits, still without its proof. Search for
    /// it with [`Block::search`], and hand the block to [`add`](Ledger::add).
    pub fn draft(&self, miner: Address) -> Block {
        let height = self.blocks.len() as u64;
        let mut transfers = vec![Transfer::reward(miner, REWARD, height)];
        transfers.extend(self.waiting.iter().cloned());
        Block {
            height,
            previous: self.blocks.last().map(Block::hash).unwrap_or_default(),
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs()),
            transfers,
            proof: 0,
        }
    }

    /// Adds a block, mined here or by someone else, if it keeps the rules.
    pub fn add(&mut self, block: Block) -> Result<(), Fault> {
        self.fits(&self.blocks, &block)?;
        self.waiting
            .retain(|transfer| !block.transfers.contains(transfer));
        self.blocks.push(block);
        Ok(())
    }

    /// Reads the whole chain again, from the first block, trusting nothing.
    pub fn check(&self) -> Result<(), Fault> {
        self.blocks
            .iter()
            .enumerate()
            .try_for_each(|(i, block)| self.fits(&self.blocks[..i], block))
    }

    /// Takes the chain of someone else when every block of it is valid, and it is longer
    /// than this one or this one is broken. This is how computers that never met agree on
    /// one chain. Says whether it was taken.
    pub fn take_if_better(&mut self, other: &Ledger) -> bool {
        let better = other.difficulty == self.difficulty
            && (other.blocks.len() > self.blocks.len() || self.check().is_err())
            && other.check().is_ok();
        if better {
            self.blocks = other.blocks.clone();
            // What waited may be in a block now, or not be possible any more.
            for transfer in std::mem::take(&mut self.waiting) {
                let _ = self.send(transfer);
            }
        }
        better
    }

    fn fits(&self, before: &[Block], block: &Block) -> Result<(), Fault> {
        let fault = |kind| Fault {
            height: before.len() as u64,
            kind,
        };
        let previous = before.last().map(Block::hash).unwrap_or_default();
        if block.previous != previous || block.height != before.len() as u64 {
            return Err(fault(FaultKind::Broken));
        }
        if block.hash().leading_zeros() < self.difficulty {
            return Err(fault(FaultKind::NoProof));
        }
        let Some((reward, transfers)) = block.transfers.split_first() else {
            return Err(fault(FaultKind::WrongReward));
        };
        if *reward != Transfer::reward(reward.to, REWARD, block.height) {
            return Err(fault(FaultKind::WrongReward));
        }
        let old = || before.iter().flat_map(|block| &block.transfers);
        for (i, transfer) in transfers.iter().enumerate() {
            allowed(transfer, old().chain(&transfers[..i]))
                .map_err(|refusal| fault(FaultKind::Transfer(refusal)))?;
        }
        Ok(())
    }

    fn mined(&self) -> impl Iterator<Item = &Transfer> + Clone {
        self.blocks.iter().flat_map(|block| &block.transfers)
    }
}

/// Whether `transfer` can come after `before`.
fn allowed<'a>(
    transfer: &Transfer,
    before: impl Iterator<Item = &'a Transfer> + Clone,
) -> Result<(), Refusal> {
    let Some(from) = transfer.from.filter(|_| transfer.is_signed()) else {
        return Err(Refusal::NotSigned);
    };
    if transfer.amount == 0 {
        return Err(Refusal::Nothing);
    }
    let expected = sent(before.clone(), from);
    if transfer.number != expected {
        return Err(Refusal::WrongNumber { expected });
    }
    let has = balance(before, from);
    if transfer.amount > has {
        return Err(Refusal::NotEnough { has });
    }
    Ok(())
}

fn balance<'a>(transfers: impl Iterator<Item = &'a Transfer>, who: Address) -> u64 {
    transfers.fold(0, |total: u64, transfer| {
        let received = if transfer.to == who {
            transfer.amount
        } else {
            0
        };
        let paid = if transfer.from == Some(who) {
            transfer.amount
        } else {
            0
        };
        (total + received).saturating_sub(paid)
    })
}

fn sent<'a>(transfers: impl Iterator<Item = &'a Transfer>, who: Address) -> u64 {
    transfers
        .filter(|transfer| transfer.from == Some(who))
        .count() as u64
}
