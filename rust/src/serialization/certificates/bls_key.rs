use crate::serialization::utils::{check_len, check_len_indefinite};
use crate::*;

impl cbor_event::se::Serialize for BlsKey {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(2))?;
        serializer.write_bytes(&self.bls_pubkey)?;
        serializer.write_bytes(&self.bls_possession_proof)?;
        Ok(serializer)
    }
}

impl Deserialize for BlsKey {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            check_len(len, 2, "(bls_pubkey, bls_possession_proof)")?;
            let bls_pubkey = (|| -> Result<_, DeserializeError> {
                let bytes = raw.bytes()?;
                Self::check_pubkey_len(&bytes)?;
                Ok(bytes)
            })()
            .map_err(|e| e.annotate("bls_pubkey"))?;
            let bls_possession_proof = (|| -> Result<_, DeserializeError> {
                let bytes = raw.bytes()?;
                Self::check_proof_len(&bytes)?;
                Ok(bytes)
            })()
            .map_err(|e| e.annotate("bls_possession_proof"))?;
            check_len_indefinite(raw, len)?;
            Ok(Self {
                bls_pubkey,
                bls_possession_proof,
            })
        })()
        .map_err(|e| e.annotate("BlsKey"))
    }
}
