use crate::serialization::utils::{check_len, check_len_indefinite};
use crate::*;

impl cbor_event::se::Serialize for AccountBalanceInterval {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        match &self.0 {
            AccountBalanceIntervalEnum::Exact(coin) => coin.serialize(serializer),
            AccountBalanceIntervalEnum::Range {
                inclusive_lower_bound,
                exclusive_upper_bound,
            } => {
                serializer.write_array(cbor_event::Len::Len(2))?;
                match inclusive_lower_bound {
                    Some(c) => c.serialize(serializer),
                    None => serializer.write_special(CBORSpecial::Null),
                }?;
                match exclusive_upper_bound {
                    Some(c) => c.serialize(serializer),
                    None => serializer.write_special(CBORSpecial::Null),
                }?;
                Ok(serializer)
            }
        }
    }
}

impl Deserialize for AccountBalanceInterval {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            match raw.cbor_type()? {
                CBORType::UnsignedInteger => Ok(Self(AccountBalanceIntervalEnum::Exact(
                    Coin::deserialize(raw)?,
                ))),
                CBORType::Array => {
                    let len = raw.array()?;
                    check_len(len, 2, "(inclusive_lower_bound, exclusive_upper_bound)")?;
                    let inclusive_lower_bound = match raw.cbor_type()? != CBORType::Special {
                        true => Some(Coin::deserialize(raw)?),
                        false => {
                            if raw.special()? != CBORSpecial::Null {
                                return Err(DeserializeFailure::ExpectedNull.into());
                            }
                            None
                        }
                    };
                    let exclusive_upper_bound = match raw.cbor_type()? != CBORType::Special {
                        true => Some(Coin::deserialize(raw)?),
                        false => {
                            if raw.special()? != CBORSpecial::Null {
                                return Err(DeserializeFailure::ExpectedNull.into());
                            }
                            None
                        }
                    };
                    Self::check_range_bounds(&inclusive_lower_bound, &exclusive_upper_bound)?;
                    check_len_indefinite(raw, len)?;
                    Ok(Self(AccountBalanceIntervalEnum::Range {
                        inclusive_lower_bound,
                        exclusive_upper_bound,
                    }))
                }
                other => Err(DeserializeFailure::CustomError(format!(
                    "expected coin or 2-array, found {:?}",
                    other
                ))
                .into()),
            }
        })()
        .map_err(|e| e.annotate("AccountBalanceInterval"))
    }
}
