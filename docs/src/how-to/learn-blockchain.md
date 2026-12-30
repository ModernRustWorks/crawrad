# Learn how a blockchain works

**New Project > Examples > Blockchain** creates a working chain and a screen to play with
it. It is made to be read and changed: it has no network, and nothing in it is money.

## Play with it

Run the project, and:

1. Press **Mine**. The first block gives Alice 50 coins: coins only come from mining.
2. Press **Sign and send**. Alice signs a transfer to Bob, and it waits for the next block.
3. Mine again. The transfer is in block 1, which carries the fingerprint of block 0.
4. Choose block 1 and press **Cheat: change an amount**. The fingerprint is another now, so
   that block and every one after it turn red.
5. Press **Mine it again**. The work is done, and the block is still refused: Alice never
   signed that amount.
6. Press **Ask the others**. The other computers have a chain with every block valid, and
   it takes the place of the broken one.

## Read it

The chain is in `src/form_main/chain/`, with no screen in it. Read the files in this order:

| File | What it holds |
|---|---|
| `hash.rs` | The fingerprint that ties everything together |
| `wallet.rs` | The keys: who owns what, and how a transfer proves it |
| `block.rs` | A page of transfers, and the search for its proof |
| `ledger.rs` | The rules, the balances, and which chain is the good one |

`lab.rs` is what the screen does with the chain, and `view.rs` is what it draws. The tests
in `src/test/` tell the same story in code: change a rule, and see which one fails.

## Change it

- **More or less work**: `WORK` in `lab.rs`. Each bit more takes twice as long to find.
- **The reward**: `REWARD` in `ledger.rs`.
- **More people**: the list in `Lab::open`.
- **A fee for the miner**: a new number in `Transfer`, inside what is signed, and one more
  rule in `Ledger::fits`.
