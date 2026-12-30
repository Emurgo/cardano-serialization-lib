use crate::serialization::utils::{check_len, check_len_indefinite};
use crate::*;

impl cbor_event::se::Serialize for HeaderVersionInfo {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(2))?;
        self.serialize_as_embedded_group(serializer)
    }
}

impl SerializeEmbeddedGroup for HeaderVersionInfo {
    fn serialize_as_embedded_group<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        self.highest_supported_major_version.serialize(serializer)?;
        self.self_reported_software_tag.serialize(serializer)?;
        Ok(serializer)
    }
}

impl Deserialize for HeaderVersionInfo {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            check_len(
                len,
                2,
                "(highest_supported_major_version, self_reported_software_tag)",
            )?;
            let ret = Self::deserialize_as_embedded_group(raw, len)?;
            check_len_indefinite(raw, len)?;
            Ok(ret)
        })()
        .map_err(|e| e.annotate("HeaderVersionInfo"))
    }
}

impl DeserializeEmbeddedGroup for HeaderVersionInfo {
    fn deserialize_as_embedded_group<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
        _: cbor_event::Len,
    ) -> Result<Self, DeserializeError> {
        let highest_supported_major_version =
            (|| -> Result<_, DeserializeError> { Ok(u32::deserialize(raw)?) })()
                .map_err(|e| e.annotate("highest_supported_major_version"))?;
        let self_reported_software_tag =
            (|| -> Result<_, DeserializeError> { Ok(u32::deserialize(raw)?) })()
                .map_err(|e| e.annotate("self_reported_software_tag"))?;
        Ok(HeaderVersionInfo {
            highest_supported_major_version,
            self_reported_software_tag,
        })
    }
}
