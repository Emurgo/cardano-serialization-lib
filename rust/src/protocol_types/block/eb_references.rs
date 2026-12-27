use crate::*;
use hashlink::LinkedHashMap;

/// Ordered map of an endorser block, from transaction hash to the byte size
/// of that transaction as encoded in a block body. Holds 1 to 65535 entries.
/// Entry order is significant.
///
/// Serialization always writes canonical CBOR. To check `eb_hash`, hash the
/// received bytes, since non-canonical input re-encodes to different bytes.
///
/// See CIP-0164: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164
#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EbReferences(pub(crate) LinkedHashMap<TransactionHash, u32>);

impl_to_from!(EbReferences);

#[wasm_bindgen]
impl EbReferences {
    /// Returns an empty map. Add at least one entry before serializing it,
    /// because the decoders reject an empty map.
    pub fn new() -> Self {
        Self(LinkedHashMap::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Adds or replaces an entry at the end of the map.
    /// Fails when a new key would take the map past 65535 entries.
    pub fn insert(&mut self, key: &TransactionHash, value: u32) -> Result<Option<u32>, JsError> {
        if !self.0.contains_key(key) {
            Self::check_references_len(self.0.len() + 1).map_err(|e| e.annotate("EbReferences"))?;
        }
        Ok(self.0.insert(key.clone(), value))
    }

    pub fn get(&self, key: &TransactionHash) -> Option<u32> {
        self.0.get(key).copied()
    }

    /// Transaction hashes in map order.
    pub fn keys(&self) -> TransactionHashes {
        self.0.keys().cloned().collect()
    }
}

impl EbReferences {
    const MIN_LEN: usize = 1;
    const MAX_LEN: usize = 65535;

    pub(crate) fn check_references_len(len: usize) -> Result<(), DeserializeError> {
        if len < Self::MIN_LEN || len > Self::MAX_LEN {
            return Err(DeserializeFailure::OutOfRange {
                min: Self::MIN_LEN,
                max: Self::MAX_LEN,
                found: len,
            }
            .into());
        }
        Ok(())
    }
}

impl serde::Serialize for EbReferences {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let entries: Vec<_> = self.0.iter().collect();
        entries.serialize(serializer)
    }
}

impl<'de> serde::de::Deserialize<'de> for EbReferences {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let entries =
            <Vec<(TransactionHash, u32)> as serde::de::Deserialize>::deserialize(deserializer)?;
        Self::check_references_len(entries.len())
            .map_err(|e| serde::de::Error::custom(e.annotate("EbReferences")))?;
        let mut map = LinkedHashMap::new();
        for (k, v) in entries {
            if map.contains_key(&k) {
                return Err(serde::de::Error::custom(format!(
                    "duplicate eb_references key {}",
                    k.to_hex()
                )));
            }
            map.insert(k, v);
        }
        Ok(Self(map))
    }
}

impl JsonSchema for EbReferences {
    fn schema_name() -> String {
        String::from("EbReferences")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        Vec::<(TransactionHash, u32)>::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        Vec::<(TransactionHash, u32)>::is_referenceable()
    }
}
