use crate::*;
use hashlink::LinkedHashMap;

/// Non-empty map of guards that must run at the top level of a transaction batch.
/// Each credential maps to an optional `PlutusData` datum that the guard can read.
/// The datum is separate from the guarding redeemer, which the top-level
/// transaction supplies.
///
/// See CIP-0118: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118
/// and CIP-0112: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112
#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RequiredTopLevelGuards(pub(crate) LinkedHashMap<Credential, Option<PlutusData>>);

impl_to_from!(RequiredTopLevelGuards);

impl NoneOrEmpty for RequiredTopLevelGuards {
    fn is_none_or_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[wasm_bindgen]
impl RequiredTopLevelGuards {
    /// Returns an empty map. Add at least one entry before serializing it,
    /// because the decoders reject an empty map.
    pub fn new() -> Self {
        Self(LinkedHashMap::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Adds or replaces an entry at the end of the map.
    /// Inserting an existing key moves that entry to the end, which can change
    /// the CBOR bytes and equality of the map.
    /// Returns true if the key was already present.
    /// WASM cannot export `Option<Option<PlutusData>>`.
    pub fn insert(&mut self, key: &Credential, value: Option<PlutusData>) -> bool {
        self.0.insert(key.clone(), value).is_some()
    }

    pub fn contains(&self, key: &Credential) -> bool {
        self.0.contains_key(key)
    }

    /// Returns the stored `PlutusData` when the key is present and the value is not `nil`.
    /// A missing key and a `nil` value both yield `None`. Use `contains` to tell those cases apart.
    pub fn get(&self, key: &Credential) -> Option<PlutusData> {
        self.0.get(key).cloned().flatten()
    }

    /// Credentials in map order.
    pub fn keys(&self) -> Credentials {
        let mut creds = Credentials::new();
        for key in self.0.keys() {
            creds.add(key);
        }
        creds
    }
}

impl RequiredTopLevelGuards {
    const MIN_LEN: usize = 1;

    pub(crate) fn check_guards_len(len: usize) -> Result<(), DeserializeError> {
        if len < Self::MIN_LEN {
            return Err(DeserializeFailure::OutOfRange {
                min: Self::MIN_LEN,
                max: usize::MAX,
                found: len,
            }
            .into());
        }
        Ok(())
    }
}

// Exists only for JSON serde and the schema. DIJK-0018 encodes the map as a list
// of {credential, plutus_data} objects. The CBOR codec and WASM do not use this struct.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
struct RequiredTopLevelGuard {
    credential: Credential,
    plutus_data: Option<PlutusData>,
}

impl serde::Serialize for RequiredTopLevelGuards {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let vec = self
            .0
            .iter()
            .map(|(k, v)| RequiredTopLevelGuard {
                credential: k.clone(),
                plutus_data: v.clone(),
            })
            .collect::<Vec<RequiredTopLevelGuard>>();
        vec.serialize(serializer)
    }
}

impl<'de> serde::de::Deserialize<'de> for RequiredTopLevelGuards {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let entries =
            <Vec<RequiredTopLevelGuard> as serde::de::Deserialize>::deserialize(deserializer)?;
        Self::check_guards_len(entries.len())
            .map_err(|e| serde::de::Error::custom(e.annotate("RequiredTopLevelGuards")))?;
        let mut map = LinkedHashMap::new();
        for entry in entries {
            if map.contains_key(&entry.credential) {
                return Err(serde::de::Error::custom(format!(
                    "duplicate required_top_level_guards key {}",
                    entry.credential.to_hex()
                )));
            }
            map.insert(entry.credential, entry.plutus_data);
        }
        Ok(Self(map))
    }
}

impl JsonSchema for RequiredTopLevelGuards {
    fn schema_name() -> String {
        String::from("RequiredTopLevelGuards")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        Vec::<RequiredTopLevelGuard>::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        Vec::<RequiredTopLevelGuard>::is_referenceable()
    }
}
