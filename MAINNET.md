# Mainnet run

On 14 December 2026 this contract was deployed to Stellar mainnet with the SEP-40 feed of
[Strata](https://github.com/BootNodeDev/strata-vault-kit)'s reference vault. It read the vault's
share price (bvUSDC) the way PaltaLabs' DeFindex RWA strategy reads a tokenized treasury.

## Result

| Source | Value |
|---|---|
| Strata feed, `lastprice(bvUSDC)` | `105000000000000` at 14 decimals (1.05), timestamp `1797280706` |
| This contract, `get_rates()` | `["10500000000000000000"]`, which is 1.05 USDC per bvUSDC at 19 decimals |

PaltaLabs' `rate_from_price` multiplies a 14-decimal price by `10^5` for 7-decimal USDC, so the two
rows match.

## Identifiers

| What | Value |
|---|---|
| Contract | [`CBIQY2JZ336276M5UARLTWROC2UGIVAMCZW23KRLY2HMN7W2GDEUSTR2`](https://stellar.expert/explorer/public/contract/CBIQY2JZ336276M5UARLTWROC2UGIVAMCZW23KRLY2HMN7W2GDEUSTR2) |
| Deployer | [`GBCRK7EL6VNDNNHEM4DKSIPU2J7Z2TAYSN5Q3LLQNGBXO4HKYVIRFQDV`](https://stellar.expert/explorer/public/account/GBCRK7EL6VNDNNHEM4DKSIPU2J7Z2TAYSN5Q3LLQNGBXO4HKYVIRFQDV), owned by Roberson C. Dresch, outside the Strata team |
| Wasm SHA-256 | `3a54d446dca32d7c492fb9cfc63af1952e55ccea89177cc64cf1b1a41e11f36d` (7,380 bytes), the build in [TESTNET.md](./TESTNET.md) |
| Upload | [`e7337dec…7127`](https://stellar.expert/explorer/public/tx/e7337dec533e457bf3022bb5a1ba8ede9a639c17dac8f3d00a39447981597127), 9.1388 XLM |
| Deploy | [`30104589…ac03`](https://stellar.expert/explorer/public/tx/3010458911f82bddc285f385ebff8a856bb7cd21fff1f3fb258344cb206aac03), 0.0733 XLM. The constructor checks that the feed reports 14 decimals |
| **Read** | [`faefbf50…5a94`](https://stellar.expert/explorer/public/tx/faefbf50e341517af0a427448cebe291ffc79c3a1f576a13fdea29d69c9f5a94), 0.0005 XLM. Calls `get_rates()` with no authorization entries |
| Strata SEP-40 feed | [`CB7H6PPRFAAJHNNHBCITIB7ZOT7ODZVVKX25NJTRDLPF7SQMSF6O72JS`](https://stellar.expert/explorer/public/contract/CB7H6PPRFAAJHNNHBCITIB7ZOT7ODZVVKX25NJTRDLPF7SQMSF6O72JS) |
| Asset (Strata share token) | [`CADLAFSSH3HKO42WVAF24DV6D2WB5UUP6F2XRRCUO45BKWSYBT7NL6VV`](https://stellar.expert/explorer/public/contract/CADLAFSSH3HKO42WVAF24DV6D2WB5UUP6F2XRRCUO45BKWSYBT7NL6VV) |

`get_params()` returns the configured source. Its 3,600-second TTL matches the feed's own window.

```json
{"oracles":[{"decimals":14,"kind":{"Sep40":["CB7H6PPRFAAJHNNHBCITIB7ZOT7ODZVVKX25NJTRDLPF7SQMSF6O72JS","CADLAFSSH3HKO42WVAF24DV6D2WB5UUP6F2XRRCUO45BKWSYBT7NL6VV"]},"ttl_seconds":3600}]}
```

## Notes

- Strata's feed answers for one hour after each NAV report. The Strata team posted this NAV at
  20:38:26 UTC, and the read ran at 20:49:21 UTC.
- The run cost 9.21 XLM in fees, almost all of it for storing the Wasm.
