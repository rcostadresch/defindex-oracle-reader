#![cfg(test)]
//! Runs PaltaLabs' oracle tests and the reader's tests without the strategy. One `MockSep40` at
//! 14 decimals prices one RWA against 7-decimal USDC.

use soroban_sdk::{
    Address, Env, Vec,
    testutils::{Address as _, Ledger as _},
};

use crate::storage::{Config, OracleKind, OracleSource};
use crate::testutils::{MockSep40, MockSep40Client, PRICE_ONE, SEP40_DECIMALS, START_TS};
use crate::{OracleReader, OracleReaderClient};

pub const USDC_DECIMALS: u32 = 7;
/// The SEP-40 TTL of PaltaLabs' `cfg_aqua7` preset.
pub const SEP40_TTL: u64 = 900;

pub struct Fixture {
    /// Named `env` because PaltaLabs' tests read `f.env`.
    pub env: Env,
    pub sep40: Address,
    pub oracles: Vec<OracleSource>,
}

impl Fixture {
    pub fn sep40(&self) -> MockSep40Client<'_> {
        MockSep40Client::new(&self.env, &self.sep40)
    }

    pub fn config(&self) -> Config {
        Config {
            asset_decimals: USDC_DECIMALS,
        }
    }

    pub fn register_reader(&self) -> OracleReaderClient<'_> {
        let reader = self
            .env
            .register(OracleReader, (USDC_DECIMALS, self.oracles.clone()));
        OracleReaderClient::new(&self.env, &reader)
    }

    pub fn first_source(&self) -> OracleSource {
        self.oracles.get(0).expect("the fixture has one source")
    }
}

pub fn now(fixture: &Fixture) -> u64 {
    fixture.env.ledger().timestamp()
}

pub fn setup() -> Fixture {
    let e = Env::default();
    e.ledger().set_timestamp(START_TS);
    let rwa = Address::generate(&e);
    let sep40 = e.register(
        MockSep40,
        (SEP40_DECIMALS, PRICE_ONE * 10_000_000, START_TS),
    );
    let source = OracleSource {
        kind: OracleKind::Sep40(sep40.clone(), rwa),
        ttl_seconds: SEP40_TTL,
        decimals: SEP40_DECIMALS,
    };
    let oracles = soroban_sdk::vec![&e, source];
    Fixture {
        env: e,
        sep40,
        oracles,
    }
}

/// PaltaLabs' `set_all_prices` for the one source. `price` is USDC stroops per whole RWA,
/// stamped now.
pub fn set_all_prices(fixture: &Fixture, price: i128) {
    let timestamp = now(fixture);
    fixture.sep40().set_price(&(price * 10_000_000), &timestamp);
}
