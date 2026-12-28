use crate::*;

/// Maximum pledge leverage of a stake pool: a rational cap, or no cap.
/// `nil` on the wire means uncapped. An omitted `ProtocolParamUpdate` key
/// is distinct from a key set to `nil`, and WASM cannot export
/// `Option<Option<T>>`, so this wrapper stores the inner `Option`.
/// JSON encode writes `{ "value": interval }` or `{ "value": null }`.
/// JSON decode treats a missing `value` as uncapped, matching `Nonce` and
/// `NoConfidenceAction`.
///
/// See CIP-0050: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0050
#[wasm_bindgen]
#[derive(
    Clone,
    Debug,
    Hash,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    serde::Serialize,
    serde::Deserialize,
    JsonSchema,
)]
pub struct MaxPledgeLeverage {
    pub(crate) value: Option<UnitInterval>,
}

impl_to_from!(MaxPledgeLeverage);

#[wasm_bindgen]
impl MaxPledgeLeverage {
    /// Caps pledge leverage at `value`.
    pub fn new_capped(value: &UnitInterval) -> Self {
        Self {
            value: Some(value.clone()),
        }
    }

    /// Leaves pledge leverage uncapped (`nil` on the wire).
    pub fn new_uncapped() -> Self {
        Self { value: None }
    }

    /// The cap, or `None` when uncapped.
    pub fn value(&self) -> Option<UnitInterval> {
        self.value.clone()
    }
}
