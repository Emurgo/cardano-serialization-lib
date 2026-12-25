# Zero conflict changes (0/23 done)

A change belongs here only when implementing it adds new files, new types, and new codec impls, and leaves every existing protocol type, field, constructor, and function unchanged.

A CHANGES.md section whose kind is CHANGING, REPLACING, EXPANDING, or REMOVING stays out, even when a child type inside it is new. When that child type can be declared on its own, this section lists only the child. The parent edit stays out.

A new type that can be declared only by editing an existing enum, struct, map, or function stays out.

Wiring a new type into an existing entity is a later change. Adding a field to `HeaderBody`, a key to `TransactionBody`, a variant to `NativeScript`, or a language id to `LanguageKind` edits an existing entity.

Each subsection below:

- names the CHANGES.md section
- states the CDDL addition
- names the folder, module, and file
- gives the Rust declaration and the code to add
- states imports and type dependencies in both directions

Module registration (`mod` / `pub use` lines in an existing `mod.rs`) is the way new modules enter the crate. Those lines do not change a protocol type.

`crate::*` already re-exports `protocol_types`, so a new file that starts with `use crate::*;` needs no extra import once the parent module re-exports the type.

Land order follows dependencies: primitives first, then types that use them, then composites.

Registration to add when the new modules land:

`rust/src/protocol_types/block/mod.rs`, after `mod header_body; pub use header_body::*;`:

```rust
mod header_version_info;
pub use header_version_info::*;

mod eb_references_announcement;
pub use eb_references_announcement::*;

mod leios_signature;
pub use leios_signature::*;

mod leios_certificate;
pub use leios_certificate::*;

mod peras_certificate;
pub use peras_certificate::*;

mod block_transaction;
pub use block_transaction::*;

mod block_transactions;
pub use block_transactions::*;

mod block_body;
pub use block_body::*;

mod eb_references;
pub use eb_references::*;
```

`rust/src/serialization/block/mod.rs`, after `mod header_body;`:

```rust
mod header_version_info;
mod eb_references_announcement;
mod leios_signature;
mod leios_certificate;
mod peras_certificate;
mod block_transaction;
mod block_transactions;
mod block_body;
mod eb_references;
```

`rust/src/protocol_types/mod.rs`, after `mod block; pub use block::*;`:

```rust
mod mempool_transaction;
pub use mempool_transaction::*;

mod required_top_level_guards;
pub use required_top_level_guards::*;

mod direct_deposits;
pub use direct_deposits::*;

mod account_balance_interval;
pub use account_balance_interval::*;

mod account_balance_intervals;
pub use account_balance_intervals::*;

mod script_require_guard;
pub use script_require_guard::*;
```

`rust/src/serialization/mod.rs`, after `mod block;`:

```rust
mod mempool_transaction;
mod required_top_level_guards;
mod direct_deposits;
mod account_balance_interval;
mod account_balance_intervals;
mod script_require_guard;
```

`rust/src/protocol_types/certificates/mod.rs`, after `mod pool_registration; pub use pool_registration::*;`:

```rust
mod bls_key;
pub use bls_key::*;
```

`rust/src/serialization/certificates/mod.rs`, after `mod pool_registration;`:

```rust
mod bls_key;
```

`rust/src/protocol_types/numeric/mod.rs`, after `mod big_num; pub use big_num::*;`:

```rust
mod max_word32;
pub use max_word32::*;

mod positive_word32;
pub use positive_word32::*;

mod positive_interval;
pub use positive_interval::*;

mod max_pledge_leverage;
pub use max_pledge_leverage::*;

mod slot_interval;
pub use slot_interval::*;
```

`rust/src/serialization/numeric/mod.rs`, after `mod big_num;`:

```rust
mod positive_word32;
mod positive_interval;
mod max_pledge_leverage;
```

`rust/src/protocol_types/plutus/mod.rs`, after `mod plutus_script; pub use plutus_script::*;`:

```rust
mod plutus_v4_script;
pub use plutus_v4_script::*;
```

`rust/src/serialization/plutus/mod.rs`, after `mod plutus_script;`:

```rust
mod plutus_v4_script;
```

`slot_interval` and `max_word32` are aliases or constants. They need no codec file.

---

## [ ] 1.1.1.2 header_version_info

