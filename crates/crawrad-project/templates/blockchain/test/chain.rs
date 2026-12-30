use super::ledger::{FaultKind, Refusal};
use super::*;

/// Few zeros, so that a test mines in no time.
const EASY: u32 = 6;

fn wallet() -> Wallet {
    Wallet::new().expect("a random key")
}

fn mine(ledger: &mut Ledger, miner: &Wallet) {
    let mut block = ledger.draft(miner.address());
    while !block.search(ledger.difficulty, 1000) {}
    ledger.add(block).expect("a good block");
}

/// Ana mined a block and paid 20 to Bruno in the next, which Bruno mined.
fn story() -> (Ledger, Wallet, Wallet) {
    let (ana, bruno) = (wallet(), wallet());
    let mut ledger = Ledger::new(EASY);
    mine(&mut ledger, &ana);
    ledger
        .send(ana.send(bruno.address(), 20, 0))
        .expect("she has 50");
    mine(&mut ledger, &bruno);
    (ledger, ana, bruno)
}

#[test]
fn the_balances_are_what_the_transfers_say() {
    let (ledger, ana, bruno) = story();
    assert_eq!(ledger.balance(ana.address()), REWARD - 20);
    assert_eq!(ledger.balance(bruno.address()), REWARD + 20);
    assert!(ledger.waiting.is_empty());
    assert_eq!(ledger.check(), Ok(()));
}

#[test]
fn a_transfer_against_the_rules_is_refused() {
    let (mut ledger, ana, bruno) = story();
    let (a, b) = (ana.address(), bruno.address());
    assert_eq!(ledger.send(ana.send(b, 0, 1)), Err(Refusal::Nothing));
    assert_eq!(
        ledger.send(ana.send(b, 31, 1)),
        Err(Refusal::NotEnough { has: 30 })
    );
    // The same one twice.
    assert_eq!(
        ledger.send(ana.send(b, 20, 0)),
        Err(Refusal::WrongNumber { expected: 1 })
    );
    // Bruno signs a transfer of Ana's coins.
    let mut stolen = bruno.send(b, 10, 1);
    stolen.from = Some(a);
    assert_eq!(ledger.send(stolen), Err(Refusal::NotSigned));
    // Ana signed 10, not 30.
    let mut raised = ana.send(b, 10, 1);
    raised.amount = 30;
    assert_eq!(ledger.send(raised), Err(Refusal::NotSigned));
    // What waits is already spent.
    assert_eq!(ledger.send(ana.send(b, 25, 1)), Ok(()));
    assert_eq!(
        ledger.send(ana.send(b, 25, 2)),
        Err(Refusal::NotEnough { has: 5 })
    );
}

#[test]
fn a_changed_block_is_found_and_mining_it_again_does_not_hide_it() {
    let (mut ledger, ana, _) = story();
    mine(&mut ledger, &ana);
    let kind = |ledger: &Ledger| ledger.check().map_err(|fault| (fault.height, fault.kind));

    // The signature is of 20 coins. With the work done again, that is what gives it away.
    ledger.blocks[1].transfers[1].amount = 5;
    while !ledger.blocks[1].search(EASY, 1000) {}
    assert_eq!(
        kind(&ledger),
        Err((1, FaultKind::Transfer(Refusal::NotSigned)))
    );

    // An honest looking change, of the time, breaks the tie to the next block.
    let (mut ledger, ana, _) = story();
    mine(&mut ledger, &ana);
    ledger.blocks[1].time += 1;
    while !ledger.blocks[1].search(EASY, 1000) {}
    assert_eq!(kind(&ledger), Err((2, FaultKind::Broken)));
}

#[test]
fn a_block_with_no_work_or_too_large_a_reward_is_refused() {
    let (mut ledger, ana, _) = story();
    let mut block = ledger.draft(ana.address());
    while block.hash().leading_zeros() >= EASY {
        block.proof += 1;
    }
    let fault = ledger.add(block.clone()).expect_err("no work");
    assert_eq!(fault.kind, FaultKind::NoProof);
    block.transfers[0].amount = 1000;
    while !block.search(EASY, 1000) {}
    let fault = ledger.add(block).expect_err("too much");
    assert_eq!(fault.kind, FaultKind::WrongReward);
    assert_eq!(ledger.blocks.len(), 2);
}

#[test]
fn the_longer_valid_chain_is_the_one_that_stays() {
    let (mut mine_here, ana, bruno) = story();
    let mut there = mine_here.clone();
    assert!(!mine_here.take_if_better(&there), "as long is not longer");
    mine(&mut there, &bruno);

    let mut cheat = there.clone();
    cheat.blocks[0].transfers[0].amount = 1000;
    assert!(!mine_here.take_if_better(&cheat));

    mine_here
        .send(ana.send(bruno.address(), 5, 1))
        .expect("she has it");
    assert!(mine_here.take_if_better(&there));
    assert_eq!(mine_here.blocks, there.blocks);
    assert_eq!(mine_here.waiting.len(), 1, "what waited still waits");

    // One that was tampered with is given up for a valid one of the same length.
    mine_here.blocks[1].time += 1;
    assert!(mine_here.take_if_better(&there));
    assert_eq!(mine_here.blocks, there.blocks);
}

#[test]
fn one_letter_changes_the_whole_fingerprint() {
    let (a, b) = (Hash::of(&[b"block"]), Hash::of(&[b"black"]));
    let same = a.0.iter().zip(b.0).filter(|(x, y)| **x == *y).count();
    assert!(same < 6);
    assert_eq!(
        Hash::of(&[b"abc"]).to_string(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
