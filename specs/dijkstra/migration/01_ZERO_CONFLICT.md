# Zero conflict changes (14/14 verified ; 10/14 done)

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
mod block_transactions;
mod block_body;
mod eb_references;
```

`rust/src/protocol_types/mod.rs`, after `mod block; pub use block::*;`:

```rust
mod required_top_level_guards;
pub use required_top_level_guards::*;

mod direct_deposits;
pub use direct_deposits::*;

mod account_balance_interval;
pub use account_balance_interval::*;

mod account_balance_intervals;
pub use account_balance_intervals::*;
```

`rust/src/serialization/mod.rs`, after `mod block;`:

```rust
mod required_top_level_guards;
mod direct_deposits;
mod account_balance_interval;
mod account_balance_intervals;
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
mod max_pledge_leverage;
pub use max_pledge_leverage::*;
```

`rust/src/serialization/numeric/mod.rs`, after `mod big_num;`:

```rust
mod max_pledge_leverage;
```

See previous decisions: [DIJK-0002](99_DECISIONS.md#dijk-0002), [DIJK-0003](99_DECISIONS.md#dijk-0003), [DIJK-0011](99_DECISIONS.md#dijk-0011).

---

## [x] 1.1.1.2 header_version_info

Status: VERIFIED DONE

CHANGES.md: [1.1.1.2 header_version_info](../CHANGES.md#1112-header_version_info).

See previous decisions: [DIJK-0005](99_DECISIONS.md#dijk-0005).

CDDL addition:

```
header_version_info =
  [ highest_supported_major_version : uint .size 4
  , self_reported_software_tag : uint .size 4
  ]
```

Conway header field 9 is `protocol_version = [major_protocol_version, uint .size 4]`. Dijkstra puts `header_version_info` in that same slot. Both encodings are a 2-tuple of `uint .size 4`. The bytes match. The names do not.

Conway and earlier eras already used this slot for the same semantics. The first number was already the highest major the producer supports. Conway named the pair `protocol_version`. Dijkstra does not change the meaning. Dijkstra only reflects that existing meaning in the naming. See [header version vs protocol version](../explainers/header-version-vs-protocol-version.md) and [ledger issue 5763](https://github.com/IntersectMBO/cardano-ledger/issues/5763).

Defining the pair is a new type. Do not reuse `ProtocolVersion`. `ProtocolVersion` stays on hard-fork actions. Parent CHANGES.md [1.1.1 header_body](../CHANGES.md#111-header_body) is CHANGING, so storing the new type on `HeaderBody` stays out of this section. That wiring is [04 `header_body`](04_INCOMPATIBLE_CHANGE.md#--111-header_body).

Folder: `rust/src/protocol_types/block/`. New module `header_version_info`. New files:

- `rust/src/protocol_types/block/header_version_info.rs`
- `rust/src/serialization/block/header_version_info.rs`

Copy `ProtocolVersion` from `rust/src/lib.rs` and its codec from `rust/src/serialization/general.rs`. Rename the type and the methods. Leave `ProtocolVersion` unchanged.

The `HeaderVersionInfo` declaration must include comments and docs. Those comments must say how this type is semantically different from `ProtocolVersion`. Conway and earlier eras already used this slot for the same meaning. Dijkstra only reflects that existing meaning in the type and method names. `ProtocolVersion` remains the era protocol version used by hard-fork actions. Link [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164), [CIP-0203](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0203), and especially [ledger issue 5763](https://github.com/IntersectMBO/cardano-ledger/issues/5763).

Imports: `use crate::*;`. Relies on existing `u32`. Later user: Dijkstra `HeaderBody` field 9.

```rust
// rust/src/protocol_types/block/header_version_info.rs
use crate::*;

/// Header field 9 pair. Conway and earlier eras already stored this slot
/// with the same meaning. Dijkstra only names that meaning.
/// This is not `ProtocolVersion`. `ProtocolVersion` stays the era
/// protocol version on hard-fork actions.
/// See CIP-0164, CIP-0203, and ledger issue 5763.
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

    pub fn new(
        highest_supported_major_version: u32,
        self_reported_software_tag: u32,
    ) -> Self {
        Self {
            highest_supported_major_version,
            self_reported_software_tag,
        }
    }
}
```

```rust
// rust/src/serialization/block/header_version_info.rs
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
```

The new codec accepts the same two-`u32` bytes `ProtocolVersion` already accepts. A definite array length other than 2 fails. No era check. No major cap.

---

## [x] 1.1.1.3 eb_references_announcement

Status: VERIFIED DONE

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
```

A definite array length other than 2 fails.

Leave `HeaderBody` unchanged.

---

## [x] 1.2.2.1 leios_signature

Status: VERIFIED DONE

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

## [x] 1.2.2 leios_certificate

