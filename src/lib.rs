#![no_std]
//! The SEP-40 oracle path of PaltaLabs' DeFindex RWA strategy, as a standalone contract.
//! `PROVENANCE.md` lists which files are PaltaLabs' code.

use defindex_strategy_core::StrategyError;
use soroban_sdk::{Env, Vec, contract, contractimpl};

mod constants;
mod math;
mod oracles;
mod storage;

use storage::{Config, OracleSource, Params, extend_instance_ttl};

#[contract]
pub struct OracleReader;

#[contractimpl]
impl OracleReader {
    /// Runs the strategy constructor's checks on these two values, then stores them. Panics on
    /// bad input, so a failed deploy persists nothing.
    pub fn __constructor(e: Env, asset_decimals: u32, oracles: Vec<OracleSource>) {
        assert!(
            asset_decimals <= constants::MAX_DECIMALS,
            "asset decimals too large"
        );
        oracles::validate_oracles(&e, &oracles)
            .expect("oracles: count, ttl, decimals, reachability");
        storage::set_config(&e, &Config { asset_decimals });
        storage::set_params(&e, &Params { oracles });
    }

    /// The strategy's `read_rate` for each source, in configuration order. A rate has
    /// `asset_decimals + 12` decimals, and `None` marks a source that is not live.
    pub fn get_rates(e: Env) -> Result<Vec<Option<i128>>, StrategyError> {
        extend_instance_ttl(&e);
        let config = storage::get_config(&e)?;
        let params = storage::get_params(&e)?;
        let rates = params
            .oracles
            .iter()
            .map(|source| oracles::read_rate(&e, &config, &source));
        Ok(Vec::from_iter(&e, rates))
    }

    /// The oracle set, as the strategy keeps it.
    pub fn get_params(e: Env) -> Result<Params, StrategyError> {
        extend_instance_ttl(&e);
        storage::get_params(&e)
    }
}

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod test_constructor;
// PaltaLabs' `Config { asset_decimals: 0, ..f.config() }` keeps its update syntax with one field left.
#[cfg(test)]
#[allow(clippy::needless_update)]
mod test_oracles;
#[cfg(test)]
mod test_reader;
#[cfg(test)]
mod testutils;
