use crate::serialization::utils::{check_len, check_len_indefinite};
use crate::*;

impl cbor_event::se::Serialize for LeiosCertificate {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(2))?;
        serializer.write_bytes(&self.signers)?;
        self.signature.serialize(serializer)?;
        Ok(serializer)
    }
}

impl Deserialize for LeiosCertificate {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            check_len(len, 2, "LeiosCertificate")?;
            let signers = (|| -> Result<_, DeserializeError> {
                let bytes = raw.bytes()?;
                Self::check_signers_len(&bytes)?;
                Ok(bytes)
            })()
            .map_err(|e| e.annotate("signers"))?;
            let signature =
                (|| -> Result<_, DeserializeError> { Ok(LeiosSignature::deserialize(raw)?) })()
                    .map_err(|e| e.annotate("signature"))?;
            check_len_indefinite(raw, len)?;
            Ok(Self { signers, signature })
        })()
        .map_err(|e| e.annotate("LeiosCertificate"))
    }
}