Status: VERIFIED DONE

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
    #[serde(deserialize_with = "deserialize_signers")]
    pub(crate) signers: Vec<u8>,
    pub(crate) signature: LeiosSignature,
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

    pub fn new(signers: Vec<u8>, signature: &LeiosSignature) -> Result<LeiosCertificate, JsError> {
        Self::check_signers_len(&signers).map_err(|e| e.annotate("LeiosCertificate.signers"))?;
        Ok(Self {
            signers,
            signature: signature.clone(),
        })
    }
}

impl LeiosCertificate {
    pub(crate) const MAX_SIGNERS_LEN: usize = 8192;

    pub(crate) fn check_signers_len(signers: &[u8]) -> Result<(), DeserializeError> {
        if signers.len() > Self::MAX_SIGNERS_LEN {
            return Err(DeserializeFailure::OutOfRange {
                min: 0,
                max: Self::MAX_SIGNERS_LEN,
                found: signers.len(),
            }
            .into());
        }
        Ok(())
    }
}

fn deserialize_signers<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<u8>, D::Error> {
    let signers = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
    LeiosCertificate::check_signers_len(&signers)
        .map_err(|e| serde::de::Error::custom(e.annotate("signers")))?;
    Ok(signers)
}
```

```rust
// rust/src/serialization/block/leios_certificate.rs
use crate::serialization::utils::{check_len, check_len_indefinite};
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
            let len = raw.array()?;
            check_len(len, 2, "LeiosCertificate")?;
            let signers = (|| -> Result<_, DeserializeError> {
                let bytes = raw.bytes()?;
                Self::check_signers_len(&bytes)?;
                Ok(bytes)
            })()
            .map_err(|e| e.annotate("signers"))?;
            let signature =
                (|| -> Result<_, DeserializeError> { Ok(LeiosSignature::deserialize(raw)?) })()
                    .map_err(|e| e.annotate("signature"))?;
            check_len_indefinite(raw, len)?;
            Ok(Self { signers, signature })
        })()
        .map_err(|e| e.annotate("LeiosCertificate"))
    }
}
```

Land `LeiosSignature` first. Leave `Block` and `BlockBody` wiring of certificates until `BlockBody` exists; `BlockBody` itself is in this section.

---

## [x] 1.2.3 peras_certificate

Status: VERIFIED DONE

CHANGES.md: [1.2.3 peras_certificate](../CHANGES.md#123-peras_certificate).

See previous decisions: [DIJK-0013](99_DECISIONS.md#dijk-0013).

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
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PerasCertificate(pub(crate) Vec<u8>);

impl_to_from!(PerasCertificate);

#[wasm_bindgen]
impl PerasCertificate {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.0.clone()
    }
}

impl serde::Serialize for PerasCertificate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&hex::encode(&self.0))
    }
}

impl<'de> serde::de::Deserialize<'de> for PerasCertificate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let s = <String as serde::de::Deserialize>::deserialize(deserializer)?;
        hex::decode(&s).map(PerasCertificate).map_err(|_| {
            serde::de::Error::invalid_value(
                serde::de::Unexpected::Str(&s),
                &"hex bytes for PerasCertificate",
            )
        })
    }
}

impl JsonSchema for PerasCertificate {
    fn schema_name() -> String {
        String::from("PerasCertificate")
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

## [x] 1.2 block_body

Status: VERIFIED DONE

CHANGES.md: [1.2 block_body](../CHANGES.md#12-block_body).

See previous decisions: [DIJK-0014](99_DECISIONS.md#dijk-0014), [DIJK-0015](99_DECISIONS.md#dijk-0015).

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

`BlockTransactions` is the `[0*65535 block_transaction]` container, same collection style as `TransactionBodies`. `add` and `TryFrom<Vec<Transaction>>` enforce the 65535 limit and return an error past it, as `EbReferences::insert` does. `impl_vec_wrapper!` is left out because its `From`, `FromIterator`, and `Extend` impls cannot fail.

Imports: `use crate::*;`. Relies on existing `Transaction`, plus added `LeiosCertificate` and `PerasCertificate`. Later user: Dijkstra `Block` second field.

`BlockTransactions` always encodes and decodes each `Transaction` as `block_transaction`, with `is_valid` last. It does not use the `Transaction` codec or the recorded format from [03](03_SERIALIZATION_VARIANCE.md#--121-block_transaction-and-21-mempool_transaction). When 03 lands, that entry tags decoded transactions as `BlockTx` and shares this `block_transaction` codec.

```rust
// rust/src/protocol_types/block/block_transactions.rs
use crate::*;

#[wasm_bindgen]
#[derive(
    Clone, Eq, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema,
)]
pub struct BlockTransactions(
    #[serde(deserialize_with = "deserialize_transactions")] pub(crate) Vec<Transaction>,
);

impl_to_from!(BlockTransactions);

#[wasm_bindgen]
impl BlockTransactions {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn get(&self, index: usize) -> Transaction {
        self.0[index].clone()
    }

    pub fn add(&mut self, elem: &Transaction) -> Result<(), JsError> {
        Self::check_transactions_len(self.0.len() + 1)
            .map_err(|e| e.annotate("BlockTransactions"))?;
        self.0.push(elem.clone());
        Ok(())
    }
}

