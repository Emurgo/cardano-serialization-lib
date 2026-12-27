use crate::serialization::utils::{check_len, check_len_indefinite, is_break_tag};
use crate::*;

// block_transaction = [transaction_body, transaction_witness_set, auxiliary_data/ nil, bool]
fn serialize_block_transaction<'se, W: Write>(
    tx: &Transaction,
    serializer: &'se mut Serializer<W>,
) -> cbor_event::Result<&'se mut Serializer<W>> {
    serializer.write_array(cbor_event::Len::Len(4))?;
    tx.body.serialize(serializer)?;
    tx.witness_set.serialize(serializer)?;
    match &tx.auxiliary_data {
        Some(x) => x.serialize(serializer),
        None => serializer.write_special(CBORSpecial::Null),
    }?;
    serializer.write_special(CBORSpecial::Bool(tx.is_valid))
}

fn deserialize_block_transaction<R: BufRead + Seek>(
    raw: &mut Deserializer<R>,
) -> Result<Transaction, DeserializeError> {
    (|| -> Result<_, DeserializeError> {
        let len = raw.array()?;
        check_len(len, 4, "Transaction")?;
        let body = (|| -> Result<_, DeserializeError> { Ok(TransactionBody::deserialize(raw)?) })()
            .map_err(|e| e.annotate("body"))?;
        let witness_set =
            (|| -> Result<_, DeserializeError> { Ok(TransactionWitnessSet::deserialize(raw)?) })()
                .map_err(|e| e.annotate("witness_set"))?;
        let auxiliary_data = (|| -> Result<_, DeserializeError> {
            Ok(match raw.cbor_type()? != CBORType::Special {
                true => Some(AuxiliaryData::deserialize(raw)?),
                false => {
                    if raw.special()? != CBORSpecial::Null {
                        return Err(DeserializeFailure::ExpectedNull.into());
                    }
                    None
                }
            })
        })()
        .map_err(|e| e.annotate("auxiliary_data"))?;
        let is_valid = (|| -> Result<_, DeserializeError> {
            match raw.special()? {
                CBORSpecial::Bool(b) => Ok(b),
                _ => Err(DeserializeFailure::ExpectedBool.into()),
            }
        })()
        .map_err(|e| e.annotate("is_valid"))?;
        check_len_indefinite(raw, len)?;
        Ok(Transaction {
            body,
            witness_set,
            is_valid,
            auxiliary_data,
        })
    })()
    .map_err(|e| e.annotate("Transaction"))
}

impl cbor_event::se::Serialize for BlockTransactions {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(self.0.len() as u64))?;
        for element in &self.0 {
            serialize_block_transaction(element, serializer)?;
        }
        Ok(serializer)
    }
}

impl Deserialize for BlockTransactions {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        let mut arr = Vec::new();
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            if let cbor_event::Len::Len(n) = len {
                Self::check_transactions_len(n.min(usize::MAX as u64) as usize)?;
            }
            while match len {
                cbor_event::Len::Len(n) => arr.len() < n as usize,
                cbor_event::Len::Indefinite => !is_break_tag(raw, "BlockTransactions")?,
            } {
                Self::check_transactions_len(arr.len() + 1)?;
                arr.push(deserialize_block_transaction(raw)?);
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("BlockTransactions"))?;
        Ok(Self(arr))
    }
}
