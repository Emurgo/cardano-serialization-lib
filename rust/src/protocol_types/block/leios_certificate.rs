use crate::*;

/// Leios certificate that a ranking block embeds to certify an endorser block.
/// Pairs a signer bitfield with the aggregate BLS signature of those signers.
///
/// See CIP-0164: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164
#[wasm_bindgen]
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct LeiosCertificate {
    #[serde(deserialize_with = "deserialize_signers")]
    pub(crate) signers: Vec<u8>,
    pub(crate) signature: LeiosSignature,
}

impl_to_from!(LeiosCertificate);

#[wasm_bindgen]
impl LeiosCertificate {
    /// Signer bitfield of at most 8192 bytes.
    pub fn signers(&self) -> Vec<u8> {
        self.signers.clone()
    }

    /// Aggregate BLS signature.
    pub fn signature(&self) -> LeiosSignature {
        self.signature.clone()
    }

    /// Fails when `signers` is longer than 8192 bytes.
    pub fn new(signers: Vec<u8>, signature: &LeiosSignature) -> Result<LeiosCertificate, JsError> {
        Self::check_signers_len(&signers).map_err(|e| e.annotate("LeiosCertificate.signers"))?;
        Ok(Self {
            signers,
            signature: signature.clone(),
        })
    }
}

impl LeiosCertificate {
    pub(crate) const MAX_SIGNERS_LEN: usize = 8192;

    pub(crate) fn check_signers_len(signers: &[u8]) -> Result<(), DeserializeError> {
        if signers.len() > Self::MAX_SIGNERS_LEN {
            return Err(DeserializeFailure::OutOfRange {
                min: 0,
                max: Self::MAX_SIGNERS_LEN,
                found: signers.len(),
            }
            .into());
        }
        Ok(())
    }
}

fn deserialize_signers<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<u8>, D::Error> {
    let signers = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
    LeiosCertificate::check_signers_len(&signers)
        .map_err(|e| serde::de::Error::custom(e.annotate("signers")))?;
    Ok(signers)
}