impl std::convert::TryFrom<Vec<Transaction>> for BlockTransactions {
    type Error = JsError;

    fn try_from(transactions: Vec<Transaction>) -> Result<Self, Self::Error> {
        Self::check_transactions_len(transactions.len())
            .map_err(|e| e.annotate("BlockTransactions"))?;
        Ok(Self(transactions))
    }
}

impl BlockTransactions {
    pub(crate) const MAX_LEN: usize = 65535;

    pub(crate) fn check_transactions_len(len: usize) -> Result<(), DeserializeError> {
        if len > Self::MAX_LEN {
            return Err(DeserializeFailure::OutOfRange {
                min: 0,
                max: Self::MAX_LEN,
                found: len,
            }
            .into());
        }
        Ok(())
    }
}

fn deserialize_transactions<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<Transaction>, D::Error> {
    let transactions = <Vec<Transaction> as serde::Deserialize>::deserialize(deserializer)?;
    BlockTransactions::check_transactions_len(transactions.len())
        .map_err(|e| serde::de::Error::custom(e.annotate("BlockTransactions")))?;
    Ok(transactions)
}
```

```rust
// rust/src/protocol_types/block/block_body.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Eq, Debug, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct BlockBody {
    pub(crate) transactions: BlockTransactions,
    pub(crate) leios_certificate: Option<LeiosCertificate>,
    pub(crate) peras_certificate: Option<PerasCertificate>,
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
    ) -> Result<BlockBody, JsError> {
        BlockTransactions::check_transactions_len(transactions.len())
            .map_err(|e| e.annotate("BlockBody.transactions"))?;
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
```

```rust
// rust/src/serialization/block/block_body.rs
use crate::serialization::utils::{check_len, check_len_indefinite};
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
            check_len(len, 3, "BlockBody")?;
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
            check_len_indefinite(raw, len)?;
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

A definite `BlockBody` array length other than 3 fails. A definite `block_transaction` array length other than 4 fails. `BlockTransactions::add`, `TryFrom<Vec<Transaction>>`, CBOR and JSON decoding, and `BlockBody::new` reject more than 65535 transactions. The serializers do not check the limit, because `to_bytes` unwraps the serializer result.

JSON decoding reads the whole array before it checks the length, as `LeiosCertificate` does. JSON does not give the array length up front, and the crate uses no custom serde visitors. The generated JSON schema has no `maxItems: 65535`, because the crate uses no `schemars` attributes.

Leave `Block` unchanged. Land `LeiosCertificate` and `PerasCertificate` first.

---

## [x] 1.3 eb_references

Status: VERIFIED DONE

CHANGES.md: [1.3 eb_references](../CHANGES.md#13-eb_references).

See previous decisions: [DIJK-0016](99_DECISIONS.md#dijk-0016).

CDDL addition:

```
eb_references = nonempty_omap_sized16<hash32, uint .size 4>
```

New ordered map from transaction hash to in-block transaction size. Entry order is significant. Duplicate hashes are forbidden. The map is non-empty and has at most 65535 entries. No other Dijkstra CDDL rule names this type. The header carries `eb_references_announcement`.

Folder: `rust/src/protocol_types/block/`. New module `eb_references`. New files:

- `rust/src/protocol_types/block/eb_references.rs`
- `rust/src/serialization/block/eb_references.rs`

Use `LinkedHashMap<TransactionHash, u32>`, same ordered-map style as `Withdrawals`. `TransactionHash` is existing `hash32`.

`keys` returns `TransactionHashes`, a new list wrapper for `TransactionHash` in the style of `ScriptHashes`. Add the type to `rust/src/lib.rs` after `ScriptHashes` and its codec to `rust/src/serialization/general.rs` after the `ScriptHashes` codec.

Imports: `use crate::*;` and `hashlink::LinkedHashMap`. Relies on existing `TransactionHash`, added `TransactionHashes`, and the `nonempty_omap_sized16` bounds in [00](00_NO_CHANGE.md#x-131-nonempty_omap_sized16). Later users: Leios fetch codecs. No existing protocol struct holds this map.

```rust
// rust/src/lib.rs
#[wasm_bindgen]
#[derive(
    Clone, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize, JsonSchema,
)]
pub struct TransactionHashes(pub(crate) Vec<TransactionHash>);

impl_to_from!(TransactionHashes);

#[wasm_bindgen]
impl TransactionHashes {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn get(&self, index: usize) -> TransactionHash {
        self.0[index].clone()
    }

    pub fn add(&mut self, elem: &TransactionHash) {
        self.0.push(elem.clone());
    }
}

impl_vec_wrapper!(TransactionHashes, TransactionHash);
```

```rust
// rust/src/serialization/general.rs
impl cbor_event::se::Serialize for TransactionHashes {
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

impl Deserialize for TransactionHashes {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        let mut arr = Vec::new();
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            while match len {
                cbor_event::Len::Len(n) => arr.len() < n as usize,
                cbor_event::Len::Indefinite => true,
            } {
                if is_break_tag(raw, "TransactionHashes")? {
                    break;
                }
                arr.push(TransactionHash::deserialize(raw)?);
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("TransactionHashes"))?;
        Ok(Self(arr))
    }
}
```

```rust
// rust/src/protocol_types/block/eb_references.rs
use crate::*;
use hashlink::LinkedHashMap;

#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EbReferences(pub(crate) LinkedHashMap<TransactionHash, u32>);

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
        if !self.0.contains_key(key) {
            Self::check_references_len(self.0.len() + 1).map_err(|e| e.annotate("EbReferences"))?;
        }
        Ok(self.0.insert(key.clone(), value))
    }

    pub fn get(&self, key: &TransactionHash) -> Option<u32> {
        self.0.get(key).copied()
    }

    pub fn keys(&self) -> TransactionHashes {
        self.0.keys().cloned().collect()
    }
}

impl EbReferences {
    const MIN_LEN: usize = 1;
    const MAX_LEN: usize = 65535;

    pub(crate) fn check_references_len(len: usize) -> Result<(), DeserializeError> {
        if len < Self::MIN_LEN || len > Self::MAX_LEN {
            return Err(DeserializeFailure::OutOfRange {
                min: Self::MIN_LEN,
                max: Self::MAX_LEN,
                found: len,
            }
            .into());
        }
        Ok(())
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
        let entries =
            <Vec<(TransactionHash, u32)> as serde::de::Deserialize>::deserialize(deserializer)?;
        Self::check_references_len(entries.len())
            .map_err(|e| serde::de::Error::custom(e.annotate("EbReferences")))?;
        let mut map = LinkedHashMap::new();
        for (k, v) in entries {
            if map.contains_key(&k) {
                return Err(serde::de::Error::custom(format!(
                    "duplicate eb_references key {}",
                    k.to_hex()
                )));
            }
            map.insert(k, v);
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
use crate::serialization::utils::is_break_tag;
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
            if let cbor_event::Len::Len(n) = len {
                Self::check_references_len(n.min(usize::MAX as u64) as usize)?;
            }
            while match len {
                cbor_event::Len::Len(n) => (table.len() as u64) < n,
                cbor_event::Len::Indefinite => !is_break_tag(raw, "EbReferences")?,
            } {
                Self::check_references_len(table.len() + 1)?;
                let key = TransactionHash::deserialize(raw)?;
                let value = u32::deserialize(raw)?;
                if table.contains_key(&key) {
                    return Err(DeserializeFailure::DuplicateKey(Key::Str(key.to_hex())).into());
                }
                table.insert(key, value);
            }
            Self::check_references_len(table.len())?;
            Ok(())
        })()
        .map_err(|e| e.annotate("EbReferences"))?;
        Ok(Self(table))
    }
}
```

`insert` fails when a new key would take the map past 65535 entries. Replacing an existing key moves that entry to the end of the map. `new` returns an empty map so callers can fill it, and the serializers stay unchecked because `to_bytes` unwraps the serializer result. CBOR and JSON decoding reject an empty map, more than 65535 entries, and duplicate keys. The CBOR decoder checks a definite length before it reads any entry, and only an indefinite map ends at a break.

JSON decoding reads the whole array before it checks the length, as `BlockTransactions` does. JSON does not give the array length up front, and the crate uses no custom serde visitors. The generated JSON schema has no `minItems: 1` or `maxItems: 65535`, because the crate uses no `schemars` attributes.

The CBOR serializer always writes canonical form, so an indefinite map or a non-minimal integer re-encodes to different bytes. The endorser-block id is the hash of the map's bytes, so a caller checking `eb_hash` from [1.1.1.3](#x-1113-eb_references_announcement) should hash the received bytes.

---

## [x] 2.2.2.3.1.1 bls_key

Status: VERIFIED DONE

CHANGES.md: [2.2.2.3.1.1 bls_key](../CHANGES.md#222311-bls_key).

See previous decisions: [DIJK-0017](99_DECISIONS.md#dijk-0017).

CDDL addition:

```
bls_key = [bls_pubkey : bytes .size 192, bls_possession_proof : bytes .size 96]
```

New 2-tuple of fixed-size byte strings. The ledger CDDL encodes `bls_pubkey` as a 192-byte uncompressed BLS12-381 G2 point and `bls_possession_proof` as a 96-byte uncompressed BLS12-381 G1 point. CIP-0164 describes the same fields in compressed form, with 96 and 48 bytes. Defining `BlsKey` is a new type. Parent CHANGES.md [2.2.2.3.1 pool_params](../CHANGES.md#22231-pool_params) is EXPANDING, so inserting the optional field into `PoolParams` stays out of this section.

Folder: `rust/src/protocol_types/certificates/`. New module `bls_key`. New files:

- `rust/src/protocol_types/certificates/bls_key.rs`
- `rust/src/serialization/certificates/bls_key.rs`

Imports: `use crate::*;`. Relies on no other protocol type. Later user: Dijkstra `PoolParams`.

```rust
// rust/src/protocol_types/certificates/bls_key.rs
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
pub struct BlsKey {
    #[serde(deserialize_with = "deserialize_bls_pubkey")]
    pub(crate) bls_pubkey: Vec<u8>,
    #[serde(deserialize_with = "deserialize_bls_possession_proof")]
    pub(crate) bls_possession_proof: Vec<u8>,
}

impl_to_from!(BlsKey);

impl BlsKey {
    pub const PUBKEY_LEN: usize = 192;
    pub const PROOF_LEN: usize = 96;

    pub(crate) fn check_pubkey_len(bls_pubkey: &[u8]) -> Result<(), DeserializeError> {
        check_fixed_len(bls_pubkey, Self::PUBKEY_LEN)
    }

    pub(crate) fn check_proof_len(bls_possession_proof: &[u8]) -> Result<(), DeserializeError> {
        check_fixed_len(bls_possession_proof, Self::PROOF_LEN)
    }
}

#[wasm_bindgen]
impl BlsKey {
    pub fn bls_pubkey(&self) -> Vec<u8> {
        self.bls_pubkey.clone()
    }

    pub fn bls_possession_proof(&self) -> Vec<u8> {
        self.bls_possession_proof.clone()
    }

    pub fn new(bls_pubkey: Vec<u8>, bls_possession_proof: Vec<u8>) -> Result<BlsKey, JsError> {
        Self::check_pubkey_len(&bls_pubkey).map_err(|e| e.annotate("BlsKey.bls_pubkey"))?;
        Self::check_proof_len(&bls_possession_proof)
            .map_err(|e| e.annotate("BlsKey.bls_possession_proof"))?;
        Ok(Self {
            bls_pubkey,
            bls_possession_proof,
        })
    }
}

fn check_fixed_len(bytes: &[u8], expected: usize) -> Result<(), DeserializeError> {
    if bytes.len() != expected {
        return Err(DeserializeFailure::OutOfRange {
            min: expected,
            max: expected,
            found: bytes.len(),
        }
        .into());
    }
    Ok(())
}

fn deserialize_bls_pubkey<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<u8>, D::Error> {
    let bls_pubkey = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
    BlsKey::check_pubkey_len(&bls_pubkey)
        .map_err(|e| serde::de::Error::custom(e.annotate("bls_pubkey")))?;
    Ok(bls_pubkey)
}

fn deserialize_bls_possession_proof<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<u8>, D::Error> {
    let bls_possession_proof = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
    BlsKey::check_proof_len(&bls_possession_proof)
        .map_err(|e| serde::de::Error::custom(e.annotate("bls_possession_proof")))?;
    Ok(bls_possession_proof)
}
```

```rust
// rust/src/serialization/certificates/bls_key.rs
use crate::serialization::utils::{check_len, check_len_indefinite};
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
            let len = raw.array()?;
            check_len(len, 2, "(bls_pubkey, bls_possession_proof)")?;
            let bls_pubkey = (|| -> Result<_, DeserializeError> {
                let bytes = raw.bytes()?;
                Self::check_pubkey_len(&bytes)?;
                Ok(bytes)
            })()
            .map_err(|e| e.annotate("bls_pubkey"))?;
            let bls_possession_proof = (|| -> Result<_, DeserializeError> {
                let bytes = raw.bytes()?;
                Self::check_proof_len(&bytes)?;
                Ok(bytes)
            })()
            .map_err(|e| e.annotate("bls_possession_proof"))?;
            check_len_indefinite(raw, len)?;
            Ok(Self {
                bls_pubkey,
                bls_possession_proof,
            })
        })()
        .map_err(|e| e.annotate("BlsKey"))
    }
}
```

A definite array length other than 2 fails. An indefinite array is accepted when a break follows the two fields. Indefinite byte strings are accepted. The CBOR serializer always writes definite form, so indefinite input re-encodes to different bytes. `new`, CBOR decoding, and JSON decoding share the same length checks and reject a `bls_pubkey` other than 192 bytes and a `bls_possession_proof` other than 96 bytes.

JSON decoding reads each whole array before it checks the length, as `LeiosCertificate` does. JSON does not give the array length up front, and the crate uses no custom serde visitors. The generated JSON schema has no `minItems` or `maxItems` of 192 for `bls_pubkey` or 96 for `bls_possession_proof`, because the crate uses no `schemars` attributes.

Leave `PoolParams` in `rust/src/protocol_types/certificates/pool_registration.rs` unchanged.

---

## [x] 2.2.4 required_top_level_guards

Status: VERIFIED DONE

CHANGES.md: [2.2.4 required_top_level_guards](../CHANGES.md#224-required_top_level_guards).

See previous decisions: [DIJK-0018](99_DECISIONS.md#dijk-0018).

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
pub struct RequiredTopLevelGuards(pub(crate) LinkedHashMap<Credential, Option<PlutusData>>);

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

    /// Returns true if the key was already present.
    /// WASM cannot export `Option<Option<PlutusData>>`.
    pub fn insert(&mut self, key: &Credential, value: Option<PlutusData>) -> bool {
        self.0.insert(key.clone(), value).is_some()
    }

    pub fn contains(&self, key: &Credential) -> bool {
        self.0.contains_key(key)
    }

    /// Returns the stored `PlutusData` when the key is present and the value is not `nil`.
    /// A missing key and a `nil` value both yield `None`. Use `contains` to tell those cases apart.
    pub fn get(&self, key: &Credential) -> Option<PlutusData> {
        self.0.get(key).cloned().flatten()
    }

    pub fn keys(&self) -> Credentials {
        let mut creds = Credentials::new();
        for key in self.0.keys() {
            creds.add(key);
        }
        creds
    }
}

impl RequiredTopLevelGuards {
    const MIN_LEN: usize = 1;

    pub(crate) fn check_guards_len(len: usize) -> Result<(), DeserializeError> {
        if len < Self::MIN_LEN {
            return Err(DeserializeFailure::OutOfRange {
                min: Self::MIN_LEN,
                max: usize::MAX,
                found: len,
            }
            .into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
struct RequiredTopLevelGuard {
    credential: Credential,
    plutus_data: Option<PlutusData>,
}

impl serde::Serialize for RequiredTopLevelGuards {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let vec = self
            .0
            .iter()
            .map(|(k, v)| RequiredTopLevelGuard {
                credential: k.clone(),
                plutus_data: v.clone(),
            })
            .collect::<Vec<RequiredTopLevelGuard>>();
        vec.serialize(serializer)
    }
}

impl<'de> serde::de::Deserialize<'de> for RequiredTopLevelGuards {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let entries =
            <Vec<RequiredTopLevelGuard> as serde::de::Deserialize>::deserialize(deserializer)?;
        Self::check_guards_len(entries.len())
            .map_err(|e| serde::de::Error::custom(e.annotate("RequiredTopLevelGuards")))?;
        let mut map = LinkedHashMap::new();
        for entry in entries {
            if map.contains_key(&entry.credential) {
                return Err(serde::de::Error::custom(format!(
                    "duplicate required_top_level_guards key {}",
                    entry.credential.to_hex()
                )));
            }
            map.insert(entry.credential, entry.plutus_data);
        }
        Ok(Self(map))
    }
}

impl JsonSchema for RequiredTopLevelGuards {
    fn schema_name() -> String {
        String::from("RequiredTopLevelGuards")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        Vec::<RequiredTopLevelGuard>::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        Vec::<RequiredTopLevelGuard>::is_referenceable()
    }
}
```

JSON is a list of `{ "credential": ..., "plutus_data": ... }` objects in map order. `plutus_data` is `null` for `nil`. This follows `MIRToStakeCredentials` and `Committee`, the existing maps keyed by `Credential`.

```rust
// rust/src/serialization/required_top_level_guards.rs
use crate::serialization::utils::is_break_tag;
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
            if let cbor_event::Len::Len(n) = len {
                Self::check_guards_len(n.min(usize::MAX as u64) as usize)?;
            }
            while match len {
                cbor_event::Len::Len(n) => (table.len() as u64) < n,
                cbor_event::Len::Indefinite => !is_break_tag(raw, "RequiredTopLevelGuards")?,
            } {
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
                if table.contains_key(&key) {
                    return Err(DeserializeFailure::DuplicateKey(Key::Str(key.to_hex())).into());
                }
                table.insert(key, value);
            }
            Self::check_guards_len(table.len())?;
            Ok(())
        })()
        .map_err(|e| e.annotate("RequiredTopLevelGuards"))?;
        Ok(Self(table))
    }
}
```

`Credential` needs a CBOR codec; it already has one at `rust/src/serialization/credential.rs`.

---

## [x] 2.2.5 direct_deposits

Status: VERIFIED DONE

CHANGES.md: [2.2.5 direct_deposits](../CHANGES.md#225-direct_deposits).

See previous decisions: [DIJK-0022](99_DECISIONS.md#dijk-0022).

CDDL addition: `direct_deposits = {+ reward_account => coin}`. Same map shape as `withdrawals`.

New map. The CDDL requires at least one entry. Defining it is a new type. Parent CHANGES.md [2.2 transaction_body](../CHANGES.md#22-transaction_body) is CHANGING and EXPANDING, so adding body key 25 stays out of this section.

Folder: `rust/src/protocol_types/`. New module `direct_deposits`. New files:

- `rust/src/protocol_types/direct_deposits.rs`
- `rust/src/serialization/direct_deposits.rs`

Copy `Withdrawals` from `rust/src/lib.rs` and `Deserialize for Withdrawals` from `rust/src/serialization/general.rs`. `new`, CBOR decoding, and JSON decoding accept an empty map. The CBOR decoder still rejects duplicate keys.

Imports: `use crate::*;` and `hashlink::LinkedHashMap`. Relies on existing `RewardAddress` and `Coin`. Later users: Dijkstra `TransactionBody` key 25, and later `SubTransactionBody` key 25 after nested-tx types land.

```rust
// rust/src/protocol_types/direct_deposits.rs
use crate::*;
use hashlink::LinkedHashMap;

#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct DirectDeposits(pub(crate) LinkedHashMap<RewardAddress, Coin>);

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
use crate::serialization::utils::is_break_tag;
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
                cbor_event::Len::Len(n) => (table.len() as u64) < n,
                cbor_event::Len::Indefinite => !is_break_tag(raw, "DirectDeposits")?,
            } {
                let key = RewardAddress::deserialize(raw)?;
                let value = Coin::deserialize(raw)?;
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
        .map_err(|e| e.annotate("DirectDeposits"))?;
        Ok(Self(table))
    }
}
```

Copy the `serde` impls from `Withdrawals` as well.

```rust
// rust/src/protocol_types/direct_deposits.rs
impl serde::Serialize for DirectDeposits {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let map = self.0.iter().collect::<std::collections::BTreeMap<_, _>>();
        map.serialize(serializer)
    }
}

impl<'de> serde::de::Deserialize<'de> for DirectDeposits {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let map = <std::collections::BTreeMap<_, _> as serde::de::Deserialize>::deserialize(
            deserializer,
        )?;
        Ok(Self(map.into_iter().collect()))
    }
}

impl JsonSchema for DirectDeposits {
    fn schema_name() -> String {
        String::from("DirectDeposits")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        std::collections::BTreeMap::<RewardAddress, Coin>::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        std::collections::BTreeMap::<RewardAddress, Coin>::is_referenceable()
    }
}
```

`DirectDeposits` does not check that the map has entries. Transaction building validates emptiness later, in [20 `TransactionBuilder`](20_BUILDERS.md#transactionbuilder). When key 25 is wired in [02 `transaction_body`](02_COMPATIBLE_EXPAND.md#--22-transaction_body), body encoding omits key 25 for an empty map. The standalone serializers skip validation, so an empty `DirectDeposits` encodes as `a0` in CBOR and `{}` in JSON. The generated JSON schema has no `minProperties`.

JSON is an object keyed by the bech32 reward address. Both JSON encoding and decoding sort entries by `RewardAddress` order: network first, then script credentials before key credentials, then hash bytes. A JSON round trip can therefore reorder the map. JSON decoding keeps the last value for a duplicate key. Both behaviors match `Withdrawals`.

---

## [ ] 2.2.6.1 account_balance_interval

Status: VERIFIED PROPOSAL

CHANGES.md: [2.2.6.1 account_balance_interval](../CHANGES.md#2261-account_balance_interval).

See previous decisions: [DIJK-0007](99_DECISIONS.md#dijk-0007).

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
pub struct AccountBalanceInterval(
    #[serde(deserialize_with = "deserialize_interval")] pub(crate) AccountBalanceIntervalEnum,
);

impl_to_from!(AccountBalanceInterval);

#[wasm_bindgen]
impl AccountBalanceInterval {
    pub fn new_exact(coin: &Coin) -> Self {
        Self(AccountBalanceIntervalEnum::Exact(coin.clone()))
    }

    pub fn new_range(
        inclusive_lower_bound: Option<Coin>,
        exclusive_upper_bound: Option<Coin>,
    ) -> Result<AccountBalanceInterval, JsError> {
        Self::check_range_bounds(&inclusive_lower_bound, &exclusive_upper_bound)
            .map_err(|e| e.annotate("AccountBalanceInterval"))?;
        Ok(Self(AccountBalanceIntervalEnum::Range {
            inclusive_lower_bound,
            exclusive_upper_bound,
        }))
    }

    pub fn is_exact(&self) -> bool {
        match &self.0 {
            AccountBalanceIntervalEnum::Exact(_) => true,
            AccountBalanceIntervalEnum::Range { .. } => false,
        }
    }

    pub fn is_range(&self) -> bool {
        match &self.0 {
            AccountBalanceIntervalEnum::Range { .. } => true,
            AccountBalanceIntervalEnum::Exact(_) => false,
        }
    }

    pub fn get_exact(&self) -> Option<Coin> {
        match &self.0 {
            AccountBalanceIntervalEnum::Exact(c) => Some(c.clone()),
            _ => None,
        }
    }

    pub fn get_inclusive_lower_bound(&self) -> Option<Coin> {
        match &self.0 {
            AccountBalanceIntervalEnum::Range {
                inclusive_lower_bound,
                ..
            } => inclusive_lower_bound.clone(),
            AccountBalanceIntervalEnum::Exact(_) => None,
        }
    }

    pub fn get_exclusive_upper_bound(&self) -> Option<Coin> {
        match &self.0 {
            AccountBalanceIntervalEnum::Range {
                exclusive_upper_bound,
                ..
            } => exclusive_upper_bound.clone(),
            AccountBalanceIntervalEnum::Exact(_) => None,
        }
    }
}

impl AccountBalanceInterval {
    const MIN_BOUNDS: usize = 1;
    const MAX_BOUNDS: usize = 2;

    pub(crate) fn check_range_bounds(
        inclusive_lower_bound: &Option<Coin>,
        exclusive_upper_bound: &Option<Coin>,
    ) -> Result<(), DeserializeError> {
        let bounds = inclusive_lower_bound.is_some() as usize + exclusive_upper_bound.is_some() as usize;
        if bounds < Self::MIN_BOUNDS {
            return Err(DeserializeFailure::OutOfRange {
                min: Self::MIN_BOUNDS,
                max: Self::MAX_BOUNDS,
                found: bounds,
            }
            .into());
        }
        Ok(())
    }
}

fn deserialize_interval<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<AccountBalanceIntervalEnum, D::Error> {
    let interval =
        <AccountBalanceIntervalEnum as serde::Deserialize>::deserialize(deserializer)?;
    if let AccountBalanceIntervalEnum::Range {
        inclusive_lower_bound,
        exclusive_upper_bound,
    } = &interval
    {
        AccountBalanceInterval::check_range_bounds(inclusive_lower_bound, exclusive_upper_bound)
            .map_err(|e| serde::de::Error::custom(e.annotate("AccountBalanceInterval")))?;
    }
    Ok(interval)
}
```

```rust
// rust/src/serialization/account_balance_interval.rs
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
```

---

## [ ] 2.2.6 account_balance_intervals

Status: VERIFIED PROPOSAL

CHANGES.md: [2.2.6 account_balance_intervals](../CHANGES.md#226-account_balance_intervals).

See previous decisions: [DIJK-0019](99_DECISIONS.md#dijk-0019).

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
pub struct AccountBalanceIntervals(pub(crate) LinkedHashMap<RewardAddress, AccountBalanceInterval>);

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

impl AccountBalanceIntervals {
    const MIN_LEN: usize = 1;

    pub(crate) fn check_intervals_len(len: usize) -> Result<(), DeserializeError> {
        if len < Self::MIN_LEN {
            return Err(DeserializeFailure::OutOfRange {
                min: Self::MIN_LEN,
                max: usize::MAX,
                found: len,
            }
            .into());
        }
        Ok(())
    }
}
```

```rust
// rust/src/serialization/account_balance_intervals.rs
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
            if let cbor_event::Len::Len(n) = len {
                Self::check_intervals_len(n.min(usize::MAX as u64) as usize)?;
            }
            while match len {
                cbor_event::Len::Len(n) => (table.len() as u64) < n,
                cbor_event::Len::Indefinite => !is_break_tag(raw, "AccountBalanceIntervals")?,
            } {
                let key = RewardAddress::deserialize(raw)?;
                let value = AccountBalanceInterval::deserialize(raw)?;
                if table.contains_key(&key) {
                    return Err(DeserializeFailure::DuplicateKey(Key::Str(key.to_address().to_hex())).into());
                }
                table.insert(key, value);
            }
            Self::check_intervals_len(table.len())?;
            Ok(())
        })()
        .map_err(|e| e.annotate("AccountBalanceIntervals"))?;
        Ok(Self(table))
    }
}
```

Copy the `serde` and `JsonSchema` impls from `DirectDeposits`. JSON is an object keyed by the bech32 reward address, as in `Withdrawals`.

```rust
// rust/src/protocol_types/account_balance_intervals.rs
impl serde::Serialize for AccountBalanceIntervals {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let map = self.0.iter().collect::<std::collections::BTreeMap<_, _>>();
        map.serialize(serializer)
    }
}

impl<'de> serde::de::Deserialize<'de> for AccountBalanceIntervals {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let map = <std::collections::BTreeMap<_, _> as serde::de::Deserialize>::deserialize(
            deserializer,
        )?;
        Self::check_intervals_len(map.len())
            .map_err(|e| serde::de::Error::custom(e.annotate("AccountBalanceIntervals")))?;
        Ok(Self(map.into_iter().collect()))
    }
}

impl JsonSchema for AccountBalanceIntervals {
    fn schema_name() -> String {
        String::from("AccountBalanceIntervals")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        std::collections::BTreeMap::<RewardAddress, AccountBalanceInterval>::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        std::collections::BTreeMap::<RewardAddress, AccountBalanceInterval>::is_referenceable()
    }
}
```

Land `AccountBalanceInterval` first.

---

## [ ] 2.2.7 starting_account_balance_intervals

Status: VERIFIED PROPOSAL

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

## [ ] 2.2.8.1.5 max_pledge_leverage

Status: VERIFIED PROPOSAL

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

// This wrapper is needed because an omitted field has a separate meaning
// from a field set to nil, and WASM cannot handle Option<Option<T>>.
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
pub struct MaxPledgeLeverage {
    pub(crate) value: Option<UnitInterval>,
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
