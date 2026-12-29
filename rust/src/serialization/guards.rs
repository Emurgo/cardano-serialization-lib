use crate::serialization::utils::skip_set_tag;
use crate::*;
use std::io::SeekFrom;

impl cbor_event::se::Serialize for Guards {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        match &self.0 {
            GuardsEnum::KeyHashes(hashes) => hashes.serialize(serializer),
            GuardsEnum::Credentials(creds) => creds.serialize(serializer),
        }
    }
}

impl Deserialize for Guards {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let start = raw.as_mut_ref().seek(SeekFrom::Current(0)).unwrap();
            let _ = skip_set_tag(raw)?;
            let len = raw.array()?;
            let first_is_credential = match len {
                cbor_event::Len::Len(0) => false,
                _ => raw.cbor_type()? == CBORType::Array,
            };
            raw.as_mut_ref().seek(SeekFrom::Start(start)).unwrap();
            if first_is_credential {
                Ok(Guards::new_credentials(&Credentials::deserialize(raw)?))
            } else {
                Ok(Guards::new_key_hashes(&Ed25519KeyHashes::deserialize(raw)?))
            }
        })()
        .map_err(|e| e.annotate("Guards"))
    }
}
