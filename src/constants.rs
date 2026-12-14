/// 1 with 12 decimal places. Scales `rate` and the `price_per_share` harvest metric.
pub const SCALAR_12: i128 = 1_000_000_000_000;

/// Upper bound on any oracle source's staleness window. 24 h: the RedStone
/// push feeds write on a 12 h heartbeat or a 0.1% deviation that a NAV asset (~0.01%/day)
/// rarely reaches, so every shipped preset sets the RedStone TTL to this constant, 2x the
/// heartbeat.
pub const MAX_TTL_SECONDS: u64 = 86_400;

/// Upper bound on any cached `decimals()` value (token or oracle). An oversized value would
/// make every later `pow10` exceed the CPU budget on a non-upgradable contract.
pub const MAX_DECIMALS: u32 = 18;

/// Upper bound on the oracle set size. Every source is one `try_` call on every pricing.
pub const MAX_ORACLES: u32 = 3;

/// The largest rate pricing accepts. An oracle whose normalized rate exceeds it is
/// "not live", exactly like a stale or panicking one. The ceiling keeps
/// `math::spread_bps` (`|a - b| * 10_000`), `math::apply_bps` (`x * (10_000 +/- s)`, with
/// `s <= MAX_SPREAD_BPS`), and the OTC band `rate * (1 ± otc_max_deviation_bps)` — the band capped
/// far below it — inside i128 for every rate pricing can see, so `price_rwa` cannot return
/// `ArithmeticError` for an external reason and `balance()` stays total.
pub const MAX_RATE: i128 = i128::MAX / 20_000;
