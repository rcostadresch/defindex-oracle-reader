//! Strategy state: an immutable `Config` (tokens, cached decimals, the venue) and a mutable
//! `Params` blob (roles, oracle set, knobs) written wholesale by the admin/keeper setters so
//! every change is one atomic instance write. Per-vault shares, the allowlists and the
//! pending counterparty proposals live in persistent storage; everything else is instance
//! storage. The venue has no setter by design.

use defindex_strategy_core::StrategyError;
use soroban_sdk::{contracttype, Address, Env, Vec};

/// One price source. Tuple variants because `#[contracttype]` enums cannot carry named
/// fields (soroban-sdk-macros `derive_enum.rs`).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OracleKind {
    /// SEP-40 feed (Reflector-shaped): `lastprice(Asset::Stellar(asset))`, timestamps in
    /// seconds. Fields: `(feed, asset)`.
    Sep40(Address, Address),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OracleSource {
    pub kind: OracleKind,
    /// Reject a price older than this many seconds. `(0, MAX_TTL_SECONDS]`.
    pub ttl_seconds: u64,
    /// Decimals the source reports prices in; must equal its live `decimals()`.
    pub decimals: u32,
}

/// Immutable configuration, set once at construction.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    /// Decimals of `asset`, cached, <= MAX_DECIMALS.
    pub asset_decimals: u32,
}

/// Mutable parameters. Written wholesale by the setters.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Params {
    /// 1..=MAX_ORACLES price sources. Changed only through `PendingOracles`.
    pub oracles: Vec<OracleSource>,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Config,
    Params,
}

pub const ONE_DAY_LEDGERS: u32 = 17_280;
pub const INSTANCE_BUMP_AMOUNT: u32 = 30 * ONE_DAY_LEDGERS;
pub const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - ONE_DAY_LEDGERS;

/// Bumps the instance storage TTL (`Config`, `Params` and every other instance-tier key
/// live under one lifetime). Call on every entry point that touches storage.
pub fn extend_instance_ttl(e: &Env) {
    e.storage()
        .instance()
        .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
}

// --- Config / Params -------------------------------------------------------

/// Instance storage. Writes `Config` wholesale; set once at construction.
pub fn set_config(e: &Env, config: &Config) {
    e.storage().instance().set(&DataKey::Config, config);
}

/// Instance storage. Reads `Config`, or `NotInitialized` before construction.
pub fn get_config(e: &Env) -> Result<Config, StrategyError> {
    e.storage().instance().get(&DataKey::Config).ok_or(StrategyError::NotInitialized)
}

/// Instance storage. Writes `Params` wholesale; every setter reads-modifies-writes the
/// whole blob so a change is one atomic instance write.
pub fn set_params(e: &Env, params: &Params) {
    e.storage().instance().set(&DataKey::Params, params);
}

/// Instance storage. Reads `Params`, or `NotInitialized` before construction.
pub fn get_params(e: &Env) -> Result<Params, StrategyError> {
    e.storage().instance().get(&DataKey::Params).ok_or(StrategyError::NotInitialized)
}
