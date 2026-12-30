use crate::protocol_types::Deserialize;
use crate::{DeserializeError, DeserializeFailure, LeiosSignature};
use cbor_event::de::Deserializer;
use cbor_event::se::Serializer;

impl cbor_event::se::Serialize for LeiosSignature {
    fn serialize<'se, W: std::io::Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_bytes(&self.0)
    }
}

impl Deserialize for LeiosSignature {
    fn deserialize<R: std::io::BufRead>(
        raw: &mut Deserializer<R>,
    ) -> Result<Self, DeserializeError> {
        (|| -> Result<Self, DeserializeError> {
            let bytes = raw.bytes()?;
            if bytes.len() != Self::BYTE_COUNT {
                return Err(DeserializeFailure::CBOR(cbor_event::Error::WrongLen(
                    Self::BYTE_COUNT as u64,
                    cbor_event::Len::Len(bytes.len() as u64),
                    "leios signature length",
                ))
                .into());
            }
            Ok(LeiosSignature(bytes))
        })()
        .map_err(|e| e.annotate("LeiosSignature"))
    }
}
