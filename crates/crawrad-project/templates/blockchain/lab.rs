//! What the screen does with the chain, with no screen: three people, the block that is
//! being mined, and the changes of who tries to cheat.

use std::time::{Duration, Instant};

use super::chain::{Address, Block, Fault, Ledger, Transfer, Wallet};

/// How many zero bits a block needs. Each one more is twice the work.
pub const WORK: u32 = 16;

pub struct Person {
    pub name: &'static str,
    pub wallet: Wallet,
}

/// A block whose proof is being searched for.
struct Search {
    block: Block,
    /// The block of the chain it takes the place of. `None` when it is a new one.
    place: Option<usize>,
}

#[derive(Default)]
pub struct Lab {
    pub people: Vec<Person>,
    pub ledger: Ledger,
    /// The block shown in detail.
    pub chosen: usize,
    /// What the chain says when it is read again from the first block.
    pub fault: Option<Fault>,
    search: Option<Search>,
    /// The chain the other computers have. They read every block before they take it.
    others: Ledger,
}

impl Lab {
    /// Three people, no coins, and an empty chain.
    pub fn open(work: u32) -> Result<Self, String> {
        let person = |name| Wallet::new().map(|wallet| Person { name, wallet });
        Ok(Lab {
            people: vec![person("Alice")?, person("Bob")?, person("Carol")?],
            ledger: Ledger::new(work),
            others: Ledger::new(work),
            ..Lab::default()
        })
    }

    pub fn name(&self, who: Address) -> &'static str {
        let person = self.people.iter().find(|p| p.wallet.address() == who);
        person.map_or("Somebody", |person| person.name)
    }

    /// `from` signs a transfer, and it waits for the next block.
    pub fn send(&mut self, from: usize, to: usize, amount: u64) -> Result<(), String> {
        let (Some(payer), Some(payee)) = (self.people.get(from), self.people.get(to)) else {
            return Err("Choose who sends and who receives.".into());
        };
        if from == to {
            return Err("Choose two different people.".into());
        }
        let number = self.ledger.next_number(payer.wallet.address());
        let transfer = payer.wallet.send(payee.wallet.address(), amount, number);
        self.ledger
            .send(transfer)
            .map_err(|refusal| format!("Refused: {refusal}."))
    }

    /// Starts to search for the proof of a new block, whose reward is for `miner`.
    pub fn mine(&mut self, miner: usize) {
        if let Some(person) = self.people.get(miner) {
            self.search = Some(Search {
                block: self.ledger.draft(person.wallet.address()),
                place: None,
            });
        }
    }

    /// Starts to do the work of the chosen block again, as it is now.
    pub fn mine_again(&mut self) {
        if let Some(block) = self.ledger.blocks.get(self.chosen) {
            self.search = Some(Search {
                block: Block {
                    proof: 0,
                    ..block.clone()
                },
                place: Some(self.chosen),
            });
        }
    }

    pub fn is_mining(&self) -> bool {
        self.search.is_some()
    }

    /// The numbers tried so far.
    pub fn tried(&self) -> u64 {
        self.search.as_ref().map_or(0, |search| search.block.proof)
    }

    /// Searches for as long as `time`. Gives the numbers it took when it finds the proof.
    pub fn search(&mut self, time: Duration) -> Option<Result<u64, String>> {
        let start = Instant::now();
        let work = self.ledger.difficulty;
        let search = self.search.as_mut()?;
        while !search.block.search(work, 500) {
            if start.elapsed() >= time {
                return None;
            }
        }
        let Search { block, place } = self.search.take()?;
        let tried = block.proof + 1;
        let done = match place {
            Some(at) => {
                self.ledger.blocks[at] = block;
                Ok(tried)
            }
            None => {
                let added = self.ledger.add(block);
                self.others.take_if_better(&self.ledger);
                self.chosen = self.ledger.blocks.len().saturating_sub(1);
                added.map(|()| tried).map_err(|fault| fault.to_string())
            }
        };
        self.fault = self.ledger.check().err();
        Some(done)
    }

    /// Changes an amount inside the chosen block, as someone would who writes in the file.
    pub fn cheat(&mut self) {
        let block = self.ledger.blocks.get_mut(self.chosen);
        if let Some(transfer) = block.and_then(|block| block.transfers.last_mut()) {
            transfer.amount += 100;
            self.fault = self.ledger.check().err();
        }
    }

    pub fn is_changed(&self) -> bool {
        self.ledger.blocks != self.others.blocks
    }

    /// Asks the other computers for their chain, and keeps the better one.
    pub fn ask_others(&mut self) {
        self.ledger.take_if_better(&self.others);
        self.fault = self.ledger.check().err();
    }

    /// Whether nobody can trust the block at `place`: from the first fault on.
    pub fn is_doubtful(&self, place: usize) -> bool {
        self.fault.is_some_and(|fault| place as u64 >= fault.height)
    }

    /// `Alice sent 20 to Bob`.
    pub fn tell(&self, transfer: &Transfer) -> String {
        let (to, amount) = (self.name(transfer.to), transfer.amount);
        match transfer.from {
            Some(from) => format!("{} sent {amount} to {to}", self.name(from)),
            None => format!("{to} mined it: {amount} new coins"),
        }
    }
}

#[cfg(test)]
#[path = "../test/lab/test.rs"]
mod tests;
