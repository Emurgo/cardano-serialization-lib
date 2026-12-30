use crate::*;

/// Ordered transactions of a Dijkstra block body, at most 65535.
/// CBOR uses the in-block transaction encoding, with `is_valid` last.
///
/// See CIP-0176: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176
#[wasm_bindgen]
#[derive(
    Clone, Eq, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema,
)]
pub struct BlockTransactions(
    #[serde(deserialize_with = "deserialize_transactions")] pub(crate) Vec<Transaction>,
);

impl_to_from!(BlockTransactions);

#[wasm_bindgen]
impl BlockTransactions {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn get(&self, index: usize) -> Transaction {
        self.0[index].clone()
    }

    /// Fails when the list already holds 65535 transactions.
    pub fn add(&mut self, elem: &Transaction) -> Result<(), JsError> {
        Self::check_transactions_len(self.0.len() + 1)
            .map_err(|e| e.annotate("BlockTransactions"))?;
        self.0.push(elem.clone());
        Ok(())
    }
}

impl std::convert::TryFrom<Vec<Transaction>> for BlockTransactions {
    type Error = JsError;

    fn try_from(transactions: Vec<Transaction>) -> Result<Self, Self::Error> {
        Self::check_transactions_len(transactions.len())
            .map_err(|e| e.annotate("BlockTransactions"))?;
        Ok(Self(transactions))
    }
}

impl BlockTransactions {
    pub(crate) const MAX_LEN: usize = 65535;

    pub(crate) fn check_transactions_len(len: usize) -> Result<(), DeserializeError> {
        if len > Self::MAX_LEN {
            return Err(DeserializeFailure::OutOfRange {
                min: 0,
                max: Self::MAX_LEN,
                found: len,
            }
            .into());
        }
        Ok(())
    }
}

fn deserialize_transactions<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<Transaction>, D::Error> {
    let transactions = <Vec<Transaction> as serde::Deserialize>::deserialize(deserializer)?;
    BlockTransactions::check_transactions_len(transactions.len())
        .map_err(|e| serde::de::Error::custom(e.annotate("BlockTransactions")))?;
    Ok(transactions)
}
