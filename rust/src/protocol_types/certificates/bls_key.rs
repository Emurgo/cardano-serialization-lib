use crate::*;

/// BLS voting key of a stake pool, paired with its proof of possession.
/// The proof guards BLS aggregate signatures against rogue-key attacks.
/// Both fields are uncompressed BLS12-381 points, as the ledger CDDL encodes them.
/// CIP-0164 describes the same key in compressed form, with 96 and 48 bytes.
///
/// See CIP-0164: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164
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
pub struct BlsKey {
    #[serde(deserialize_with = "deserialize_bls_pubkey")]
    pub(crate) bls_pubkey: Vec<u8>,
    #[serde(deserialize_with = "deserialize_bls_possession_proof")]
    pub(crate) bls_possession_proof: Vec<u8>,
}

impl_to_from!(BlsKey);

impl BlsKey {
    pub const PUBKEY_LEN: usize = 192;
    pub const PROOF_LEN: usize = 96;

    pub(crate) fn check_pubkey_len(bls_pubkey: &[u8]) -> Result<(), DeserializeError> {
        check_fixed_len(bls_pubkey, Self::PUBKEY_LEN)
    }

    pub(crate) fn check_proof_len(bls_possession_proof: &[u8]) -> Result<(), DeserializeError> {
        check_fixed_len(bls_possession_proof, Self::PROOF_LEN)
    }
}

#[wasm_bindgen]
impl BlsKey {
    /// BLS public key: an uncompressed BLS12-381 G2 point of 192 bytes.
    pub fn bls_pubkey(&self) -> Vec<u8> {
        self.bls_pubkey.clone()
    }

    /// Proof of possession: an uncompressed BLS12-381 G1 point of 96 bytes.
    pub fn bls_possession_proof(&self) -> Vec<u8> {
        self.bls_possession_proof.clone()
    }

    /// Fails unless `bls_pubkey` is 192 bytes and `bls_possession_proof` is 96 bytes.
    pub fn new(bls_pubkey: Vec<u8>, bls_possession_proof: Vec<u8>) -> Result<BlsKey, JsError> {
        Self::check_pubkey_len(&bls_pubkey).map_err(|e| e.annotate("BlsKey.bls_pubkey"))?;
        Self::check_proof_len(&bls_possession_proof)
            .map_err(|e| e.annotate("BlsKey.bls_possession_proof"))?;
        Ok(Self {
            bls_pubkey,
            bls_possession_proof,
        })
    }
}

fn check_fixed_len(bytes: &[u8], expected: usize) -> Result<(), DeserializeError> {
    if bytes.len() != expected {
        return Err(DeserializeFailure::OutOfRange {
            min: expected,
            max: expected,
            found: bytes.len(),
        }
        .into());
    }
    Ok(())
}

fn deserialize_bls_pubkey<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<u8>, D::Error> {
    let bls_pubkey = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
    BlsKey::check_pubkey_len(&bls_pubkey)
        .map_err(|e| serde::de::Error::custom(e.annotate("bls_pubkey")))?;
    Ok(bls_pubkey)
}

fn deserialize_bls_possession_proof<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<u8>, D::Error> {
    let bls_possession_proof = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
    BlsKey::check_proof_len(&bls_possession_proof)
        .map_err(|e| serde::de::Error::custom(e.annotate("bls_possession_proof")))?;
    Ok(bls_possession_proof)
}