CHANGES.md: [1.1.1.2 header_version_info](../CHANGES.md#1112-header_version_info).

CDDL addition:

```
header_version_info =
  [ highest_supported_major_version : uint .size 4
  , self_reported_software_tag : uint .size 4
  ]
```

This is a new 2-tuple of `uint .size 4`. Conway `protocol_version` is `[major_protocol_version, uint .size 4]` with major in `0 .. 12`. Defining the tuple is a new type. Parent CHANGES.md [1.1.1 header_body](../CHANGES.md#111-header_body) is CHANGING, so swapping `HeaderBody.protocol_version` for this tuple stays out of this section.

Folder: `rust/src/protocol_types/block/` (existing). New module `header_version_info`. New file `rust/src/protocol_types/block/header_version_info.rs`. Codec: new file `rust/src/serialization/block/header_version_info.rs`.

Declare a wasm struct with two `u32` fields, same shape as `ProtocolVersion` in `rust/src/lib.rs`.

Imports: `use crate::*;` after re-export. Relies on no new type. Later users: Dijkstra `HeaderBody` field 9, once that field is replaced.

```rust
// rust/src/protocol_types/block/header_version_info.rs
use crate::*;

#[wasm_bindgen]
#[derive(
    Clone,
    Debug,
    Hash,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    serde::Serialize,
    serde::Deserialize,
    JsonSchema,
)]
pub struct HeaderVersionInfo {
    highest_supported_major_version: u32,
    self_reported_software_tag: u32,
}

impl_to_from!(HeaderVersionInfo);

#[wasm_bindgen]
impl HeaderVersionInfo {
    pub fn highest_supported_major_version(&self) -> u32 {
        self.highest_supported_major_version
    }

    pub fn self_reported_software_tag(&self) -> u32 {
        self.self_reported_software_tag
    }

    pub fn new(highest_supported_major_version: u32, self_reported_software_tag: u32) -> Self {
        Self {
            highest_supported_major_version,
            self_reported_software_tag,
        }
    }
}
```

```rust
// rust/src/serialization/block/header_version_info.rs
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
            let ret = Self::deserialize_as_embedded_group(raw, len);
            match len {
                cbor_event::Len::Len(_) => {}
                cbor_event::Len::Indefinite => match raw.special()? {
                    CBORSpecial::Break => {}
                    _ => return Err(DeserializeFailure::EndingBreakMissing.into()),
                },
            }
            ret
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
```

Leave `ProtocolVersion` and `HeaderBody` unchanged.

---

## [ ] 1.1.1.3 eb_references_announcement

CHANGES.md: [1.1.1.3 eb_references_announcement](../CHANGES.md#1113-eb_references_announcement).

CDDL addition:

```
eb_references_announcement =
  [ eb_hash : hash32
  , eb_size : uint .size 4
  ]
```

New 2-tuple: endorser-block hash and the byte size of the EB reference map. Defining the pair is a new type. Parent CHANGES.md [1.1.1 header_body](../CHANGES.md#111-header_body) is CHANGING, so adding the header field stays out of this section.

Folder: `rust/src/protocol_types/block/`. New module `eb_references_announcement`. New file `rust/src/protocol_types/block/eb_references_announcement.rs`. Codec: `rust/src/serialization/block/eb_references_announcement.rs`.

`hash32` is existing `BlockHash` (`impl_hash_type!(BlockHash, 32)`).

Imports: `use crate::*;`. Relies on existing `BlockHash`. Later users: Dijkstra `HeaderBody` field 11. The announcement does not embed `EbReferences`.

```rust
// rust/src/protocol_types/block/eb_references_announcement.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Eq, PartialEq, Debug, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct EbReferencesAnnouncement {
    eb_hash: BlockHash,
    eb_size: u32,
}

impl_to_from!(EbReferencesAnnouncement);

#[wasm_bindgen]
impl EbReferencesAnnouncement {
    pub fn eb_hash(&self) -> BlockHash {
        self.eb_hash.clone()
    }

    pub fn eb_size(&self) -> u32 {
        self.eb_size
    }

    pub fn new(eb_hash: &BlockHash, eb_size: u32) -> Self {
        Self {
            eb_hash: eb_hash.clone(),
            eb_size,
        }
    }
}
```

```rust
// rust/src/serialization/block/eb_references_announcement.rs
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
            let ret = Self::deserialize_as_embedded_group(raw, len);
            match len {
                cbor_event::Len::Len(_) => {}
                cbor_event::Len::Indefinite => match raw.special()? {
                    CBORSpecial::Break => {}
                    _ => return Err(DeserializeFailure::EndingBreakMissing.into()),
                },
            }
            ret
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
```

Leave `HeaderBody` unchanged.

---

## [ ] 1.2 block_body

CHANGES.md: [1.2 block_body](../CHANGES.md#12-block_body).

CDDL addition:

```
block_body =
  [ transactions      : [0*65535 block_transaction]
  , leios_certificate : leios_certificate/ nil
  , peras_certificate : peras_certificate/ nil
  ]
```

New 3-tuple. Defining `BlockBody` is a new type. Parent CHANGES.md [1. block](../CHANGES.md#1-block) is CHANGING, so replacing the four Conway body arrays on `Block` stays out of this section.

Folder: `rust/src/protocol_types/block/`. New modules `block_transactions` and `block_body`. New files:

- `rust/src/protocol_types/block/block_transactions.rs`
- `rust/src/protocol_types/block/block_body.rs`
- `rust/src/serialization/block/block_transactions.rs`
- `rust/src/serialization/block/block_body.rs`

`BlockTransactions` is the `[0*65535 block_transaction]` container, same collection style as `TransactionBodies`.

Imports: `use crate::*;`. Relies on added `BlockTransaction`, `LeiosCertificate`, and `PerasCertificate`. Later user: Dijkstra `Block` second field.

```rust
// rust/src/protocol_types/block/block_transactions.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Eq, Debug, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct BlockTransactions(pub(crate) Vec<BlockTransaction>);

impl_to_from!(BlockTransactions);

#[wasm_bindgen]
impl BlockTransactions {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn get(&self, index: usize) -> BlockTransaction {
        self.0[index].clone()
    }

    pub fn add(&mut self, elem: &BlockTransaction) {
        self.0.push(elem.clone());
    }
}

impl_vec_wrapper!(BlockTransactions, BlockTransaction);
```

```rust
// rust/src/protocol_types/block/block_body.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Eq, Debug, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct BlockBody {
    transactions: BlockTransactions,
    leios_certificate: Option<LeiosCertificate>,
    peras_certificate: Option<PerasCertificate>,
}

impl_to_from!(BlockBody);

#[wasm_bindgen]
impl BlockBody {
    pub fn transactions(&self) -> BlockTransactions {
        self.transactions.clone()
    }

    pub fn leios_certificate(&self) -> Option<LeiosCertificate> {
        self.leios_certificate.clone()
    }

    pub fn peras_certificate(&self) -> Option<PerasCertificate> {
        self.peras_certificate.clone()
    }

    pub fn new(
        transactions: &BlockTransactions,
        leios_certificate: Option<LeiosCertificate>,
        peras_certificate: Option<PerasCertificate>,
    ) -> Result<Self, JsError> {
        if transactions.len() > 65535 {
            return Err(JsError::from_str("transactions length must be 0..65535"));
        }
        Ok(Self {
            transactions: transactions.clone(),
            leios_certificate,
            peras_certificate,
        })
    }
}
```

```rust
// rust/src/serialization/block/block_transactions.rs
use crate::*;

impl cbor_event::se::Serialize for BlockTransactions {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(self.0.len() as u64))?;
        for element in &self.0 {
            element.serialize(serializer)?;
        }
        Ok(serializer)
    }
}

impl Deserialize for BlockTransactions {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        let mut arr = Vec::new();
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            while match len {
                cbor_event::Len::Len(n) => arr.len() < n as usize,
                cbor_event::Len::Indefinite => true,
            } {
                if crate::serialization::utils::is_break_tag(raw, "BlockTransactions")? {
                    break;
                }
                arr.push(BlockTransaction::deserialize(raw)?);
            }
            if arr.len() > 65535 {
                return Err(DeserializeFailure::CustomError(String::from(
                    "BlockTransactions length must be 0..65535",
                ))
                .into());
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("BlockTransactions"))?;
        Ok(Self(arr))
    }
}
```

```rust
// rust/src/serialization/block/block_body.rs
use crate::*;

impl cbor_event::se::Serialize for BlockBody {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(3))?;
        self.transactions.serialize(serializer)?;
        match &self.leios_certificate {
            Some(x) => x.serialize(serializer),
            None => serializer.write_special(CBORSpecial::Null),
        }?;
        match &self.peras_certificate {
            Some(x) => x.serialize(serializer),
            None => serializer.write_special(CBORSpecial::Null),
        }?;
        Ok(serializer)
    }
}

impl Deserialize for BlockBody {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            let transactions =
                (|| -> Result<_, DeserializeError> { Ok(BlockTransactions::deserialize(raw)?) })()
                    .map_err(|e| e.annotate("transactions"))?;
            let leios_certificate = (|| -> Result<_, DeserializeError> {
                Ok(match raw.cbor_type()? != CBORType::Special {
                    true => Some(LeiosCertificate::deserialize(raw)?),
                    false => {
                        if raw.special()? != CBORSpecial::Null {
                            return Err(DeserializeFailure::ExpectedNull.into());
                        }
                        None
                    }
                })
            })()
            .map_err(|e| e.annotate("leios_certificate"))?;
            let peras_certificate = (|| -> Result<_, DeserializeError> {
                Ok(match raw.cbor_type()? != CBORType::Special {
                    true => Some(PerasCertificate::deserialize(raw)?),
                    false => {
                        if raw.special()? != CBORSpecial::Null {
                            return Err(DeserializeFailure::ExpectedNull.into());
                        }
                        None
                    }
                })
            })()
            .map_err(|e| e.annotate("peras_certificate"))?;
            match len {
                cbor_event::Len::Len(_) => {}
                cbor_event::Len::Indefinite => match raw.special()? {
                    CBORSpecial::Break => {}
                    _ => return Err(DeserializeFailure::EndingBreakMissing.into()),
                },
            }
            Ok(Self {
                transactions,
                leios_certificate,
                peras_certificate,
            })
        })()
        .map_err(|e| e.annotate("BlockBody"))
    }
}
```

Leave `Block` unchanged. Land `BlockTransaction`, `LeiosCertificate`, and `PerasCertificate` first.

---

## [ ] 1.2.1 block_transaction

CHANGES.md: [1.2.1 block_transaction](../CHANGES.md#121-block_transaction).

CDDL addition:

```
block_transaction =
  [transaction_body, transaction_witness_set, auxiliary_data/ nil, bool]
```

New in-block 4-tuple. Field order is body, witnesses, optional aux data, then producer `is_valid`. Defining `BlockTransaction` is a new type. Parent CHANGES.md [1. block](../CHANGES.md#1-block) is CHANGING and [2. transaction](../CHANGES.md#2-transaction) is REPLACING, so those parent edits stay out of this section. Existing `Transaction` stays unchanged.

Folder: `rust/src/protocol_types/block/`. New module `block_transaction`. New files:

- `rust/src/protocol_types/block/block_transaction.rs`
- `rust/src/serialization/block/block_transaction.rs`

Imports: `use crate::*;`. Relies on existing `TransactionBody`, `TransactionWitnessSet`, and `AuxiliaryData`. Later user: `BlockTransactions` / `BlockBody`. Nested body, witness, and aux encodings change in later CHANGES.md sections; this type still compiles against the current Conway structs.

```rust
// rust/src/protocol_types/block/block_transaction.rs
use crate::*;

#[wasm_bindgen]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct BlockTransaction {
    body: TransactionBody,
    witness_set: TransactionWitnessSet,
    auxiliary_data: Option<AuxiliaryData>,
    is_valid: bool,
}

impl_to_from!(BlockTransaction);

#[wasm_bindgen]
impl BlockTransaction {
    pub fn body(&self) -> TransactionBody {
        self.body.clone()
    }

    pub fn witness_set(&self) -> TransactionWitnessSet {
        self.witness_set.clone()
    }

    pub fn auxiliary_data(&self) -> Option<AuxiliaryData> {
        self.auxiliary_data.clone()
    }

    pub fn is_valid(&self) -> bool {
        self.is_valid
    }

    pub fn new(
        body: &TransactionBody,
        witness_set: &TransactionWitnessSet,
        auxiliary_data: Option<AuxiliaryData>,
        is_valid: bool,
    ) -> Self {
        Self {
            body: body.clone(),
            witness_set: witness_set.clone(),
            auxiliary_data,
            is_valid,
        }
    }
}
```

```rust
// rust/src/serialization/block/block_transaction.rs
use crate::*;

impl cbor_event::se::Serialize for BlockTransaction {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(4))?;
        self.body.serialize(serializer)?;
        self.witness_set.serialize(serializer)?;
        match &self.auxiliary_data {
            Some(x) => x.serialize(serializer),
            None => serializer.write_special(CBORSpecial::Null),
        }?;
        serializer.write_special(CBORSpecial::Bool(self.is_valid))?;
        Ok(serializer)
    }
}

impl Deserialize for BlockTransaction {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            let body =
                (|| -> Result<_, DeserializeError> { Ok(TransactionBody::deserialize(raw)?) })()
                    .map_err(|e| e.annotate("body"))?;
            let witness_set = (|| -> Result<_, DeserializeError> {
                Ok(TransactionWitnessSet::deserialize(raw)?)
            })()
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
            let is_valid = (|| -> Result<_, DeserializeError> { Ok(bool::deserialize(raw)?) })()
                .map_err(|e| e.annotate("is_valid"))?;
            match len {
                cbor_event::Len::Len(_) => {}
                cbor_event::Len::Indefinite => match raw.special()? {
                    CBORSpecial::Break => {}
                    _ => return Err(DeserializeFailure::EndingBreakMissing.into()),
                },
            }
            Ok(Self {
                body,
                witness_set,
                auxiliary_data,
                is_valid,
            })
        })()
        .map_err(|e| e.annotate("BlockTransaction"))
    }
}
```

Leave `Transaction` in `rust/src/lib.rs` unchanged.

---

## [ ] 1.2.2 leios_certificate

CHANGES.md: [1.2.2 leios_certificate](../CHANGES.md#122-leios_certificate).

CDDL addition:

```
leios_certificate =
  [ signers   : bytes .size (0 .. 8192)
  , signature : leios_signature
  ]
```

New 2-tuple: signer bitfield and aggregate BLS signature. `BlockBody` later stores this or `nil`.

Folder: `rust/src/protocol_types/block/`. New module `leios_certificate`. New files:

- `rust/src/protocol_types/block/leios_certificate.rs`
- `rust/src/serialization/block/leios_certificate.rs`

Imports: `use crate::*;`. Relies on added `LeiosSignature`. Later user: `BlockBody`.

```rust
// rust/src/protocol_types/block/leios_certificate.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct LeiosCertificate {
    signers: Vec<u8>,
    signature: LeiosSignature,
}

impl_to_from!(LeiosCertificate);

#[wasm_bindgen]
impl LeiosCertificate {
    pub fn signers(&self) -> Vec<u8> {
        self.signers.clone()
    }

    pub fn signature(&self) -> LeiosSignature {
        self.signature.clone()
    }

    pub fn new(signers: Vec<u8>, signature: &LeiosSignature) -> Result<Self, JsError> {
        if signers.len() > 8192 {
            return Err(JsError::from_str("signers length must be 0..8192"));
        }
        Ok(Self {
            signers,
            signature: signature.clone(),
        })
    }
}
```

```rust
// rust/src/serialization/block/leios_certificate.rs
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
            let _len = raw.array()?;
            let signers = (|| -> Result<_, DeserializeError> {
                let bytes = raw.bytes()?;
                if bytes.len() > 8192 {
                    return Err(DeserializeFailure::CustomError(String::from(
                        "signers length must be 0..8192",
                    ))
                    .into());
                }
                Ok(bytes)
            })()
            .map_err(|e| e.annotate("signers"))?;
            let signature =
                (|| -> Result<_, DeserializeError> { Ok(LeiosSignature::deserialize(raw)?) })()
                    .map_err(|e| e.annotate("signature"))?;
            Ok(Self { signers, signature })
        })()
        .map_err(|e| e.annotate("LeiosCertificate"))
    }
}
```

Land `LeiosSignature` first. Leave `Block` and `BlockBody` wiring of certificates until `BlockBody` exists; `BlockBody` itself is in this section.

---

## [ ] 1.2.2.1 leios_signature

CHANGES.md: [1.2.2.1 leios_signature](../CHANGES.md#1221-leios_signature).

CDDL addition: `leios_signature = bytes .size 48`.

New fixed-size byte string. Same library pattern as `KESSignature` (448 bytes).

Folder: `rust/src/protocol_types/block/`. New module `leios_signature`. New files:

- `rust/src/protocol_types/block/leios_signature.rs`
- `rust/src/serialization/block/leios_signature.rs`

Imports: `use crate::*;`. Relies on no other protocol type. Later user: `LeiosCertificate`.

```rust
// rust/src/protocol_types/block/leios_signature.rs
use crate::*;

#[wasm_bindgen]
#[derive(Debug, Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LeiosSignature(pub(crate) Vec<u8>);

#[wasm_bindgen]
impl LeiosSignature {
    pub fn to_bytes(&self) -> Vec<u8> {
        self.0.clone()
    }
}

impl LeiosSignature {
    pub const BYTE_COUNT: usize = 48;
}

from_bytes!(LeiosSignature, bytes, {
    match bytes.len() {
        Self::BYTE_COUNT => Ok(LeiosSignature(bytes)),
        other_len => {
            let cbor_error = cbor_event::Error::WrongLen(
                Self::BYTE_COUNT as u64,
                cbor_event::Len::Len(other_len as u64),
                "leios signature length",
            );
            Err(DeserializeError::new(
                "LeiosSignature",
                DeserializeFailure::CBOR(cbor_error),
            ))
        }
    }
});

impl serde::Serialize for LeiosSignature {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&hex::encode(self.to_bytes()))
    }
}

impl<'de> serde::de::Deserialize<'de> for LeiosSignature {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let s = <String as serde::de::Deserialize>::deserialize(deserializer)?;
        if let Ok(hex_bytes) = hex::decode(s.clone()) {
            if let Ok(sig) = LeiosSignature::from_bytes(hex_bytes) {
                return Ok(sig);
            }
        }
        Err(serde::de::Error::invalid_value(
            serde::de::Unexpected::Str(&s),
            &"hex bytes for LeiosSignature",
        ))
    }
}

impl JsonSchema for LeiosSignature {
    fn schema_name() -> String {
        String::from("LeiosSignature")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        String::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        String::is_referenceable()
    }
}
```

```rust
// rust/src/serialization/block/leios_signature.rs
use cbor_event::de::Deserializer;
use cbor_event::se::Serializer;
use crate::{DeserializeError, DeserializeFailure, LeiosSignature};
use crate::protocol_types::Deserialize;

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
```

---

## [ ] 1.2.3 peras_certificate

CHANGES.md: [1.2.3 peras_certificate](../CHANGES.md#123-peras_certificate).

CDDL addition: `peras_certificate = bytes`.

New opaque byte string. Serializers pass the bytes through.

Folder: `rust/src/protocol_types/block/`. New module `peras_certificate`. New files:

- `rust/src/protocol_types/block/peras_certificate.rs`
- `rust/src/serialization/block/peras_certificate.rs`

Imports: `use crate::*;`. Relies on no other protocol type. Later user: `BlockBody`.

```rust
// rust/src/protocol_types/block/peras_certificate.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct PerasCertificate(pub(crate) Vec<u8>);

to_from_bytes!(PerasCertificate);

#[wasm_bindgen]
impl PerasCertificate {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.0.clone()
    }
}
```

```rust
// rust/src/serialization/block/peras_certificate.rs
use crate::*;

impl cbor_event::se::Serialize for PerasCertificate {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_bytes(&self.0)
    }
}

impl Deserialize for PerasCertificate {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        Ok(Self(raw.bytes()?))
    }
}
```

---

## [ ] 1.3 eb_references

CHANGES.md: [1.3 eb_references](../CHANGES.md#13-eb_references).

CDDL addition:

```
eb_references = nonempty_omap_sized16<hash32, uint .size 4>
```

New ordered map from transaction hash to in-block transaction size. Entry order is significant. Duplicate hashes are forbidden. The map is non-empty and has at most 65535 entries. No other Dijkstra CDDL rule names this type. The header carries `eb_references_announcement`.

Folder: `rust/src/protocol_types/block/`. New module `eb_references`. New files:

- `rust/src/protocol_types/block/eb_references.rs`
- `rust/src/serialization/block/eb_references.rs`

Use `LinkedHashMap<TransactionHash, u32>`, same ordered-map style as `Withdrawals`. `TransactionHash` is existing `hash32`.

Imports: `use crate::*;` and `hashlink::LinkedHashMap`. Relies on existing `TransactionHash` and added `nonempty_omap_sized16` bounds. Later users: Leios fetch codecs. No existing protocol struct holds this map.

```rust
// rust/src/protocol_types/block/eb_references.rs
use crate::*;
use hashlink::LinkedHashMap;

#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EbReferences(LinkedHashMap<TransactionHash, u32>);

impl_to_from!(EbReferences);

#[wasm_bindgen]
impl EbReferences {
    pub fn new() -> Self {
        Self(LinkedHashMap::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn insert(&mut self, key: &TransactionHash, value: u32) -> Result<Option<u32>, JsError> {
        if self.0.len() >= 65535 && !self.0.contains_key(key) {
            return Err(JsError::from_str("eb_references length must be 1..65535"));
        }
        Ok(self.0.insert(key.clone(), value))
    }

    pub fn get(&self, key: &TransactionHash) -> Option<u32> {
        self.0.get(key).copied()
    }

    pub fn keys(&self) -> Vec<TransactionHash> {
        self.0.keys().cloned().collect()
    }
}

impl serde::Serialize for EbReferences {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let entries: Vec<_> = self.0.iter().collect();
        entries.serialize(serializer)
    }
}

impl<'de> serde::de::Deserialize<'de> for EbReferences {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let entries = <Vec<(TransactionHash, u32)> as serde::de::Deserialize>::deserialize(deserializer)?;
        let mut map = LinkedHashMap::new();
        for (k, v) in entries {
            if map.insert(k, v).is_some() {
                return Err(serde::de::Error::custom("duplicate eb_references key"));
            }
        }
        Ok(Self(map))
    }
}

impl JsonSchema for EbReferences {
    fn schema_name() -> String {
        String::from("EbReferences")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        Vec::<(TransactionHash, u32)>::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        Vec::<(TransactionHash, u32)>::is_referenceable()
    }
}
```

```rust
// rust/src/serialization/block/eb_references.rs
use crate::*;
use hashlink::LinkedHashMap;

impl cbor_event::se::Serialize for EbReferences {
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

impl Deserialize for EbReferences {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        let mut table = LinkedHashMap::new();
        (|| -> Result<_, DeserializeError> {
            let len = raw.map()?;
            while match len {
                cbor_event::Len::Len(n) => table.len() < n as usize,
                cbor_event::Len::Indefinite => true,
            } {
                if crate::serialization::utils::is_break_tag(raw, "EbReferences")? {
                    break;
                }
                let key = TransactionHash::deserialize(raw)?;
                let value = u32::deserialize(raw)?;
                if table.insert(key, value).is_some() {
                    return Err(DeserializeFailure::DuplicateKey(Key::Str(String::from(
                        "TransactionHash",
                    )))
                    .into());
                }
            }
            if table.is_empty() || table.len() > 65535 {
                return Err(DeserializeFailure::CustomError(String::from(
                    "eb_references length must be 1..65535",
                ))
                .into());
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("EbReferences"))?;
        Ok(Self(table))
    }
}
```

---

## [ ] 1.3.1 nonempty_omap_sized16

CHANGES.md: [1.3.1 nonempty_omap_sized16](../CHANGES.md#131-nonempty_omap_sized16).

CDDL addition:

```
nonempty_omap_sized16<a0, b0> = {1*65535 a0 => b0}
```

New generic container: non-empty ordered map, 1 to 65535 entries, unique keys, insertion order kept.

`wasm_bindgen` cannot export a generic struct. The library already realises generic CDDL containers as concrete collections (`Certificates` for `nonempty_oset<certificate>`). Realise this container as `EbReferences`, the only Dijkstra use.

No extra Rust type. The bounds live in `EbReferences::insert` and in `Deserialize for EbReferences` in [1.3](#--13-eb_references).

Imports: none beyond `EbReferences`. Relies on `EbReferences` as the concrete map. Later user: none besides `EbReferences`.

If a second concrete map appears later, extract a crate-private helper then. That extraction would edit `eb_references.rs`, which is a new file from this migration.

---

## [ ] 2.1 mempool_transaction

CHANGES.md: [2.1 mempool_transaction](../CHANGES.md#21-mempool_transaction).

CDDL addition:

```
mempool_transaction =
  [ transaction_body, transaction_witness_set, auxiliary_data/ nil
  ]
  / [transaction_body, transaction_witness_set, true, auxiliary_data/ nil]
```

New submitted-transaction encoding. Preferred form is the 3-tuple with aux data last. The legacy 4-tuple may still appear, and only with `true` in Conway field order. Defining `MempoolTransaction` is a new type. Parent CHANGES.md [2. transaction](../CHANGES.md#2-transaction) is REPLACING, so replacing existing `Transaction` stays out of this section.

Folder: `rust/src/protocol_types/`. New module `mempool_transaction`. New files:

- `rust/src/protocol_types/mempool_transaction.rs`
- `rust/src/serialization/mempool_transaction.rs`

Imports: `use crate::*;`. Relies on existing `TransactionBody`, `TransactionWitnessSet`, and `AuxiliaryData`. Later user: submit path and builders, after `Transaction` is replaced. Nested body and witness changes land later; this type still compiles against current structs.

```rust
// rust/src/protocol_types/mempool_transaction.rs
use crate::*;

#[wasm_bindgen]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct MempoolTransaction {
    body: TransactionBody,
    witness_set: TransactionWitnessSet,
    auxiliary_data: Option<AuxiliaryData>,
}

impl_to_from!(MempoolTransaction);

#[wasm_bindgen]
impl MempoolTransaction {
    pub fn body(&self) -> TransactionBody {
        self.body.clone()
    }

    pub fn witness_set(&self) -> TransactionWitnessSet {
        self.witness_set.clone()
    }

    pub fn auxiliary_data(&self) -> Option<AuxiliaryData> {
        self.auxiliary_data.clone()
    }

    pub fn new(
        body: &TransactionBody,
        witness_set: &TransactionWitnessSet,
        auxiliary_data: Option<AuxiliaryData>,
    ) -> Self {
        Self {
            body: body.clone(),
            witness_set: witness_set.clone(),
            auxiliary_data,
        }
    }
}
```

```rust
// rust/src/serialization/mempool_transaction.rs
use crate::*;

impl cbor_event::se::Serialize for MempoolTransaction {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(3))?;
        self.body.serialize(serializer)?;
        self.witness_set.serialize(serializer)?;
        match &self.auxiliary_data {
            Some(x) => x.serialize(serializer),
            None => serializer.write_special(CBORSpecial::Null),
        }?;
        Ok(serializer)
    }
}

impl Deserialize for MempoolTransaction {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            let body =
                (|| -> Result<_, DeserializeError> { Ok(TransactionBody::deserialize(raw)?) })()
                    .map_err(|e| e.annotate("body"))?;
            let witness_set = (|| -> Result<_, DeserializeError> {
                Ok(TransactionWitnessSet::deserialize(raw)?)
            })()
            .map_err(|e| e.annotate("witness_set"))?;
            let auxiliary_data = if raw.cbor_type()? == CBORType::Special {
                match raw.special()? {
                    CBORSpecial::Bool(true) => match raw.cbor_type()? != CBORType::Special {
                        true => Some(AuxiliaryData::deserialize(raw)?),
                        false => {
                            if raw.special()? != CBORSpecial::Null {
                                return Err(DeserializeFailure::ExpectedNull.into());
                            }
                            None
                        }
                    },
                    CBORSpecial::Bool(false) => {
                        return Err(DeserializeFailure::CustomError(String::from(
                            "mempool_transaction legacy is_valid may only be true",
                        ))
                        .into());
                    }
                    CBORSpecial::Null => None,
                    _ => {
                        return Err(DeserializeFailure::CustomError(String::from(
                            "expected auxiliary_data, nil, or legacy true",
                        ))
                        .into());
                    }
                }
            } else {
                Some(AuxiliaryData::deserialize(raw)?)
            };
            match len {
                cbor_event::Len::Len(_) => {}
                cbor_event::Len::Indefinite => match raw.special()? {
                    CBORSpecial::Break => {}
                    _ => return Err(DeserializeFailure::EndingBreakMissing.into()),
                },
            }
            Ok(Self {
                body,
                witness_set,
                auxiliary_data,
            })
        })()
        .map_err(|e| e.annotate("MempoolTransaction"))
    }
}
```

Leave `Transaction` unchanged.

---

## [ ] 2.2.2.3.1.1 bls_key

CHANGES.md: [2.2.2.3.1.1 bls_key](../CHANGES.md#222311-bls_key).

CDDL addition:

```
bls_key = [bls_pubkey : bytes .size 192, bls_possession_proof : bytes .size 96]
```

New 2-tuple of fixed-size byte strings. This repo CDDL uses 192-byte pubkey and 96-byte proof. Defining `BlsKey` is a new type. Parent CHANGES.md [2.2.2.3.1 pool_params](../CHANGES.md#22231-pool_params) is EXPANDING, so inserting the optional field into `PoolParams` stays out of this section.

Folder: `rust/src/protocol_types/certificates/`. New module `bls_key`. New files:

- `rust/src/protocol_types/certificates/bls_key.rs`
- `rust/src/serialization/certificates/bls_key.rs`

Imports: `use crate::*;`. Relies on no other protocol type. Later user: Dijkstra `PoolParams`.

```rust
// rust/src/protocol_types/certificates/bls_key.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct BlsKey {
    bls_pubkey: Vec<u8>,
    bls_possession_proof: Vec<u8>,
}

impl_to_from!(BlsKey);

impl BlsKey {
    pub const PUBKEY_LEN: usize = 192;
    pub const PROOF_LEN: usize = 96;
}

#[wasm_bindgen]
impl BlsKey {
    pub fn bls_pubkey(&self) -> Vec<u8> {
        self.bls_pubkey.clone()
    }

    pub fn bls_possession_proof(&self) -> Vec<u8> {
        self.bls_possession_proof.clone()
    }

    pub fn new(bls_pubkey: Vec<u8>, bls_possession_proof: Vec<u8>) -> Result<Self, JsError> {
        if bls_pubkey.len() != Self::PUBKEY_LEN {
            return Err(JsError::from_str(&format!(
                "bls_pubkey len must be {} - found {}",
                Self::PUBKEY_LEN,
                bls_pubkey.len()
            )));
        }
        if bls_possession_proof.len() != Self::PROOF_LEN {
            return Err(JsError::from_str(&format!(
                "bls_possession_proof len must be {} - found {}",
                Self::PROOF_LEN,
                bls_possession_proof.len()
            )));
        }
        Ok(Self {
            bls_pubkey,
            bls_possession_proof,
        })
    }
}
```

```rust
// rust/src/serialization/certificates/bls_key.rs
use crate::*;

impl cbor_event::se::Serialize for BlsKey {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(2))?;
        serializer.write_bytes(&self.bls_pubkey)?;
        serializer.write_bytes(&self.bls_possession_proof)?;
        Ok(serializer)
    }
}

impl Deserialize for BlsKey {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let _len = raw.array()?;
            let bls_pubkey = (|| -> Result<_, DeserializeError> {
                let bytes = raw.bytes()?;
                if bytes.len() != BlsKey::PUBKEY_LEN {
                    return Err(DeserializeFailure::CBOR(cbor_event::Error::WrongLen(
                        BlsKey::PUBKEY_LEN as u64,
                        cbor_event::Len::Len(bytes.len() as u64),
                        "bls pubkey length",
                    ))
                    .into());
                }
                Ok(bytes)
            })()
            .map_err(|e| e.annotate("bls_pubkey"))?;
            let bls_possession_proof = (|| -> Result<_, DeserializeError> {
                let bytes = raw.bytes()?;
                if bytes.len() != BlsKey::PROOF_LEN {
                    return Err(DeserializeFailure::CBOR(cbor_event::Error::WrongLen(
                        BlsKey::PROOF_LEN as u64,
                        cbor_event::Len::Len(bytes.len() as u64),
                        "bls possession proof length",
                    ))
                    .into());
                }
                Ok(bytes)
            })()
            .map_err(|e| e.annotate("bls_possession_proof"))?;
            Ok(Self {
                bls_pubkey,
                bls_possession_proof,
            })
        })()
        .map_err(|e| e.annotate("BlsKey"))
    }
}
```

Leave `PoolParams` in `rust/src/protocol_types/certificates/pool_registration.rs` unchanged.

---

## [ ] 2.2.4 required_top_level_guards

CHANGES.md: [2.2.4 required_top_level_guards](../CHANGES.md#224-required_top_level_guards).

CDDL addition: `required_top_level_guards = {+ credential => plutus_data/ nil}`.

New non-empty map from credential to optional Plutus data. Defining the map leaves body key 24 on `TransactionBody` as later work. CHANGES.md [2.2](../CHANGES.md#22-transaction_body) is CHANGING and EXPANDING, so that parent edit stays out of this section.

Folder: `rust/src/protocol_types/`. New module `required_top_level_guards`. New files:

- `rust/src/protocol_types/required_top_level_guards.rs`
- `rust/src/serialization/required_top_level_guards.rs`

Use `LinkedHashMap<Credential, Option<PlutusData>>`. `Credential` already derives `Hash`.

Imports: `use crate::*;` and `hashlink::LinkedHashMap`. Relies on existing `Credential` and `PlutusData`. Later users: Dijkstra `TransactionBody` key 24, and later `SubTransactionBody` key 24 after nested-tx types land.

```rust
// rust/src/protocol_types/required_top_level_guards.rs
use crate::*;
use hashlink::LinkedHashMap;

#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RequiredTopLevelGuards(LinkedHashMap<Credential, Option<PlutusData>>);

impl_to_from!(RequiredTopLevelGuards);

impl NoneOrEmpty for RequiredTopLevelGuards {
    fn is_none_or_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[wasm_bindgen]
impl RequiredTopLevelGuards {
    pub fn new() -> Self {
        Self(LinkedHashMap::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn insert(
        &mut self,
        key: &Credential,
        value: Option<PlutusData>,
    ) -> Option<Option<PlutusData>> {
        self.0.insert(key.clone(), value)
    }

    pub fn get(&self, key: &Credential) -> Option<Option<PlutusData>> {
        self.0.get(key).cloned()
    }
}
```

```rust
// rust/src/serialization/required_top_level_guards.rs
use crate::*;
use hashlink::LinkedHashMap;

impl cbor_event::se::Serialize for RequiredTopLevelGuards {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_map(cbor_event::Len::Len(self.0.len() as u64))?;
        for (key, value) in &self.0 {
            key.serialize(serializer)?;
            match value {
                Some(data) => data.serialize(serializer)?,
                None => serializer.write_special(CBORSpecial::Null)?,
            };
        }
        Ok(serializer)
    }
}

impl Deserialize for RequiredTopLevelGuards {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        let mut table = LinkedHashMap::new();
        (|| -> Result<_, DeserializeError> {
            let len = raw.map()?;
            while match len {
                cbor_event::Len::Len(n) => table.len() < n as usize,
                cbor_event::Len::Indefinite => true,
            } {
                if crate::serialization::utils::is_break_tag(raw, "RequiredTopLevelGuards")? {
                    break;
                }
                let key = Credential::deserialize(raw)?;
                let value = match raw.cbor_type()? != CBORType::Special {
                    true => Some(PlutusData::deserialize(raw)?),
                    false => {
                        if raw.special()? != CBORSpecial::Null {
                            return Err(DeserializeFailure::ExpectedNull.into());
                        }
                        None
                    }
                };
                if table.insert(key, value).is_some() {
                    return Err(DeserializeFailure::DuplicateKey(Key::Str(String::from(
                        "Credential",
                    )))
                    .into());
                }
            }
            if table.is_empty() {
                return Err(DeserializeFailure::CustomError(String::from(
                    "required_top_level_guards must be nonempty",
                ))
                .into());
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("RequiredTopLevelGuards"))?;
        Ok(Self(table))
    }
}
```

`Credential` needs a CBOR codec; it already has one at `rust/src/serialization/credential.rs`.

---

## [ ] 2.2.5 direct_deposits

CHANGES.md: [2.2.5 direct_deposits](../CHANGES.md#225-direct_deposits).

CDDL addition: `direct_deposits = {+ reward_account => coin}`. Same map shape as `withdrawals`.

New non-empty map. Defining it is a new type. Parent CHANGES.md [2.2 transaction_body](../CHANGES.md#22-transaction_body) is CHANGING and EXPANDING, so adding body key 25 stays out of this section.

Folder: `rust/src/protocol_types/`. New module `direct_deposits`. New files:

- `rust/src/protocol_types/direct_deposits.rs`
- `rust/src/serialization/direct_deposits.rs`

Copy `Withdrawals` from `rust/src/lib.rs` and `Deserialize for Withdrawals` from `rust/src/serialization/general.rs`. After decode, reject an empty map.

Imports: `use crate::*;` and `hashlink::LinkedHashMap`. Relies on existing `RewardAddress` and `Coin`. Later users: Dijkstra `TransactionBody` key 25, and later `SubTransactionBody` key 25 after nested-tx types land.

```rust
// rust/src/protocol_types/direct_deposits.rs
use crate::*;
use hashlink::LinkedHashMap;

#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct DirectDeposits(LinkedHashMap<RewardAddress, Coin>);

impl_to_from!(DirectDeposits);

impl NoneOrEmpty for DirectDeposits {
    fn is_none_or_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[wasm_bindgen]
impl DirectDeposits {
    pub fn new() -> Self {
        Self(LinkedHashMap::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn insert(&mut self, key: &RewardAddress, value: &Coin) -> Option<Coin> {
        self.0.insert(key.clone(), value.clone())
    }

    pub fn get(&self, key: &RewardAddress) -> Option<Coin> {
        self.0.get(key).map(|v| v.clone())
    }

    pub fn keys(&self) -> RewardAddresses {
        RewardAddresses(
            self.0
                .iter()
                .map(|(k, _v)| k.clone())
                .collect::<Vec<RewardAddress>>(),
        )
    }
}
```

```rust
// rust/src/serialization/direct_deposits.rs
use crate::*;
use hashlink::LinkedHashMap;

impl cbor_event::se::Serialize for DirectDeposits {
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

impl Deserialize for DirectDeposits {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        let mut table = LinkedHashMap::new();
        (|| -> Result<_, DeserializeError> {
            let len = raw.map()?;
            while match len {
                cbor_event::Len::Len(n) => table.len() < n as usize,
                cbor_event::Len::Indefinite => true,
            } {
                if crate::serialization::utils::is_break_tag(raw, "DirectDeposits")? {
                    break;
                }
                let key = RewardAddress::deserialize(raw)?;
                let value = Coin::deserialize(raw)?;
                if table.insert(key.clone(), value).is_some() {
                    return Err(DeserializeFailure::DuplicateKey(Key::Str(String::from(
                        "RewardAddress",
                    )))
                    .into());
                }
            }
            if table.is_empty() {
                return Err(DeserializeFailure::CustomError(String::from(
                    "direct_deposits must be nonempty",
                ))
                .into());
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("DirectDeposits"))?;
        Ok(Self(table))
    }
}
```

Copy the `serde` impls from `Withdrawals` as well.

---

## [ ] 2.2.6 account_balance_intervals

CHANGES.md: [2.2.6 account_balance_intervals](../CHANGES.md#226-account_balance_intervals).

CDDL addition: `account_balance_intervals = {+ reward_account => account_balance_interval}`.

New non-empty map. Defining it is a new type. Parent CHANGES.md [2.2 transaction_body](../CHANGES.md#22-transaction_body) is CHANGING and EXPANDING, so adding body key 26 stays out of this section.

Folder: `rust/src/protocol_types/`. New module `account_balance_intervals`. New files:

- `rust/src/protocol_types/account_balance_intervals.rs`
- `rust/src/serialization/account_balance_intervals.rs`

Same collection style as `DirectDeposits`, with values of type `AccountBalanceInterval`.

Imports: `use crate::*;` and `hashlink::LinkedHashMap`. Relies on existing `RewardAddress` and added `AccountBalanceInterval`. Later users: Dijkstra `TransactionBody` keys 26 and 27, `StartingAccountBalanceIntervals`, and later `SubTransactionBody` key 26 after nested-tx types land.

```rust
// rust/src/protocol_types/account_balance_intervals.rs
use crate::*;
use hashlink::LinkedHashMap;

#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AccountBalanceIntervals(LinkedHashMap<RewardAddress, AccountBalanceInterval>);

impl_to_from!(AccountBalanceIntervals);

impl NoneOrEmpty for AccountBalanceIntervals {
    fn is_none_or_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[wasm_bindgen]
impl AccountBalanceIntervals {
    pub fn new() -> Self {
        Self(LinkedHashMap::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn insert(
        &mut self,
        key: &RewardAddress,
        value: &AccountBalanceInterval,
    ) -> Option<AccountBalanceInterval> {
        self.0.insert(key.clone(), value.clone())
    }

    pub fn get(&self, key: &RewardAddress) -> Option<AccountBalanceInterval> {
        self.0.get(key).cloned()
    }

    pub fn keys(&self) -> RewardAddresses {
        RewardAddresses(
            self.0
                .iter()
                .map(|(k, _v)| k.clone())
                .collect::<Vec<RewardAddress>>(),
        )
    }
}
```

```rust
// rust/src/serialization/account_balance_intervals.rs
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
                cbor_event::Len::Len(n) => table.len() < n as usize,
                cbor_event::Len::Indefinite => true,
            } {
                if crate::serialization::utils::is_break_tag(raw, "AccountBalanceIntervals")? {
                    break;
                }
                let key = RewardAddress::deserialize(raw)?;
                let value = AccountBalanceInterval::deserialize(raw)?;
                if table.insert(key, value).is_some() {
                    return Err(DeserializeFailure::DuplicateKey(Key::Str(String::from(
                        "RewardAddress",
                    )))
                    .into());
                }
            }
            if table.is_empty() {
                return Err(DeserializeFailure::CustomError(String::from(
                    "account_balance_intervals must be nonempty",
                ))
                .into());
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("AccountBalanceIntervals"))?;
        Ok(Self(table))
    }
}
```

Land `AccountBalanceInterval` first.

---

## [ ] 2.2.6.1 account_balance_interval

CHANGES.md: [2.2.6.1 account_balance_interval](../CHANGES.md#2261-account_balance_interval).

CDDL addition:

```
account_balance_interval =
  [inclusive_lower_bound : coin, exclusive_upper_bound : coin/ nil]
  / [inclusive_lower_bound : coin/ nil, exclusive_upper_bound : coin]
  / coin
```

New union: a bare exact `coin`, or a half-open range. A bare `coin` stays distinct from `[n, n+1)`.

Folder: `rust/src/protocol_types/`. New module `account_balance_interval`. New files:

- `rust/src/protocol_types/account_balance_interval.rs`
- `rust/src/serialization/account_balance_interval.rs`

Follow `NativeScript`: inner enum plus wasm wrapper. `wasm_bindgen` cannot export an enum with `Coin` payloads.

Imports: `use crate::*;`. Relies on existing `Coin`. Later user: `AccountBalanceIntervals`.

```rust
// rust/src/protocol_types/account_balance_interval.rs
use crate::*;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub(crate) enum AccountBalanceIntervalEnum {
    Exact(Coin),
    Range {
        inclusive_lower_bound: Option<Coin>,
        exclusive_upper_bound: Option<Coin>,
    },
}

#[wasm_bindgen]
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct AccountBalanceInterval(pub(crate) AccountBalanceIntervalEnum);

impl_to_from!(AccountBalanceInterval);

#[wasm_bindgen]
impl AccountBalanceInterval {
    pub fn new_exact(coin: &Coin) -> Self {
        Self(AccountBalanceIntervalEnum::Exact(coin.clone()))
    }

    pub fn new_range(
        inclusive_lower_bound: Option<Coin>,
        exclusive_upper_bound: Option<Coin>,
    ) -> Result<Self, JsError> {
        if inclusive_lower_bound.is_none() && exclusive_upper_bound.is_none() {
            return Err(JsError::from_str(
                "account_balance_interval range needs at least one bound",
            ));
        }
        Ok(Self(AccountBalanceIntervalEnum::Range {
            inclusive_lower_bound,
            exclusive_upper_bound,
        }))
    }

    pub fn as_exact(&self) -> Option<Coin> {
        match &self.0 {
            AccountBalanceIntervalEnum::Exact(c) => Some(c.clone()),
            _ => None,
        }
    }
}
```

```rust
// rust/src/serialization/account_balance_interval.rs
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
                    let _len = raw.array()?;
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
                    if inclusive_lower_bound.is_none() && exclusive_upper_bound.is_none() {
                        return Err(DeserializeFailure::CustomError(String::from(
                            "account_balance_interval range needs at least one bound",
                        ))
                        .into());
                    }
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
```

---

## [ ] 2.2.7 starting_account_balance_intervals

CHANGES.md: [2.2.7 starting_account_balance_intervals](../CHANGES.md#227-starting_account_balance_intervals).

CDDL addition:

```
starting_account_balance_intervals =
  {+ reward_account => account_balance_interval}
```

Same map type as `account_balance_intervals`. Top-level body only. Defining the alias is a new name for that map. Parent CHANGES.md [2.2 transaction_body](../CHANGES.md#22-transaction_body) is CHANGING and EXPANDING, so adding body key 27 stays out of this section.

No new collection logic. Add this alias at the end of `rust/src/protocol_types/account_balance_intervals.rs`:

```rust
pub type StartingAccountBalanceIntervals = AccountBalanceIntervals;
```

Re-export happens through `account_balance_intervals`.

Imports: none beyond `AccountBalanceIntervals`. Relies on added `AccountBalanceIntervals`. Later user: Dijkstra `TransactionBody` key 27. CHANGES.md [2.2](../CHANGES.md#22-transaction_body) is CHANGING and EXPANDING, so that parent edit stays out of this section.

---

## [ ] 2.2.8.1.2 positive_word32

CHANGES.md: [2.2.8.1.2 positive_word32](../CHANGES.md#22812-positive_word32).

CDDL addition: `positive_word32 = 1 .. max_word32`.

New constrained integer. Defining it is a new type. Parent CHANGES.md [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) is EXPANDING, so adding key 36 stays out of this section.

Folder: `rust/src/protocol_types/numeric/`. New module `positive_word32`. New files:

- `rust/src/protocol_types/numeric/positive_word32.rs`
- `rust/src/serialization/numeric/positive_word32.rs`

Imports: `use crate::*;`. Relies on added `MAX_WORD32`. Later user: Dijkstra `ProtocolParamUpdate` key 36.

```rust
// rust/src/protocol_types/numeric/positive_word32.rs
use crate::*;

#[wasm_bindgen]
#[derive(
    Clone,
    Copy,
    Debug,
    Hash,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    serde::Serialize,
    serde::Deserialize,
    JsonSchema,
)]
pub struct PositiveWord32(u32);

impl_to_from!(PositiveWord32);

#[wasm_bindgen]
impl PositiveWord32 {
    pub fn new(value: u32) -> Result<Self, JsError> {
        if value == 0 || value > MAX_WORD32 {
            return Err(JsError::from_str("positive_word32 must be 1 .. max_word32"));
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}
```

```rust
// rust/src/serialization/numeric/positive_word32.rs
use crate::*;

impl cbor_event::se::Serialize for PositiveWord32 {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        self.0.serialize(serializer)
    }
}

impl Deserialize for PositiveWord32 {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        let value = u32::deserialize(raw)?;
        if value == 0 {
            return Err(DeserializeError::new(
                "PositiveWord32",
                DeserializeFailure::CustomError(String::from(
                    "positive_word32 must be 1 .. max_word32",
                )),
            ));
        }
        Ok(PositiveWord32(value))
    }
}
```

Land `MAX_WORD32` first. Leave `ProtocolParamUpdate` unchanged.

---

## [ ] 2.2.8.1.3 max_word32

CHANGES.md: [2.2.8.1.3 max_word32](../CHANGES.md#22813-max_word32).

CDDL addition: `max_word32 = 4294967295`.

New named constant. The library already uses `u32` for `uint .size 4`. This constant names the CDDL bound. Parent CHANGES.md [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) is EXPANDING, so using the constant on that map stays out of this section.

Folder: `rust/src/protocol_types/numeric/`. New module `max_word32`. New file `rust/src/protocol_types/numeric/max_word32.rs`. No codec file.

```rust
// rust/src/protocol_types/numeric/max_word32.rs
pub const MAX_WORD32: u32 = 4294967295;
```

Imports: none. Relies on no other type. Later user: `PositiveWord32`.

---

## [ ] 2.2.8.1.4 positive_interval

CHANGES.md: [2.2.8.1.4 positive_interval](../CHANGES.md#22814-positive_interval).

CDDL addition: `positive_interval = #6.30([positive_int, positive_int])`.

New tag-30 rational whose numerator and denominator are both at least 1. Conway CDDL already has `nonnegative_interval = #6.30([uint, positive_int])`. The library encodes both `unit_interval` and `nonnegative_interval` as `UnitInterval`, which allows a zero numerator. `PositiveInterval` is a new type with both parts positive.

Defining it is a new type. Parent CHANGES.md [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) is EXPANDING, so adding keys 37 and 50 stays out of this section.

Folder: `rust/src/protocol_types/numeric/`. New module `positive_interval`. New files:

- `rust/src/protocol_types/numeric/positive_interval.rs`
- `rust/src/serialization/numeric/positive_interval.rs`

Imports: `use crate::*;`. Relies on existing `BigNum`. Later user: Dijkstra `ProtocolParamUpdate` keys 37 and 50.

```rust
// rust/src/protocol_types/numeric/positive_interval.rs
use crate::*;

#[wasm_bindgen]
#[derive(
    Clone,
    Debug,
    Hash,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    serde::Serialize,
    serde::Deserialize,
    JsonSchema,
)]
pub struct PositiveInterval {
    numerator: BigNum,
    denominator: BigNum,
}

impl_to_from!(PositiveInterval);

#[wasm_bindgen]
impl PositiveInterval {
    pub fn numerator(&self) -> BigNum {
        self.numerator.clone()
    }

    pub fn denominator(&self) -> BigNum {
        self.denominator.clone()
    }

    pub fn new(numerator: &BigNum, denominator: &BigNum) -> Result<Self, JsError> {
        if numerator.is_zero() || denominator.is_zero() {
            return Err(JsError::from_str(
                "positive_interval requires positive numerator and denominator",
            ));
        }
        Ok(Self {
            numerator: numerator.clone(),
            denominator: denominator.clone(),
        })
    }
}
```

```rust
// rust/src/serialization/numeric/positive_interval.rs
use crate::*;

impl cbor_event::se::Serialize for PositiveInterval {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_tag(30u64)?;
        serializer.write_array(cbor_event::Len::Len(2))?;
        self.numerator.serialize(serializer)?;
        self.denominator.serialize(serializer)?;
        Ok(serializer)
    }
}

impl Deserialize for PositiveInterval {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let tag = raw.tag()?;
            if tag != 30 {
                return Err(DeserializeError::new(
                    "PositiveInterval",
                    DeserializeFailure::TagMismatch {
                        found: tag,
                        expected: 30,
                    },
                ));
            }
            let _len = raw.array()?;
            let numerator = BigNum::deserialize(raw)?;
            let denominator = BigNum::deserialize(raw)?;
            if numerator.is_zero() || denominator.is_zero() {
                return Err(DeserializeFailure::CustomError(String::from(
                    "positive_interval requires positive numerator and denominator",
                ))
                .into());
            }
            Ok(PositiveInterval {
                numerator,
                denominator,
            })
        })()
        .map_err(|e| e.annotate("PositiveInterval"))
    }
}
```

Leave `UnitInterval` unchanged.

---

## [ ] 2.2.8.1.5 max_pledge_leverage

CHANGES.md: [2.2.8.1.5 max_pledge_leverage](../CHANGES.md#22815-max_pledge_leverage).

CDDL addition: `max_pledge_leverage = nonnegative_interval/ nil`.

New union: a tag-30 rational or `nil`. The library already uses `UnitInterval` for `nonnegative_interval`. Defining this wrapper is a new type. Parent CHANGES.md [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) is EXPANDING, so adding key 38 stays out of this section.

Folder: `rust/src/protocol_types/numeric/`. New module `max_pledge_leverage`. New files:

- `rust/src/protocol_types/numeric/max_pledge_leverage.rs`
- `rust/src/serialization/numeric/max_pledge_leverage.rs`

Represent `nil` as `None` inside the wrapper so wasm can export the type.

Imports: `use crate::*;`. Relies on existing `UnitInterval`. Later user: Dijkstra `ProtocolParamUpdate` key 38.

```rust
// rust/src/protocol_types/numeric/max_pledge_leverage.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct MaxPledgeLeverage {
    value: Option<UnitInterval>,
}

impl_to_from!(MaxPledgeLeverage);

#[wasm_bindgen]
impl MaxPledgeLeverage {
    pub fn new_capped(value: &UnitInterval) -> Self {
        Self {
            value: Some(value.clone()),
        }
    }

    pub fn new_uncapped() -> Self {
        Self { value: None }
    }

    pub fn value(&self) -> Option<UnitInterval> {
        self.value.clone()
    }
}
```

```rust
// rust/src/serialization/numeric/max_pledge_leverage.rs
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
```

When key 38 is added later, `Option<MaxPledgeLeverage>` can distinguish omit from `nil`. That later edit touches `ProtocolParamUpdate`.

---

## [ ] 2.2.8.1.6 slot_interval

CHANGES.md: [2.2.8.1.6 slot_interval](../CHANGES.md#22816-slot_interval).

CDDL addition: `slot_interval = uint .size 4`. Same encoding as `epoch_interval`.

The library already maps `epoch_interval` to `Epoch = u32` in `rust/src/lib.rs`. Add a matching alias. Parent CHANGES.md [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) is EXPANDING, so adding key 49 stays out of this section.

Folder: `rust/src/protocol_types/numeric/`. New module `slot_interval`. New file `rust/src/protocol_types/numeric/slot_interval.rs`. No codec file: `u32` already has a codec.

```rust
// rust/src/protocol_types/numeric/slot_interval.rs
pub type SlotInterval = u32;
```

Imports: none. Relies on no other type. Later user: Dijkstra `ProtocolParamUpdate` key 49.

---

## [ ] 2.5.1.1 script_require_guard

CHANGES.md: [2.5.1.1 script_require_guard](../CHANGES.md#2511-script_require_guard).

CDDL addition: `script_require_guard = (6, credential)`.

New native-script constructor payload. Defining `ScriptRequireGuard` is a new struct, same pattern as existing `ScriptPubkey`. Parent CHANGES.md [2.5.1 native_script](../CHANGES.md#251-native_script) is EXPANDING, so adding the variant to `NativeScriptEnum` and `NativeScript` stays out of this section.

Folder: `rust/src/protocol_types/`. New module `script_require_guard`, beside existing `native_script.rs`. New files:

- `rust/src/protocol_types/script_require_guard.rs`
- `rust/src/serialization/script_require_guard.rs`

Follow `ScriptPubkey` in `rust/src/protocol_types/native_script.rs`.

Imports: `use crate::*;`. Relies on existing `Credential`. Later user: Dijkstra `NativeScript`.

```rust
// rust/src/protocol_types/script_require_guard.rs
use crate::*;

#[wasm_bindgen]
#[derive(
    Clone, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize, JsonSchema,
)]
pub struct ScriptRequireGuard {
    pub(crate) credential: Credential,
}

impl_to_from!(ScriptRequireGuard);

#[wasm_bindgen]
impl ScriptRequireGuard {
    pub fn credential(&self) -> Credential {
        self.credential.clone()
    }

    pub fn new(credential: &Credential) -> Self {
        Self {
            credential: credential.clone(),
        }
    }
}
```

```rust
// rust/src/serialization/script_require_guard.rs
use crate::*;

impl cbor_event::se::Serialize for ScriptRequireGuard {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(2))?;
        self.serialize_as_embedded_group(serializer)
    }
}

impl SerializeEmbeddedGroup for ScriptRequireGuard {
    fn serialize_as_embedded_group<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_unsigned_integer(6u64)?;
        self.credential.serialize(serializer)?;
        Ok(serializer)
    }
}

impl Deserialize for ScriptRequireGuard {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            let ret = Self::deserialize_as_embedded_group(raw, len);
            match len {
                cbor_event::Len::Len(_) => {}
                cbor_event::Len::Indefinite => match raw.special()? {
                    CBORSpecial::Break => {}
                    _ => return Err(DeserializeFailure::EndingBreakMissing.into()),
                },
            }
            ret
        })()
        .map_err(|e| e.annotate("ScriptRequireGuard"))
    }
}

impl DeserializeEmbeddedGroup for ScriptRequireGuard {
    fn deserialize_as_embedded_group<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
        _: cbor_event::Len,
    ) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let index_0_value = raw.unsigned_integer()?;
            if index_0_value != 6 {
                return Err(DeserializeFailure::FixedValueMismatch {
                    found: Key::Uint(index_0_value),
                    expected: Key::Uint(6),
                }
                .into());
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("index_0"))?;
        let credential =
            (|| -> Result<_, DeserializeError> { Ok(Credential::deserialize(raw)?) })()
                .map_err(|e| e.annotate("credential"))?;
        Ok(ScriptRequireGuard { credential })
    }
}
```

Leave `NativeScript` unchanged.

---

## [ ] 2.5.2 plutus_v4_script

CHANGES.md: [2.5.2 plutus_v4_script](../CHANGES.md#252-plutus_v4_script).

CDDL addition: `plutus_v4_script = bytes`. Hash with tag `"\x04"`. Conway CDDL already listed that hash tag. The Conway library has no V4 type.

CDDL names a new byte type, same pattern as Conway `plutus_v3_script = bytes`. Defining `PlutusV4Script` is a new type. Parent CHANGES.md [2.5 script](../CHANGES.md#25-script) is EXPANDING, and [2.6 language](../CHANGES.md#26-language) is EXPANDING. Adding `PlutusV4` to `LanguageKind`, `new_v4` to `PlutusScript`, or `PlutusScriptV4` to `ScriptHashNamespace` edits existing entities, so those parent edits stay out of this section.

Folder: `rust/src/protocol_types/plutus/`. New module `plutus_v4_script`. New files:

- `rust/src/protocol_types/plutus/plutus_v4_script.rs`
- `rust/src/serialization/plutus/plutus_v4_script.rs`

Imports: `use crate::*;`. Relies on existing `ScriptHash` and `blake2b224`. Hash uses the literal tag `4` so `ScriptHashNamespace` stays unchanged. Later users: Dijkstra `script` arm 4, witness-set key 8, and `auxiliary_data_map` key 5. Those wirings edit existing types and stay out of this section.

```rust
// rust/src/protocol_types/plutus/plutus_v4_script.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PlutusV4Script {
    pub(crate) bytes: Vec<u8>,
}

to_from_bytes!(PlutusV4Script);

#[wasm_bindgen]
impl PlutusV4Script {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.bytes.clone()
    }

    pub fn hash(&self) -> ScriptHash {
        let mut bytes = Vec::with_capacity(self.bytes.len() + 1);
        bytes.push(4u8);
        bytes.extend_from_slice(&self.bytes);
        ScriptHash::from(blake2b224(bytes.as_ref()))
    }
}

#[derive(serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(rename = "PlutusV4Script")]
struct PlutusV4ScriptJson {
    bytes: String,
}

impl serde::Serialize for PlutusV4Script {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        PlutusV4ScriptJson {
            bytes: hex::encode(&self.bytes),
        }
        .serialize(serializer)
    }
}

impl<'de> serde::de::Deserialize<'de> for PlutusV4Script {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let PlutusV4ScriptJson { bytes } = PlutusV4ScriptJson::deserialize(deserializer)?;
        hex::decode(&bytes)
            .map(|decoded| PlutusV4Script { bytes: decoded })
            .map_err(|_err| {
                serde::de::Error::invalid_value(
                    serde::de::Unexpected::Str(&bytes),
                    &"PlutusV4Script as hex string",
                )
            })
    }
}

impl JsonSchema for PlutusV4Script {
    fn schema_name() -> String {
        String::from("PlutusV4Script")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        PlutusV4ScriptJson::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        PlutusV4ScriptJson::is_referenceable()
    }
}
```

```rust
// rust/src/serialization/plutus/plutus_v4_script.rs
use crate::*;

impl cbor_event::se::Serialize for PlutusV4Script {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_bytes(&self.bytes)
    }
}

impl Deserialize for PlutusV4Script {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        Ok(Self::new(raw.bytes()?))
    }
}
```

Leave `PlutusScript`, `Language`, `LanguageKind`, `TransactionWitnessSet`, `AuxiliaryData`, and `ScriptRef` unchanged.
