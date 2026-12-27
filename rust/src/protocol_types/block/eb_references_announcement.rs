use crate::*;

/// Endorser-block announcement carried in the Dijkstra header.
/// Pairs the endorser-block hash with the byte size of its reference map,
/// so a peer can budget the endorser-block fetch before requesting it.
///
/// See CIP-0164: https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164
#[wasm_bindgen]
#[derive(Clone, Eq, PartialEq, Debug, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct EbReferencesAnnouncement {
    pub(crate) eb_hash: BlockHash,
    pub(crate) eb_size: u32,
}

impl_to_from!(EbReferencesAnnouncement);

#[wasm_bindgen]
impl EbReferencesAnnouncement {
    /// Hash of the announced endorser block.
    pub fn eb_hash(&self) -> BlockHash {
        self.eb_hash.clone()
    }

    /// Byte size of the endorser-block reference map.
    pub fn eb_size(&self) -> u32 {
        self.eb_size
    }

    pub fn new(eb_hash: &BlockHash, eb_size: u32) -> Self {
        Self {
            eb_hash: eb_hash.clone(),
            eb_size,
        }
    }
}
