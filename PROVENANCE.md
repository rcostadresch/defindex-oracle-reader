# Provenance

The oracle code comes from PaltaLabs'
[`the-strategists`](https://github.com/paltalabs/the-strategists) at commit
`c1de13430f07c68a1e7d898bf4b777cd45de9cfe`, in `contracts/stablebond-wrapper-strategy`. It is MIT,
"Copyright (c) 2026 PaltaLabs".

## Copied files

Each file keeps its original name and changes by removal only. A removal can shorten an import
list.

| File | Removed |
|---|---|
| `src/oracles.rs` | The `RedStoneClient` import, the `RedStone` arms of `live_decimals` and `read_rate`, and `market_check` |
| `src/math.rs` | `BPS_DENOMINATOR` from an import, the share and bps helpers after `rate_from_price`, and their tests |
| `src/constants.rs` | Every constant except `SCALAR_12`, `MAX_TTL_SECONDS`, `MAX_DECIMALS`, `MAX_ORACLES` and `MAX_RATE` |
| `src/storage.rs` | The `RedStone` variant, `Venue`, the pending proposals, every `Config` and `Params` field except `asset_decimals` and `oracles`, every `DataKey` except `Config` and `Params`, the persistent TTL helpers, and every helper after `get_params` |
| `src/testutils.rs` | Unused imports and constants, and every mock except `MockSep40` |
| `src/test_oracles.rs` | The RedStone tests and assertions |

`test_oracles.rs` also calls the reader's `setup()` instead of `setup(cfg_aqua7())`, so it runs
without the strategy. `src/test_constructor.rs` splits PaltaLabs' three oracle-set constructor
tests into one test per case and keeps their `try_construct` pattern.

`src/lib.rs`, `src/fixture.rs` and `src/test_reader.rs` are new. They follow the conventions the
copied code sets, such as `get_*` getters that refresh the instance TTL and return
`Result<_, StrategyError>`.

## Check it

```sh
git clone https://github.com/paltalabs/the-strategists /tmp/the-strategists
git -C /tmp/the-strategists checkout c1de13430f07c68a1e7d898bf4b777cd45de9cfe
for f in oracles math constants storage testutils test_oracles; do
  diff /tmp/the-strategists/contracts/stablebond-wrapper-strategy/src/$f.rs src/$f.rs
done
```

Each `>` line is a shortened import or the `setup()` change.

## Known leftovers

- `Config { asset_decimals: 0, ..f.config() }` in `test_oracles.rs` keeps its update syntax with
  one field left, so `src/lib.rs` allows `clippy::needless_update` on that module.
- PaltaLabs' files keep their own formatting, so `cargo fmt --check` reports them.
