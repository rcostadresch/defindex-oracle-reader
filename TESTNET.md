# Testnet run

On 14 December 2026 this contract was deployed to Stellar testnet with the SEP-40 feed of a
[Strata](https://github.com/BootNodeDev/strata-vault-kit) vault. It read the vault's share price
(bvUSDC) the way PaltaLabs' DeFindex RWA strategy reads a tokenized treasury.

## Result

| Source | Value |
|---|---|
| Strata feed, `lastprice(bvUSDC)` | `100000000000000` at 14 decimals (1.00), timestamp `1797274633` |
| This contract, `get_rates()` | `["10000000000000000000"]`, which is 1.0 USDC per bvUSDC at 19 decimals |

PaltaLabs' `rate_from_price` multiplies a 14-decimal price by `10^5` for 7-decimal USDC, so the two
rows match.

## Identifiers

| What | Value |
|---|---|
| Contract | [`CD3V4PUYV2K6KYYMLMNB62U3NGQTRMZONM66UL32KII4QRGWFHNRPR5F`](https://stellar.expert/explorer/testnet/contract/CD3V4PUYV2K6KYYMLMNB62U3NGQTRMZONM66UL32KII4QRGWFHNRPR5F) |
| Deployer | [`GDHZPHMOIWT7GUM3OZEYBRTH535QMFWZQIK3SJ4IXD3QVWJYO7LIWQBN`](https://stellar.expert/explorer/testnet/account/GDHZPHMOIWT7GUM3OZEYBRTH535QMFWZQIK3SJ4IXD3QVWJYO7LIWQBN), funded by Friendbot and unrelated to Strata's keys |
| Wasm SHA-256 | `3a54d446dca32d7c492fb9cfc63af1952e55ccea89177cc64cf1b1a41e11f36d` (7,380 bytes) |
| Upload | [`c59324da…e558a`](https://stellar.expert/explorer/testnet/tx/c59324dab5cffe43db6a7d9f8e58785cbf00c97b6b88834521e8a4ba9d8e558a) |
| Deploy | [`fc0b9e2c…6e93`](https://stellar.expert/explorer/testnet/tx/fc0b9e2cd3398cd0037ce2452ab9ac6da5e718509c2549cda5591eb9a31f6e93). The constructor checks that the feed reports 14 decimals |
| **Read** | [`8f3dbd97…f546`](https://stellar.expert/explorer/testnet/tx/8f3dbd9772cd239fe898933bad1eca6abbc46fe378d2d06085cb64bcb13cf546). Calls `get_rates()` with no authorization entries |
| Second read | [`abf51583…d574`](https://stellar.expert/explorer/testnet/tx/abf515835210c5646dfacbacfb342f88cad223587691584971984ad0d727d574). Same result, fee 4,932 stroops |
| Strata SEP-40 feed | [`CB6OWOMHLF34YP3KKJSDIEVSZNBERJXDHOSOBQPMVHR7PPCC7YUFOEEN`](https://stellar.expert/explorer/testnet/contract/CB6OWOMHLF34YP3KKJSDIEVSZNBERJXDHOSOBQPMVHR7PPCC7YUFOEEN) |
| Asset (Strata share token) | [`CB7SRV3MCRSENU6GKHXJD4OMJXL2ZQHQEEBFIGVBMXZ4SS5FBSWLMNJD`](https://stellar.expert/explorer/testnet/contract/CB7SRV3MCRSENU6GKHXJD4OMJXL2ZQHQEEBFIGVBMXZ4SS5FBSWLMNJD) |

`get_params()` returns the configured source. Its 3,600-second TTL matches the feed's own window.

```json
{"oracles":[{"decimals":14,"kind":{"Sep40":["CB6OWOMHLF34YP3KKJSDIEVSZNBERJXDHOSOBQPMVHR7PPCC7YUFOEEN","CB7SRV3MCRSENU6GKHXJD4OMJXL2ZQHQEEBFIGVBMXZ4SS5FBSWLMNJD"]},"ttl_seconds":3600}]}
```

## Reproduce the build

```sh
stellar contract build
shasum -a 256 target/wasm32v1-none/release/defindex_oracle_reader.wasm
```

This uses Rust 1.99.0 and `stellar` 26.1.0. `Cargo.lock` starts from PaltaLabs' own lockfile, so
shared dependencies match their build. A clean rebuild gives the same hash.

## Notes

- Strata's feed answers for one hour after each NAV report. Strata's harness posted this NAV at
  18:57:13 UTC
  ([`cc10d960…e488`](https://stellar.expert/explorer/testnet/tx/cc10d960d7e4e0f7bfd91cce632f8b96ff0195d6c0fed5a2bfb9e9ac8d7ce488)).
  The read ran at 19:01:48 UTC.
- Each getter refreshes the instance TTL to 30 days, as the strategy's getters do. The first read
  paid that rent. The second read shows the usual fee.
- This testnet feed belongs to the external Strata deployment that Roberson C. Dresch made on
  3 December 2026, not to the Strata team. A mainnet run reads the Strata team's own feed.
