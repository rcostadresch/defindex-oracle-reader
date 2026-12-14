#![cfg(test)]
//! The cases of PaltaLabs' oracle-set constructor tests (`test_constructor.rs` at c1de134), one
//! per test, with their `try_construct` pattern.
extern crate std;

use soroban_sdk::{Address, Vec, testutils::Address as _, vec};

use crate::OracleReader;
use crate::fixture::{Fixture, USDC_DECIMALS, setup};
use crate::storage::{OracleKind, OracleSource};

/// Registers a reader. Returns `Err` when the constructor panics.
fn try_construct(
    fixture: &Fixture,
    asset_decimals: u32,
    oracles: Vec<OracleSource>,
) -> std::thread::Result<Address> {
    let e = fixture.env.clone();
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        e.register(OracleReader, (asset_decimals, oracles))
    }))
}

#[test]
fn stores_the_oracle_set() {
    let fixture = setup();

    let reader = fixture.register_reader();

    assert_eq!(reader.get_params().oracles, fixture.oracles);
}

#[test]
fn rejects_asset_decimals_above_the_cap() {
    let fixture = setup();
    assert!(try_construct(&fixture, 19, fixture.oracles.clone()).is_err());
}

#[test]
fn rejects_an_empty_oracle_set() {
    let fixture = setup();
    assert!(try_construct(&fixture, USDC_DECIMALS, vec![&fixture.env]).is_err());
}

#[test]
fn rejects_four_oracles() {
    let fixture = setup();
    let source = fixture.first_source();
    let four = vec![
        &fixture.env,
        source.clone(),
        source.clone(),
        source.clone(),
        source,
    ];
    assert!(try_construct(&fixture, USDC_DECIMALS, four).is_err());
}

#[test]
fn rejects_a_ttl_of_zero_or_over_a_day() {
    let fixture = setup();
    let mut source = fixture.first_source();
    source.ttl_seconds = 0;
    assert!(try_construct(&fixture, USDC_DECIMALS, vec![&fixture.env, source.clone()]).is_err());
    source.ttl_seconds = 86_401;
    assert!(try_construct(&fixture, USDC_DECIMALS, vec![&fixture.env, source]).is_err());
}

#[test]
fn rejects_declared_decimals_that_differ_from_the_feed() {
    let fixture = setup();
    let mut source = fixture.first_source();
    source.decimals = 7;
    assert!(try_construct(&fixture, USDC_DECIMALS, vec![&fixture.env, source]).is_err());
}

#[test]
fn rejects_an_unreachable_feed() {
    let fixture = setup();
    let source = OracleSource {
        kind: OracleKind::Sep40(
            Address::generate(&fixture.env),
            Address::generate(&fixture.env),
        ),
        ttl_seconds: 900,
        decimals: 14,
    };
    assert!(try_construct(&fixture, USDC_DECIMALS, vec![&fixture.env, source]).is_err());
}
