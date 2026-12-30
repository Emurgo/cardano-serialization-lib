# Serialization variance (1/1 verified ; 0/1 done)

This spec is for entries where existing code already matches the format, but the encoding and decoding approach must be updated for compatibility.

The logical fields stay. The wire shape may already parse in part, or the same type already stores every field. What must change is how the codec reads the bytes, records which encoding it saw, and writes that encoding back.

A change belongs here only when the existing type already covers the format, and implementing the change updates an existing codec, a service field on that type, or a builder default. Declaring a new protocol type for the same fields stays out.

Each subsection below:

- names the CHANGES.md section
- states the CDDL change
- shows the existing Rust type that already covers the format
- names the folder, module, and file
- gives the Rust declaration and the codec or builder change
- states imports and type dependencies in both directions

New entries start as `UNVERIFIED PROPOSAL`.

See previous decisions: [DIJK-0003](99_DECISIONS.md#dijk-0003).

---

## [ ] 1.2.1 block_transaction and 2.1 mempool_transaction

Status: VERIFIED PROPOSAL

CHANGES.md: [1.2.1 block_transaction](../CHANGES.md#121-block_transaction), [2.1 mempool_transaction](../CHANGES.md#21-mempool_transaction).

See previous decisions: [DIJK-0003](99_DECISIONS.md#dijk-0003), [DIJK-0014](99_DECISIONS.md#dijk-0014), [DIJK-0027](99_DECISIONS.md#dijk-0027).

CDDL explanation. Conway `transaction` order in `specs/conway.cddl`:

```
transaction =
  [transaction_body, transaction_witness_set, bool, auxiliary_data/ nil]
```

Dijkstra in-block form, CHANGES.md [1.2.1](../CHANGES.md#121-block_transaction) and `specs/dijkstra/dijkstra.cddl`:

```
block_transaction =
  [transaction_body, transaction_witness_set, auxiliary_data/ nil, bool]
```

Dijkstra submitted form, CHANGES.md [2.1](../CHANGES.md#21-mempool_transaction) and `specs/dijkstra/dijkstra.cddl`:

```
mempool_transaction =
  [ transaction_body, transaction_witness_set, auxiliary_data/ nil
  ]
  / [transaction_body, transaction_witness_set, true, auxiliary_data/ nil]
```

The three encodings this library must tell apart:

1. Legacy / Conway: flag before aux. Current `Transaction` codec writes and reads this 4-tuple.
2. Mempool: no flag. 3-tuple, aux last. The same mempool rule still allows the legacy 4-tuple with `true`.
3. Block: flag after aux. 4-tuple, producer `is_valid` last.

Existing `Transaction` in `rust/src/lib.rs` already covers the format entirely. The struct already stores body, witness set, `is_valid`, and optional aux data:

```rust
#[wasm_bindgen]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct Transaction {
    body: TransactionBody,
    witness_set: TransactionWitnessSet,
    is_valid: bool,
    auxiliary_data: Option<AuxiliaryData>,
}
```

`Transaction::new` already sets `is_valid: true`. `set_is_valid` already writes the flag. No new protocol type is required. Drop the old proposal to declare `BlockTransaction` or `MempoolTransaction`.

Add a service field like the one already on `TransactionOutput`:

```rust
#[serde(skip)]
serialization_format: Option<TransactionSerdeFormat>,
```

`TransactionSerdeFormat` options:

- `LegacyTx` — flag before aux
- `MempoolTx` — no flag
- `BlockTx` — flag after aux

Place `TransactionSerdeFormat` beside `CborContainerType` in `rust/src/serialization/ser_info/types.rs`. Edit `Transaction` in `rust/src/lib.rs`. Edit the codec in `rust/src/serialization/general.rs`. Edit the default in `rust/src/builders/tx_builder.rs`. Also update `FixedTransaction` in `rust/src/serialization/fixed_tx.rs` and `rust/src/protocol_types/fixed_tx.rs`, and `CborCalculator::get_bare_tx_size` in `rust/src/builders/batch_tools/cbor_calculator.rs`. Those two still assume the Conway 4-tuple. Also edit `rust/src/serialization/block/block_transactions.rs` to tag decoded transactions and share its `block_transaction` codec, and `rust/src/protocol_types/block/block_transactions.rs` to handle the encoding type of accepted transactions.

Current `Transaction` serialize in `rust/src/serialization/general.rs` always writes Conway order: array length 4, body, witnesses, `is_valid`, then aux or `nil`.

```rust
impl cbor_event::se::Serialize for Transaction {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(4))?;
        self.body.serialize(serializer)?;
        self.witness_set.serialize(serializer)?;
        serializer.write_special(CBORSpecial::Bool(self.is_valid))?;
        match &self.auxiliary_data {
            Some(x) => x.serialize(serializer),
            None => serializer.write_special(CBORSpecial::Null),
        }?;
        Ok(serializer)
    }
}
```

Current deserialize already accepts the Conway 4-tuple and the 3-tuple with no flag. A third special item that is a bool is the legacy flag; then aux or `nil` follows. A third item that is `nil` or aux forces `is_valid = true` and does not read a fourth item. That path already matches mempool with no flag. It does not record format. It misreads a block 4-tuple: slot 3 is taken as aux or `nil`, `is_valid` is forced true, and the trailing bool is left unread. Finite array length is unchecked (`/* TODO: check finite len somewhere */`).

Default format in the transaction builder for now is `LegacyTx`, with the valid flag always set to true by default. `TransactionBuilder::build_tx_unsafe` already builds `is_valid: true`. After this change it also sets `serialization_format: Some(TransactionSerdeFormat::LegacyTx)`. Later, when Dijkstra is on mainnet, the default becomes `MempoolTx`.

The parser must detect and record the format. Reject a definite array length other than 3 or 4 before reading fields. After body and witnesses:

- third item is a bool: `LegacyTx`. Require length 4. Read the bool into `is_valid`, including `false`. Then read aux or `nil`. Array must end.
- third item is aux or `nil`, and the definite length is 3: `MempoolTx`. Store `is_valid = true`.
- third item is aux or `nil`, and the definite length is 4: `BlockTx`. Read the next item as the bool `is_valid`.
- third item is aux or `nil`, and the array is indefinite: peek the next item. A break means `MempoolTx`. A bool means `BlockTx`.

Use the definite length for a definite array. Peeking past a definite 3-array reads the next item of the enclosing container or hits EOF.

The serializer must output according to the recorded format:

- `LegacyTx`: 4-tuple, body, witnesses, `is_valid`, aux or `nil`.
- `MempoolTx`: 3-tuple, body, witnesses, aux or `nil`. No flag.
- `BlockTx`: 4-tuple, body, witnesses, aux or `nil`, `is_valid`.

If the format is `LegacyTx` and the valid flag is false, the serializer must still output that legacy form truthfully. Do not enforce a true flag at the serialization level. A separate later validation may live on the builder.

When `serialization_format` is `None`, serialize as `LegacyTx` so a value built without an explicit format keeps today’s emit until the builder default changes.

Imports: `use crate::*;`. Relies on existing `TransactionBody`, `TransactionWitnessSet`, and `AuxiliaryData`. Nested body, witness, and aux encodings change in later CHANGES.md sections; this codec still compiles against the current Conway nested structs. Later user: submit path. `BlockTransactions` from [01 `block_body`](01_ZERO_CONFLICT.md#x-12-block_body) already has its own `block_transaction` codec and does not depend on this entry. Parent CHANGES.md [1. block](../CHANGES.md#1-block) is CHANGING and [2. transaction](../CHANGES.md#2-transaction) is REPLACING; those parent edits stay out of this section.

```rust
// rust/src/serialization/ser_info/types.rs
#[wasm_bindgen]
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TransactionSerdeFormat {
    LegacyTx = 0,
    MempoolTx = 1,
    BlockTx = 2,
}
```

```rust
// rust/src/lib.rs — add on Transaction, after auxiliary_data
    #[serde(skip)]
    serialization_format: Option<TransactionSerdeFormat>,
```

Leave the public getters `body`, `witness_set`, `is_valid`, and `auxiliary_data` as they are. Add `serialization_format`, same pattern as `TransactionOutput`. `Transaction` currently derives `PartialEq`. Drop that derive and implement `PartialEq` by hand so equality ignores `serialization_format`.

```rust
// rust/src/lib.rs
    pub fn serialization_format(&self) -> Option<TransactionSerdeFormat> {
        self.serialization_format.clone()
    }

impl PartialEq for Transaction {
    fn eq(&self, other: &Self) -> bool {
        self.body == other.body
            && self.witness_set == other.witness_set
            && self.is_valid == other.is_valid
            && self.auxiliary_data == other.auxiliary_data
    }
}
```

```rust
// rust/src/serialization/general.rs — serialize follows the recorded format
impl cbor_event::se::Serialize for Transaction {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        match self
            .serialization_format
            .clone()
            .unwrap_or(TransactionSerdeFormat::LegacyTx)
        {
            TransactionSerdeFormat::LegacyTx => {
                serializer.write_array(cbor_event::Len::Len(4))?;
                self.body.serialize(serializer)?;
                self.witness_set.serialize(serializer)?;
                serializer.write_special(CBORSpecial::Bool(self.is_valid))?;
                match &self.auxiliary_data {
                    Some(x) => x.serialize(serializer),
                    None => serializer.write_special(CBORSpecial::Null),
                }?;
            }
            TransactionSerdeFormat::MempoolTx => {
                serializer.write_array(cbor_event::Len::Len(3))?;
                self.body.serialize(serializer)?;
                self.witness_set.serialize(serializer)?;
                match &self.auxiliary_data {
                    Some(x) => x.serialize(serializer),
                    None => serializer.write_special(CBORSpecial::Null),
                }?;
            }
            TransactionSerdeFormat::BlockTx => {
                serialize_block_transaction(self, serializer)?;
            }
        }
        Ok(serializer)
    }
}
```

Update `Deserialize for Transaction` and `DeserializeEmbeddedGroup for Transaction` so they record `LegacyTx`, `MempoolTx`, or `BlockTx` from the rules above. Require the array to end after the last field of that format. Set `serialization_format` to `Some` of the detected variant.

```rust
// rust/src/serialization/general.rs
use crate::serialization::utils::{check_len, check_len_indefinite, is_break_tag};

impl Deserialize for Transaction {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            let ret = Self::deserialize_as_embedded_group(raw, len)?;
            check_len_indefinite(raw, len)?;
            Ok(ret)
        })()
        .map_err(|e| e.annotate("Transaction"))
    }
}

impl DeserializeEmbeddedGroup for Transaction {
    fn deserialize_as_embedded_group<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
        len: cbor_event::Len,
    ) -> Result<Self, DeserializeError> {
        if len != cbor_event::Len::Len(3) {
            check_len(len, 4, "Transaction")?;
        }
        let body = (|| -> Result<_, DeserializeError> { Ok(TransactionBody::deserialize(raw)?) })()
            .map_err(|e| e.annotate("body"))?;
        let witness_set =
            (|| -> Result<_, DeserializeError> { Ok(TransactionWitnessSet::deserialize(raw)?) })()
                .map_err(|e| e.annotate("witness_set"))?;
        let (detected_format, is_valid, auxiliary_data) = if next_is_bool(raw)? {
            check_len(len, 4, "Transaction")?;
            let is_valid = deserialize_is_valid(raw)?;
            let auxiliary_data = deserialize_auxiliary_data(raw)?;
            (TransactionSerdeFormat::LegacyTx, is_valid, auxiliary_data)
        } else {
            let auxiliary_data = deserialize_auxiliary_data(raw)?;
            let has_trailing_flag = match len {
                cbor_event::Len::Len(n) => n == 4,
                cbor_event::Len::Indefinite => !next_is_break(raw)?,
            };
            if has_trailing_flag {
                let is_valid = deserialize_is_valid(raw)?;
                (TransactionSerdeFormat::BlockTx, is_valid, auxiliary_data)
            } else {
                (TransactionSerdeFormat::MempoolTx, true, auxiliary_data)
            }
        };
        Ok(Transaction {
            body,
            witness_set,
            is_valid,
            auxiliary_data,
            serialization_format: Some(detected_format),
        })
    }
}

// Peek helpers leave the reader where it was.
pub(super) fn next_is_bool<R: BufRead + Seek>(
    raw: &mut Deserializer<R>,
) -> Result<bool, DeserializeError> {
    Ok(matches!(peek_special(raw)?, Some(CBORSpecial::Bool(_))))
}

pub(super) fn next_is_break<R: BufRead + Seek>(
    raw: &mut Deserializer<R>,
) -> Result<bool, DeserializeError> {
    Ok(peek_special(raw)? == Some(CBORSpecial::Break))
}

fn peek_special<R: BufRead + Seek>(
    raw: &mut Deserializer<R>,
) -> Result<Option<CBORSpecial>, DeserializeError> {
    if raw.cbor_type()? != CBORType::Special {
        return Ok(None);
    }
    let start = raw.as_mut_ref().seek(SeekFrom::Current(0)).unwrap();
    let special = raw.special()?;
    raw.as_mut_ref().seek(SeekFrom::Start(start)).unwrap();
    Ok(Some(special))
}
```

Move the `block_transaction` codec from `rust/src/serialization/block/block_transactions.rs` into `rust/src/serialization/general.rs`, beside the `Transaction` codec. `serialization::block` and `serialization::block::block_transactions` are private modules, so `pub(crate)` alone would not expose the codec to `general.rs`. Make the moved functions `pub(super)` and import them from `block_transactions.rs`. The `BlockTx` serializer arm calls `serialize_block_transaction`. Both decoders call `deserialize_auxiliary_data` and `deserialize_is_valid`. `BlockTransactions` still always writes the `block_transaction` form. Its decoder records `BlockTx`, so `get(i).to_bytes()` writes the form the transaction arrived in.

```rust
// rust/src/serialization/general.rs
pub(super) fn serialize_block_transaction<'se, W: Write>(
    tx: &Transaction,
    serializer: &'se mut Serializer<W>,
) -> cbor_event::Result<&'se mut Serializer<W>> {
    // unchanged body, moved from block_transactions.rs
}

pub(super) fn deserialize_auxiliary_data<R: BufRead + Seek>(
    raw: &mut Deserializer<R>,
) -> Result<Option<AuxiliaryData>, DeserializeError> {
    (|| -> Result<_, DeserializeError> {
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
    .map_err(|e| e.annotate("auxiliary_data"))
}

pub(super) fn deserialize_is_valid<R: BufRead + Seek>(
    raw: &mut Deserializer<R>,
) -> Result<bool, DeserializeError> {
    (|| -> Result<_, DeserializeError> {
        match raw.special()? {
            CBORSpecial::Bool(b) => Ok(b),
            _ => Err(DeserializeFailure::ExpectedBool.into()),
        }
    })()
    .map_err(|e| e.annotate("is_valid"))
}

pub(super) fn deserialize_block_transaction<R: BufRead + Seek>(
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
        let auxiliary_data = deserialize_auxiliary_data(raw)?;
        let is_valid = deserialize_is_valid(raw)?;
        check_len_indefinite(raw, len)?;
        Ok(Transaction {
            body,
            witness_set,
            is_valid,
            auxiliary_data,
            serialization_format: Some(TransactionSerdeFormat::BlockTx),
        })
    })()
    .map_err(|e| e.annotate("Transaction"))
}
```

```rust
// rust/src/serialization/block/block_transactions.rs
use crate::serialization::general::{deserialize_block_transaction, serialize_block_transaction};
use crate::serialization::utils::is_break_tag;
```

Once this spec and its `TransactionSerdeFormat` encoding types land, `BlockTransactions` must also either reject any encoding type except `BlockTx`, or change the encoding type to `BlockTx` on the accepted clone. Apply that choice in `rust/src/protocol_types/block/block_transactions.rs`, where `add`, `TryFrom<Vec<Transaction>>`, and JSON decoding accept transactions.

```rust
// rust/src/lib.rs — Transaction::new
        Self {
            body: body.clone(),
            witness_set: witness_set.clone(),
            is_valid: true,
            auxiliary_data: auxiliary_data.clone(),
            serialization_format: Some(TransactionSerdeFormat::LegacyTx),
        }
```

```rust
// rust/src/builders/tx_builder.rs — build_tx_unsafe
        Ok(Transaction {
            body: self.build()?,
            witness_set: self.get_witness_set(),
            is_valid: true,
            auxiliary_data: self.auxiliary_data.clone(),
            serialization_format: Some(TransactionSerdeFormat::LegacyTx),
        })
```

`tx_builder.rs` has a second `Transaction { ... }` on the combined-witness path around line 91. That init also needs the field.

```rust
// rust/src/builders/tx_builder.rs — combined-witness Transaction init
    Ok(Transaction {
        body,
        witness_set,
        is_valid: true,
        auxiliary_data: tx_builder.auxiliary_data.clone(),
        serialization_format: Some(TransactionSerdeFormat::LegacyTx),
    })
```

`Transaction::new` sets the same default format and `is_valid: true`. When Dijkstra is on mainnet, change both defaults to `TransactionSerdeFormat::MempoolTx`.

`FixedTransaction` deserialize currently follows the Conway 4-tuple and the same 3-tuple-tolerant path. Apply the same detect rules, using the definite length to tell `MempoolTx` from `BlockTx` and checking the length with `check_len` and `check_len_indefinite`. Reuse `next_is_bool`, `next_is_break`, and `deserialize_is_valid` from `general.rs`. Record the format if `FixedTransaction` gains the field, and write the matching tuple on serialize. Keep original body and aux bytes for hashing. `CborCalculator::get_bare_tx_size` currently sizes every tx as a 4-array with a 1-byte `is_valid`. Size `MempoolTx` as a 3-array with no flag. Size `BlockTx` as a 4-array with the flag after aux. When the builder default is still `LegacyTx`, keep today’s 4-array size.
