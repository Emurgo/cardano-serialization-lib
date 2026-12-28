use crate::*;

impl cbor_event::se::Serialize for MaxPledgeLeverage {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        match &self.value {
            Some(interval) => interval.serialize(serializer),
            None => serializer.write_special(CBORSpecial::Null),
        }
    }
}

impl Deserialize for MaxPledgeLeverage {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            if raw.cbor_type()? == CBORType::Special {
                if raw.special()? != CBORSpecial::Null {
                    return Err(DeserializeFailure::ExpectedNull.into());
                }
                Ok(Self { value: None })
            } else {
                Ok(Self {
                    value: Some(UnitInterval::deserialize(raw)?),
                })
            }
        })()
        .map_err(|e| e.annotate("MaxPledgeLeverage"))
    }
}
