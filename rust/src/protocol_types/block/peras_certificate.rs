use crate::*;

/// Opaque Peras certificate that boosts a block's chain weight.
/// The library passes the bytes through without inspecting them.
///
/// See CIP-0140: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140
#[wasm_bindgen]
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PerasCertificate(pub(crate) Vec<u8>);

impl_to_from!(PerasCertificate);

#[wasm_bindgen]
impl PerasCertificate {
    /// Creates a certificate from raw bytes, without CBOR encoding.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// Raw certificate bytes, without CBOR encoding.
    pub fn bytes(&self) -> Vec<u8> {
        self.0.clone()
    }
}

// A derived serde impl would JSON-encode this newtype as an array of byte values.
// These hand-written impls use a hex string, matching the library's other byte wrappers.
impl serde::Serialize for PerasCertificate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&hex::encode(&self.0))
    }
}

impl<'de> serde::de::Deserialize<'de> for PerasCertificate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let s = <String as serde::de::Deserialize>::deserialize(deserializer)?;
        hex::decode(&s).map(PerasCertificate).map_err(|_| {
            serde::de::Error::invalid_value(
                serde::de::Unexpected::Str(&s),
                &"hex bytes for PerasCertificate",
            )
        })
    }
}

impl JsonSchema for PerasCertificate {
    fn schema_name() -> String {
        String::from("PerasCertificate")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        String::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        String::is_referenceable()
    }
}
