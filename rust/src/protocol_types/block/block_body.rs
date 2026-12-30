use crate::*;

/// Dijkstra block body.
/// Holds whole transactions in order, followed by an optional Leios certificate
/// and an optional Peras certificate.
///
/// See:
/// * CIP-0176: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176
/// * CIP-0164: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164
/// * CIP-0140: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140
#[wasm_bindgen]
#[derive(Clone, Eq, Debug, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct BlockBody {
    pub(crate) transactions: BlockTransactions,
    pub(crate) leios_certificate: Option<LeiosCertificate>,
    pub(crate) peras_certificate: Option<PerasCertificate>,
}

impl_to_from!(BlockBody);

#[wasm_bindgen]
impl BlockBody {
    /// Transactions in block order.
    pub fn transactions(&self) -> BlockTransactions {
        self.transactions.clone()
    }

    /// Leios certificate, if the block carries one.
    pub fn leios_certificate(&self) -> Option<LeiosCertificate> {
        self.leios_certificate.clone()
    }

    /// Peras certificate, if the block carries one.
    pub fn peras_certificate(&self) -> Option<PerasCertificate> {
        self.peras_certificate.clone()
    }

    /// Fails when `transactions` holds more than 65535 entries.
    pub fn new(
        transactions: &BlockTransactions,
        leios_certificate: Option<LeiosCertificate>,
        peras_certificate: Option<PerasCertificate>,
    ) -> Result<BlockBody, JsError> {
        BlockTransactions::check_transactions_len(transactions.len())
            .map_err(|e| e.annotate("BlockBody.transactions"))?;
        Ok(Self {
            transactions: transactions.clone(),
            leios_certificate,
            peras_certificate,
        })
    }
}
