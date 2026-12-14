#![cfg(test)]
//! Test doubles for the contract surface and the shared fixture. Every mock has `set_panic(true)`
//! so each `try_` path in the strategy is exercised; the "absent contract" case is proven
//! once in `test_totality.rs`. Prices are USDC stroops per whole RWA (7 dp): `PRICE_ONE`
//! is 1.00. The Aqua and Sushi mocks fill at that price with an optional short-fill.

extern crate std;

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Env,
};


pub const ONE: i128 = 10_000_000; // 7 dp
pub const PRICE_ONE: i128 = ONE; // 1.00 USDC per whole RWA
pub const SEP40_DECIMALS: u32 = 14;
pub const START_TS: u64 = 1_000_000;

// ===========================================================================
// MockSep40: Reflector-shaped feed. `set_missing` makes lastprice return None.
// ===========================================================================

#[contracttype]
enum OKey {
    Dec,
    Price,
    Ts,
    Missing,
    Panic,
}

fn panicking(e: &Env, key: &OKey) {
    if e.storage().instance().get::<OKey, bool>(key).unwrap_or(false) {
        panic!("mock configured to panic");
    }
}

#[contract]
pub struct MockSep40;

#[contractimpl]
impl MockSep40 {
    pub fn __constructor(e: Env, decimals: u32, price: i128, timestamp: u64) {
        e.storage().instance().set(&OKey::Dec, &decimals);
        e.storage().instance().set(&OKey::Price, &price);
        e.storage().instance().set(&OKey::Ts, &timestamp);
    }
    pub fn set_price(e: Env, price: i128, timestamp: u64) {
        e.storage().instance().set(&OKey::Price, &price);
        e.storage().instance().set(&OKey::Ts, &timestamp);
    }
    pub fn set_missing(e: Env, missing: bool) {
        e.storage().instance().set(&OKey::Missing, &missing);
    }
    pub fn set_panic(e: Env, on: bool) {
        e.storage().instance().set(&OKey::Panic, &on);
    }
    pub fn decimals(e: Env) -> u32 {
        panicking(&e, &OKey::Panic);
        e.storage().instance().get(&OKey::Dec).unwrap()
    }
    pub fn lastprice(e: Env, _asset: sep_40_oracle::Asset) -> Option<sep_40_oracle::PriceData> {
        panicking(&e, &OKey::Panic);
        if e.storage().instance().get::<OKey, bool>(&OKey::Missing).unwrap_or(false) {
            return None;
        }
        Some(sep_40_oracle::PriceData {
            price: e.storage().instance().get(&OKey::Price).unwrap(),
            timestamp: e.storage().instance().get(&OKey::Ts).unwrap(),
        })
    }
}
