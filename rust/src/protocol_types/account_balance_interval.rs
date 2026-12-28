use crate::*;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub(crate) enum AccountBalanceIntervalEnum {
    Exact(Coin),
    Range {
        inclusive_lower_bound: Option<Coin>,
        exclusive_upper_bound: Option<Coin>,
    },
}

/// An assertion about the ADA balance of a reward account.
/// It is either an exact `Coin` or a half-open range `[inclusive_lower_bound, exclusive_upper_bound)`.
/// An exact value `n` stays distinct from the range `[n, n + 1)`, so a Plutus script
/// can tell an exact assertion from a range.
///
/// See CIP-0159: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159
#[wasm_bindgen]
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct AccountBalanceInterval(
    #[serde(deserialize_with = "deserialize_interval")] pub(crate) AccountBalanceIntervalEnum,
);

impl_to_from!(AccountBalanceInterval);

#[wasm_bindgen]
impl AccountBalanceInterval {
    /// Requires the balance to equal `coin`.
    pub fn new_exact(coin: &Coin) -> Self {
        Self(AccountBalanceIntervalEnum::Exact(coin.clone()))
    }

    /// Requires the balance to fall in `[inclusive_lower_bound, exclusive_upper_bound)`.
    /// At least one bound must be present. An absent bound leaves that side open.
    pub fn new_range(
        inclusive_lower_bound: Option<Coin>,
        exclusive_upper_bound: Option<Coin>,
    ) -> Result<AccountBalanceInterval, JsError> {
        Self::check_range_bounds(&inclusive_lower_bound, &exclusive_upper_bound)
            .map_err(|e| e.annotate("AccountBalanceInterval"))?;
        Ok(Self(AccountBalanceIntervalEnum::Range {
            inclusive_lower_bound,
            exclusive_upper_bound,
        }))
    }

    pub fn is_exact(&self) -> bool {
        match &self.0 {
            AccountBalanceIntervalEnum::Exact(_) => true,
            AccountBalanceIntervalEnum::Range { .. } => false,
        }
    }

    pub fn is_range(&self) -> bool {
        match &self.0 {
            AccountBalanceIntervalEnum::Range { .. } => true,
            AccountBalanceIntervalEnum::Exact(_) => false,
        }
    }

    /// Returns the exact `Coin`, or `None` for a range.
    pub fn get_exact(&self) -> Option<Coin> {
        match &self.0 {
            AccountBalanceIntervalEnum::Exact(c) => Some(c.clone()),
            _ => None,
        }
    }

    /// Returns the inclusive lower bound of a range.
    /// Returns `None` when the bound is absent or the interval is exact.
    pub fn get_inclusive_lower_bound(&self) -> Option<Coin> {
        match &self.0 {
            AccountBalanceIntervalEnum::Range {
                inclusive_lower_bound,
                ..
            } => inclusive_lower_bound.clone(),
            AccountBalanceIntervalEnum::Exact(_) => None,
        }
    }

    /// Returns the exclusive upper bound of a range.
    /// Returns `None` when the bound is absent or the interval is exact.
    pub fn get_exclusive_upper_bound(&self) -> Option<Coin> {
        match &self.0 {
            AccountBalanceIntervalEnum::Range {
                exclusive_upper_bound,
                ..
            } => exclusive_upper_bound.clone(),
            AccountBalanceIntervalEnum::Exact(_) => None,
        }
    }
}

impl AccountBalanceInterval {
    const MIN_BOUNDS: usize = 1;
    const MAX_BOUNDS: usize = 2;

    pub(crate) fn check_range_bounds(
        inclusive_lower_bound: &Option<Coin>,
        exclusive_upper_bound: &Option<Coin>,
    ) -> Result<(), DeserializeError> {
        let bounds =
            inclusive_lower_bound.is_some() as usize + exclusive_upper_bound.is_some() as usize;
        if bounds < Self::MIN_BOUNDS {
            return Err(DeserializeFailure::OutOfRange {
                min: Self::MIN_BOUNDS,
                max: Self::MAX_BOUNDS,
                found: bounds,
            }
            .into());
        }
        Ok(())
    }
}

fn deserialize_interval<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<AccountBalanceIntervalEnum, D::Error> {
    let interval = <AccountBalanceIntervalEnum as serde::Deserialize>::deserialize(deserializer)?;
    if let AccountBalanceIntervalEnum::Range {
        inclusive_lower_bound,
        exclusive_upper_bound,
    } = &interval
    {
        AccountBalanceInterval::check_range_bounds(inclusive_lower_bound, exclusive_upper_bound)
            .map_err(|e| serde::de::Error::custom(e.annotate("AccountBalanceInterval")))?;
    }
    Ok(interval)
}
