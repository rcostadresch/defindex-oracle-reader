#![cfg(test)]

use defindex_strategy_core::StrategyError;
use soroban_sdk::{testutils::Ledger as _, vec};

use crate::constants::SCALAR_12;
use crate::fixture::{SEP40_TTL, set_all_prices, setup};
use crate::oracles::read_rate;
use crate::storage;
use crate::testutils::{PRICE_ONE, START_TS};

#[test]
fn get_rates_returns_read_rate_for_each_source() {
    let fixture = setup();
    let reader = fixture.register_reader();
    set_all_prices(&fixture, 10_745_000); // 1.0745

    let rates = reader.get_rates();

    let expected = read_rate(&fixture.env, &fixture.config(), &fixture.first_source());
    assert_eq!(rates, vec![&fixture.env, expected]);
    assert_eq!(
        rates.get(0).expect("one rate per source"),
        Some(10_745_000 * SCALAR_12)
    );
}

#[test]
fn get_rates_needs_no_authorization() {
    let fixture = setup();
    let reader = fixture.register_reader();

    reader.get_rates();

    assert!(fixture.env.auths().is_empty());
}

#[test]
fn get_rates_has_no_rate_for_a_stale_source() {
    let fixture = setup();
    let reader = fixture.register_reader();
    set_all_prices(&fixture, PRICE_ONE);
    fixture
        .env
        .ledger()
        .with_mut(|ledger| ledger.timestamp = START_TS + SEP40_TTL + 1);

    assert_eq!(reader.get_rates(), vec![&fixture.env, None]);
}

#[test]
fn get_rates_has_no_rate_when_the_feed_has_no_price() {
    let fixture = setup();
    let reader = fixture.register_reader();
    fixture.sep40().set_missing(&true);

    assert_eq!(reader.get_rates(), vec![&fixture.env, None]);
}

#[test]
fn reads_before_construction_are_not_initialized() {
    let fixture = setup();
    // The mock feed's context holds no reader state.
    fixture.env.as_contract(&fixture.sep40, || {
        assert_eq!(
            storage::get_config(&fixture.env),
            Err(StrategyError::NotInitialized)
        );
        assert_eq!(
            storage::get_params(&fixture.env),
            Err(StrategyError::NotInitialized)
        );
    });
}
