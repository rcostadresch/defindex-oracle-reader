//! The price scale and the small bps helpers. Every function is pure; every
//! intermediate that can exceed i128 (18-decimal RWAs at 8M positions) goes through I256.

use crate::constants::{MAX_DECIMALS, SCALAR_12};
use defindex_strategy_core::StrategyError;
use soroban_sdk::{Env, I256};

/// `10^n` as an `I256`. `n` is a cached decimals value bounded at construction; the guard is
/// defense-in-depth so no caller can reintroduce an unbounded loop.
pub fn pow10(e: &Env, n: u32) -> Result<I256, StrategyError> {
    if n > 2 * MAX_DECIMALS {
        return Err(StrategyError::ArithmeticError);
    }
    let mut acc = I256::from_i128(e, 1);
    let ten = I256::from_i128(e, 10);
    let mut i = 0;
    while i < n {
        acc = acc.mul(&ten);
        i += 1;
    }
    Ok(acc)
}

/// `10^decimals * SCALAR_12`: the denominator of the rate scale for a token.
fn scale(e: &Env, decimals: u32) -> Result<I256, StrategyError> {
    Ok(pow10(e, decimals)?.mul(&I256::from_i128(e, SCALAR_12)))
}

fn to_i128(v: I256) -> Result<i128, StrategyError> {
    v.to_i128().ok_or(StrategyError::ArithmeticError)
}

/// `rate` from an oracle price quoted in USD per whole RWA with `price_decimals`:
/// `price * 10^asset_decimals * SCALAR_12 / 10^price_decimals`.
pub fn rate_from_price(
    e: &Env,
    price: i128,
    price_decimals: u32,
    asset_decimals: u32,
) -> Result<i128, StrategyError> {
    if price <= 0 {
        return Err(StrategyError::InvalidArgument);
    }
    let num = I256::from_i128(e, price).mul(&scale(e, asset_decimals)?);
    to_i128(num.div(&pow10(e, price_decimals)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::Env;


    #[test]
    fn rate_from_price_reflector_14dp() {
        // 1.0745 USD per RWA at 14 dp, USDC 7 dp -> 1.0745e7 * 1e12
        let e = Env::default();
        let r = rate_from_price(&e, 107_450_000_000_000, 14, 7).unwrap();
        assert_eq!(r, 10_745_000 * SCALAR_12);
    }

    #[test]
    fn rate_from_price_redstone_8dp() {
        let e = Env::default();
        let r = rate_from_price(&e, 107_450_000, 8, 7).unwrap();
        assert_eq!(r, 10_745_000 * SCALAR_12);
    }

    #[test]
    fn rate_from_price_rejects_non_positive() {
        let e = Env::default();
        assert_eq!(rate_from_price(&e, 0, 8, 7), Err(StrategyError::InvalidArgument));
        assert_eq!(rate_from_price(&e, -1, 8, 7), Err(StrategyError::InvalidArgument));
    }

    #[test]
    fn pow10_guards_the_exponent() {
        let e = Env::default();
        assert_eq!(pow10(&e, 36).unwrap().to_i128(), Some(10i128.pow(36)));
        assert_eq!(pow10(&e, 37), Err(StrategyError::ArithmeticError));
    }
}
