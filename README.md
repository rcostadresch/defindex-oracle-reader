# DeFindex Oracle Reader

[PaltaLabs'](https://github.com/paltalabs) [DeFindex](https://github.com/paltalabs/defindex) RWA
strategy,
[`stablebond-wrapper-strategy`](https://github.com/paltalabs/the-strategists/tree/c1de13430f07c68a1e7d898bf4b777cd45de9cfe/contracts/stablebond-wrapper-strategy),
values tokenized treasuries at their SEP-40 oracle NAV. This contract runs that valuation code
without the strategy, so it can read any SEP-40 feed. It holds no funds and has no admin.

It exists to show that a production DeFindex strategy can price a token from a third-party feed.
[MAINNET.md](./MAINNET.md) records it reading a Strata vault's share price, and
[TESTNET.md](./TESTNET.md) the rehearsal.

## Rules

- PaltaLabs' files change by removal only. [PROVENANCE.md](./PROVENANCE.md) maps each one to its
  original.
- Each source is read on its own. Picking the lowest live rate is the strategy's pricing choice,
  so the reader leaves it out.
- A rate has the quote asset's decimals plus 12. At 7-decimal USDC, 1.0 is `10^19`.
- It emits no events. The constructor stores the set once, and the getters change nothing.

## Licence

PaltaLabs' code is MIT ([LICENSE-PALTALABS](./LICENSE-PALTALABS)). The contract links
[`defindex-strategy-core`](https://crates.io/crates/defindex-strategy-core), which is GPL-3.0, so
this repository is GPL-3.0.
