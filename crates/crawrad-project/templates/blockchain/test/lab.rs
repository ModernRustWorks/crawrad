use super::*;

const LONG: Duration = Duration::from_secs(60);

fn mined(lab: &mut Lab, miner: usize) {
    lab.mine(miner);
    assert!(lab.is_mining());
    let tried = lab.search(LONG).expect("found").expect("a good block");
    assert!(tried > 0 && !lab.is_mining());
}

/// Alice mined, paid 20 to Bob, and Carol mined that.
fn story() -> Lab {
    let mut lab = Lab::open(6).expect("three wallets");
    mined(&mut lab, 0);
    lab.send(0, 1, 20).expect("she has 50");
    mined(&mut lab, 2);
    lab
}

#[test]
fn a_transfer_is_in_the_block_that_is_mined_after_it() {
    let lab = story();
    assert_eq!(lab.chosen, 1);
    let told: Vec<String> = lab.ledger.blocks[1]
        .transfers
        .iter()
        .map(|transfer| lab.tell(transfer))
        .collect();
    assert_eq!(
        told,
        ["Carol mined it: 50 new coins", "Alice sent 20 to Bob"]
    );
    let coins = |who: usize| lab.ledger.balance(lab.people[who].wallet.address());
    assert_eq!([coins(0), coins(1), coins(2)], [30, 20, 50]);
}

#[test]
fn a_refusal_says_why() {
    let mut lab = story();
    assert_eq!(
        lab.send(1, 0, 21),
        Err("Refused: there are only 20 coins to send.".into())
    );
    assert!(lab.send(1, 1, 1).is_err());
    assert!(lab.send(1, 9, 1).is_err());
}

#[test]
fn a_change_is_found_the_work_does_not_hide_it() {
    let mut lab = story();
    mined(&mut lab, 1);
    lab.chosen = 1;
    lab.cheat();
    assert!(lab.is_changed());
    assert_eq!(
        [0, 1, 2].map(|place| lab.is_doubtful(place)),
        [false, true, true]
    );
    lab.mine_again();
    lab.search(LONG).expect("found").expect("mined");
    let fault = lab.fault.expect("still wrong").to_string();
    assert_eq!(
        fault,
        "in block 1, a transfer is wrong: the owner of the coins did not sign this"
    );
    lab.ask_others();
    assert!(lab.fault.is_none() && !lab.is_changed());
}

#[test]
fn an_empty_chain_has_nothing_to_change() {
    let mut lab = Lab::open(6).expect("three wallets");
    lab.cheat();
    lab.mine_again();
    lab.ask_others();
    assert!(!lab.is_changed() && !lab.is_mining() && lab.fault.is_none());
    assert_eq!(lab.search(LONG), None);
}
