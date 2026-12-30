use crate::serialization::utils::{check_len, check_len_indefinite};
use crate::*;

impl cbor_event::se::Serialize for EbReferencesAnnouncement {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(2))?;
        self.serialize_as_embedded_group(serializer)
    }
}

impl SerializeEmbeddedGroup for EbReferencesAnnouncement {
    fn serialize_as_embedded_group<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        self.eb_hash.serialize(serializer)?;
        self.eb_size.serialize(serializer)?;
        Ok(serializer)
    }
}

impl Deserialize for EbReferencesAnnouncement {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            check_len(len, 2, "(eb_hash, eb_size)")?;
            let ret = Self::deserialize_as_embedded_group(raw, len)?;
            check_len_indefinite(raw, len)?;
            Ok(ret)
        })()
        .map_err(|e| e.annotate("EbReferencesAnnouncement"))
    }
}

impl DeserializeEmbeddedGroup for EbReferencesAnnouncement {
    fn deserialize_as_embedded_group<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
        _: cbor_event::Len,
    ) -> Result<Self, DeserializeError> {
        let eb_hash = (|| -> Result<_, DeserializeError> { Ok(BlockHash::deserialize(raw)?) })()
            .map_err(|e| e.annotate("eb_hash"))?;
        let eb_size = (|| -> Result<_, DeserializeError> { Ok(u32::deserialize(raw)?) })()
            .map_err(|e| e.annotate("eb_size"))?;
        Ok(EbReferencesAnnouncement { eb_hash, eb_size })
    }
}
