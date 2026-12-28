use crate::serialization::utils::is_break_tag;
use crate::*;
use hashlink::LinkedHashMap;

impl cbor_event::se::Serialize for AccountBalanceIntervals {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_map(cbor_event::Len::Len(self.0.len() as u64))?;
        for (key, value) in &self.0 {
            key.serialize(serializer)?;
            value.serialize(serializer)?;
        }
        Ok(serializer)
    }
}

impl Deserialize for AccountBalanceIntervals {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        let mut table = LinkedHashMap::new();
        (|| -> Result<_, DeserializeError> {
            let len = raw.map()?;
            while match len {
                cbor_event::Len::Len(n) => (table.len() as u64) < n,
                cbor_event::Len::Indefinite => !is_break_tag(raw, "AccountBalanceIntervals")?,
            } {
                let key = RewardAddress::deserialize(raw)?;
                let value = AccountBalanceInterval::deserialize(raw)?;
                if table.contains_key(&key) {
                    return Err(DeserializeFailure::DuplicateKey(Key::Str(
                        key.to_address().to_hex(),
                    ))
                    .into());
                }
                table.insert(key, value);
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("AccountBalanceIntervals"))?;
        Ok(Self(table))
    }
}
