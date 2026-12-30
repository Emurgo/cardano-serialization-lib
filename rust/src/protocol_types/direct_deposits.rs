use crate::*;
use hashlink::LinkedHashMap;

/// Map of direct deposits from a reward account to the `Coin` credited to it.
/// A transaction can credit ADA to a registered stake account with no UTxO output
/// and no witness from that account.
///
/// See CIP-0159: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159
#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct DirectDeposits(pub(crate) LinkedHashMap<RewardAddress, Coin>);

impl_to_from!(DirectDeposits);

impl NoneOrEmpty for DirectDeposits {
    fn is_none_or_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[wasm_bindgen]
impl DirectDeposits {
    /// Returns an empty map. The CBOR and JSON decoders also accept an empty map.
    /// The CDDL requires at least one entry, so transaction building checks that
    /// the map is not empty, and body encoding omits an empty map.
    pub fn new() -> Self {
        Self(LinkedHashMap::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Adds or replaces an entry at the end of the map.
    /// Inserting an existing key moves that entry to the end, which can change
    /// the CBOR bytes and equality of the map.
    /// Returns the previous `Coin` if the key was already present.
    pub fn insert(&mut self, key: &RewardAddress, value: &Coin) -> Option<Coin> {
        self.0.insert(key.clone(), value.clone())
    }

    pub fn get(&self, key: &RewardAddress) -> Option<Coin> {
        self.0.get(key).map(|v| v.clone())
    }

    /// Reward addresses in map order.
    pub fn keys(&self) -> RewardAddresses {
        RewardAddresses(
            self.0
                .iter()
                .map(|(k, _v)| k.clone())
                .collect::<Vec<RewardAddress>>(),
        )
    }
}

impl serde::Serialize for DirectDeposits {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let map = self.0.iter().collect::<std::collections::BTreeMap<_, _>>();
        map.serialize(serializer)
    }
}

impl<'de> serde::de::Deserialize<'de> for DirectDeposits {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let map = <std::collections::BTreeMap<_, _> as serde::de::Deserialize>::deserialize(
            deserializer,
        )?;
        Ok(Self(map.into_iter().collect()))
    }
}

impl JsonSchema for DirectDeposits {
    fn schema_name() -> String {
        String::from("DirectDeposits")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        std::collections::BTreeMap::<RewardAddress, Coin>::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        std::collections::BTreeMap::<RewardAddress, Coin>::is_referenceable()
    }
}
