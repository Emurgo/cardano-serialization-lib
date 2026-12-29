use crate::*;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub enum GuardsEnum {
    KeyHashes(Ed25519KeyHashes),
    Credentials(Credentials),
}

#[wasm_bindgen]
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct Guards(pub(crate) GuardsEnum);

impl_to_from!(Guards);

impl NoneOrEmpty for Guards {
    fn is_none_or_empty(&self) -> bool {
        match &self.0 {
            GuardsEnum::KeyHashes(hashes) => hashes.is_none_or_empty(),
            GuardsEnum::Credentials(creds) => creds.len() == 0,
        }
    }
}

#[wasm_bindgen]
impl Guards {
    pub fn new_key_hashes(key_hashes: &Ed25519KeyHashes) -> Self {
        Self(GuardsEnum::KeyHashes(key_hashes.clone()))
    }

    pub fn new_credentials(credentials: &Credentials) -> Self {
        Self(GuardsEnum::Credentials(credentials.clone()))
    }

    pub fn key_hashes(&self) -> Option<Ed25519KeyHashes> {
        match &self.0 {
            GuardsEnum::KeyHashes(hashes) => Some(hashes.clone()),
            GuardsEnum::Credentials(_) => None,
        }
    }

    pub fn credentials(&self) -> Option<Credentials> {
        match &self.0 {
            GuardsEnum::Credentials(creds) => Some(creds.clone()),
            GuardsEnum::KeyHashes(_) => None,
        }
    }
}
