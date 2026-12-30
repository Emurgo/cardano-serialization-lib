use crate::*;

/// Header field 9 pair. Conway and earlier eras already stored this slot
/// with the same meaning. Dijkstra only names that meaning.
/// This is not `ProtocolVersion`. `ProtocolVersion` stays the era
/// protocol version on hard-fork actions.
/// The first number is the highest major version the block producer supports.
/// The second number is a software tag the producer reports about itself.
///
/// See:
/// * ledger issue 5763: https://github.com/IntersectMBO/cardano-ledger/issues/5763
/// * CIP-0164: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164
/// * CIP-0203: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0203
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
pub struct HeaderVersionInfo {
    pub(crate) highest_supported_major_version: u32,
    pub(crate) self_reported_software_tag: u32,
}

impl_to_from!(HeaderVersionInfo);

#[wasm_bindgen]
impl HeaderVersionInfo {
    /// Highest major version the block producer supports.
    pub fn highest_supported_major_version(&self) -> u32 {
        self.highest_supported_major_version
    }

    /// Software tag the block producer reports about itself.
    pub fn self_reported_software_tag(&self) -> u32 {
        self.self_reported_software_tag
    }

    pub fn new(highest_supported_major_version: u32, self_reported_software_tag: u32) -> Self {
        Self {
            highest_supported_major_version,
            self_reported_software_tag,
        }
    }
}
