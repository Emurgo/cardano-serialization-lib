use crate::*;

/// Compressed BLS12-381 MinSig signature carried by a `LeiosCertificate`.
/// Always 48 bytes.
///
/// See CIP-0164: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164
#[wasm_bindgen]
#[derive(Debug, Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LeiosSignature(pub(crate) Vec<u8>);

#[wasm_bindgen]
impl LeiosSignature {
    /// Raw signature bytes, without CBOR encoding.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.0.clone()
    }
}

impl LeiosSignature {
    pub const BYTE_COUNT: usize = 48;
}

from_bytes!(LeiosSignature, bytes, {
    match bytes.len() {
        Self::BYTE_COUNT => Ok(LeiosSignature(bytes)),
        other_len => {
            let cbor_error = cbor_event::Error::WrongLen(
                Self::BYTE_COUNT as u64,
                cbor_event::Len::Len(other_len as u64),
                "leios signature length",
            );
            Err(DeserializeError::new(
                "LeiosSignature",
                DeserializeFailure::CBOR(cbor_error),
            ))
        }
    }
});

// A derived serde impl would JSON-encode this newtype as an array of byte values.
// These hand-written impls use a hex string and check the 48-byte length,
// matching the library's hashes and signatures.
impl serde::Serialize for LeiosSignature {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&hex::encode(self.to_bytes()))
    }
}

impl<'de> serde::de::Deserialize<'de> for LeiosSignature {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let s = <String as serde::de::Deserialize>::deserialize(deserializer)?;
        if let Ok(hex_bytes) = hex::decode(s.clone()) {
            if let Ok(sig) = LeiosSignature::from_bytes(hex_bytes) {
                return Ok(sig);
            }
        }
        Err(serde::de::Error::invalid_value(
            serde::de::Unexpected::Str(&s),
            &"hex bytes for LeiosSignature",
        ))
    }
}

impl JsonSchema for LeiosSignature {
    fn schema_name() -> String {
        String::from("LeiosSignature")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        String::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        String::is_referenceable()
    }
}
