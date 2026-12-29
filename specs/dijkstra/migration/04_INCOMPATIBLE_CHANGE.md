# Incompatible changes (1/14 verified ; 1/14 done)

This spec is for remaining CHANGES.md entries that are not covered by [00 no change](00_NO_CHANGE.md), [01 zero conflict](01_ZERO_CONFLICT.md), [02 compatible expand](02_COMPATIBLE_EXPAND.md), or [03 serialization variance](03_SERIALIZATION_VARIANCE.md). These are changes where the existing encoding or type cannot keep accepting the old bytes, or where old types are removed.

A change belongs here when implementing it edits an existing protocol type, field, constructor, codec, or public type, and some previously accepted bytes fail, or a previously valid type or variant leaves the public surface.

A CHANGES.md section already referenced as a proposal in another spec stays out when that proposal covers the whole change. When another spec covers only part of a section, this file lists the remaining part and CHANGES.md keeps both references. A parent heading that only groups children, and whose own CDDL did not change, stays out when every real change under it is already proposed or covered. A parent section whose own CDDL changed, and that no spec references, stays in. New types that 01 omitted because they use `guards` also land here.

Each subsection below:

- names the CHANGES.md section
- quotes the CHANGES.md kind
- quotes the Conway CDDL and the Dijkstra CDDL
- states why the old encoding or type cannot stay
- names the folder, module, and file
- gives the Rust declaration and the code to add or edit
- states imports and type dependencies in both directions

Land order follows dependencies: a type or tighten appears above the entry that uses it.

Land [01](01_ZERO_CONFLICT.md) `HeaderVersionInfo`, `EbReferencesAnnouncement`, and `BlockBody` before the header and block entries in this file. Land [02 `guards`](02_COMPATIBLE_EXPAND.md#x-221-guards) before [2.2.3.2 sub_transaction_body](#--2232-sub_transaction_body). Land 01 `RequiredTopLevelGuards`, `DirectDeposits`, and `AccountBalanceIntervals` before that body as well. Nested body, certificate, output, witness, and redeemer entries can land on their own.

New entries start as `UNVERIFIED PROPOSAL`.

See previous decisions: [DIJK-0004](99_DECISIONS.md#dijk-0004).

---

## [x] 1.1.1.1 vrf_cert

Status: VERIFIED DONE

CHANGES.md: [1.1.1.1 vrf_cert](../CHANGES.md#1111-vrf_cert).

CHANGES.md kind: **CHANGING**. First element was unconstrained `bytes`. Dijkstra requires `bytes .size 64`.

Conway CDDL:

```
vrf_cert = [bytes, bytes .size 80]
```

Dijkstra CDDL:

```
vrf_cert = [bytes .size 64, bytes .size 80]
```

Keep this entry. A Conway `VRFCert` whose output is not 64 bytes still decodes today. After the decoder requires 64, that encoding fails. Proof length 80 already fails when it is wrong. Parent CHANGES.md [1.1.1 header_body](../CHANGES.md#111-header_body) uses this cert; the header field edit is the next entry.

Folder: existing modules. Edit:

- `rust/src/protocol_types/crypto/vrf_cert.rs`
- `rust/src/serialization/crypto/vrf_cert.rs`

Current type stores `output` as `Vec<u8>` and checks only `PROOF_LEN`. `VRFCert::new` rejects a proof whose length is not 80. It accepts any output length. Deserialize reads `raw.bytes()?` for output and checks only the proof.

Add `OUTPUT_LEN = 64`. Reject any other output length in `new` and in deserialize, same pattern as the proof check.

Imports: none beyond `crate::*`. Relies on no new type. Later user: `HeaderBody` field 5.

```rust
// rust/src/protocol_types/crypto/vrf_cert.rs
impl VRFCert {
    pub const OUTPUT_LEN: usize = 64;
    pub const PROOF_LEN: usize = 80;
}
```

```rust
// rust/src/protocol_types/crypto/vrf_cert.rs
    pub fn new(output: Vec<u8>, proof: Vec<u8>) -> Result<VRFCert, JsError> {
        if output.len() != Self::OUTPUT_LEN {
            return Err(JsError::from_str(&format!(
                "output len must be {} - found {}",
                Self::OUTPUT_LEN,
                output.len()
            )));
        }
        if proof.len() != Self::PROOF_LEN {
            return Err(JsError::from_str(&format!(
                "proof len must be {} - found {}",
                Self::PROOF_LEN,
                proof.len()
            )));
        }
        Ok(Self { output, proof })
    }
```

```rust
// rust/src/serialization/crypto/vrf_cert.rs
            // The 64-byte VRF output size requirement already existed and is only
            // moving into the decoder. No valid historical block should fail to
            // parse because of this change.
            if output.len() != Self::OUTPUT_LEN {
                return Err(DeserializeFailure::CBOR(cbor_event::Error::WrongLen(
                    Self::OUTPUT_LEN as u64,
                    cbor_event::Len::Len(output.len() as u64),
                    "output length",
                ))
                .into());
            }
            if proof.len() != Self::PROOF_LEN {
```

Leave `HeaderBody` unchanged in this entry.

---

## [ ] 1.1.1 header_body

Status: UNVERIFIED PROPOSAL

CHANGES.md: [1.1.1 header_body](../CHANGES.md#111-header_body).

CHANGES.md kind: **CHANGING**. Conway ends with `protocol_version`. Dijkstra replaces that field and appends two more.

Conway CDDL:

```
header_body =
  [ block_number     : block_number
  , slot             : slot
  , prev_hash        : hash32/ nil
  , issuer_vkey      : vkey
  , vrf_vkey         : vrf_vkey
  , vrf_result       : vrf_cert
  , block_body_size  : uint .size 4
  , block_body_hash  : hash32
  , operational_cert
  , protocol_version
  ]
```

Dijkstra CDDL:

```
header_body =
  [ block_number                   : block_number
  , slot                           : slot
  , prev_hash                      : hash32/ nil
  , issuer_vkey                    : vkey
  , vrf_vkey                       : vrf_vkey
  , vrf_result                     : vrf_cert
  , block_body_size                : uint .size 4
  , block_body_hash                : hash32
  , operational_cert
  , header_version_info
  , block_body_contains_leios_cert : bool
  , eb_references_announcement     : eb_references_announcement/ nil
  ]
```

Keep this entry. Field 9 stays a 2-tuple of `uint .size 4`. The slot changes to a binary-compatible but different type: [01 `HeaderVersionInfo`](01_ZERO_CONFLICT.md#x-1112-header_version_info). See [DIJK-0005](99_DECISIONS.md#dijk-0005). The two layouts differ in the two trailing fields. A Conway header ends after field 9. A Dijkstra header always carries fields 10 and 11. One `HeaderBody` type now holds both layouts and records which one it uses in `serialization_format`. See [DIJK-0027](99_DECISIONS.md#dijk-0027).

`Header` itself stays `[header_body, body_signature]`. CHANGES.md [1.1 header](../CHANGES.md#11-header) is a parent whose own tuple did not change.

Folder: existing modules. Edit:

- `rust/src/protocol_types/block/header_body.rs`
- `rust/src/serialization/block/header_body.rs`
- `rust/src/tests/serialization/general.rs`, where `test_header_body_roundtrip` builds a `HeaderBody` literal

Current `HeaderBody` stores `protocol_version: ProtocolVersion`. Constructors `new` and `new_headerbody` take that value. Getter `protocol_version` returns it. Serialize writes array length 15 and embeds `protocol_version` as two integers. Deserialize reads `protocol_version` after `operational_cert` and stops.

See previous decisions: [DIJK-0005](99_DECISIONS.md#dijk-0005), [DIJK-0027](99_DECISIONS.md#dijk-0027), [DIJK-0028](99_DECISIONS.md#dijk-0028). Store `header_version_info: HeaderVersionInfo` on `HeaderBody` for both formats. Add getter `header_version_info` that returns that type. Keep getter `protocol_version`, marked deprecated. It converts the stored `header_version_info` into `ProtocolVersion`: major from `highest_supported_major_version`, minor from `self_reported_software_tag`.

Also add:

- `block_body_contains_leios_cert: bool`
- `eb_references_announcement: Option<EbReferencesAnnouncement>`
- `serialization_format: HeaderBodySerdeFormat`, a hidden field that is never serialized. `HeaderBodySerdeFormat` is `Conway` or `Dijkstra`.

The main goal of `serialization_format` is to preserve the CBOR round trip. The CBOR decoder records the format it reads, and the CBOR encoder writes that format back. `serialization_format` reads it, as on `TransactionOutput`. `set_serialization_format` changes it, as `set_prefer_alonzo_format` does on `AuxiliaryData`. The setter leaves the stored new fields alone. Drop the `PartialEq` derive and implement `PartialEq` by hand so equality ignores the format, as on `TransactionOutput`. JSON does not carry the format, so a `Dijkstra` header stays equal to itself after a JSON round trip.

**Constructors.** `new` and `new_headerbody` keep their signatures, convert `ProtocolVersion` into `HeaderVersionInfo`, set the new fields to `false` and `None`, and produce `Conway`. The new `new_dijkstra` takes `HeaderVersionInfo`, the bool, and the optional announcement, and produces `Dijkstra`. This follows `StakeRegistration::new` and `new_with_explicit_deposit`.

**CBOR decoding.** One decoder reads both layouts. It does not need `VersionedBlock.era_code` or a separate Conway `HeaderBody`. Keep the current read path through the version pair, including two VRF certs and both the nested and the inline forms of the operational cert and version pair. Then peek at the next byte without consuming it:

- A bool means `Dijkstra`. Require array length 12 (or an indefinite array), a single `vrf_result`, and nested `operational_cert` and `header_version_info`. Then read the bool and the announcement or `nil`.
- Anything else means `Conway`: end of input for a bare `HeaderBody`, a break in an indefinite array, or the KES signature bytes that follow inside `Header` and `Block`. Set `block_body_contains_leios_cert` to `false` and `eb_references_announcement` to `None`. Leave the definite length unchecked, as today.

The declared length cannot make this choice. The current encoder declares 15 items for a single-VRF header and writes 14, so inside `Header` the KES signature sits where a fifteenth item would be. `is_break_tag` does not fit either, because it fails on a bool.

**CBOR encoding.** Split the encoder by format, as `StakeRegistration` does.

- `Conway`: keep the current encoder. It declares 15 items, writes the operational cert and version pair inline, ends after the version pair, and ignores the two new fields. Real Babbage and Conway headers use 10 items with a nested operational cert and version pair. The Conway fixture in `versioned_block_round_trip_test` starts its header body with `0x8a`. For those headers the decoded value round-trips and the bytes do not. `FixedBlock` still hashes the original header bytes. Real pre-Babbage headers already use the 15-item inline layout.
- `Dijkstra`: write the 12-item layout from `specs/dijkstra/dijkstra.cddl`, with `operational_cert` and `header_version_info` as nested arrays, then the bool and the announcement or `nil`.

**Two VRF certs in Dijkstra format.** `HeaderLeaderCertEnum::NonceAndLeader` stays for old headers. `check_serialization_format` rejects that pair with `Dijkstra` in the setter and the CBOR decoder. The JSON decoder always produces `Conway`, so it needs no check. The constructors always use `VrfResult`. The encoder stays unchecked because `to_bytes` unwraps the serializer result, as in [DIJK-0021](99_DECISIONS.md#dijk-0021).

**JSON.** JSON compatibility is not provided, because JSON uses named fields while CBOR uses numbered fields. See [DIJK-0028](99_DECISIONS.md#dijk-0028). `HeaderBody` JSON uses one shape for both formats: `header_version_info`, with `highest_supported_major_version` and `self_reported_software_tag`, plus `block_body_contains_leios_cert` and `eb_references_announcement`. The old `protocol_version` key is gone, with no serde alias. The bool is required. A missing announcement decodes as `None`.

Keep the derived serde and `JsonSchema` impls and mark `serialization_format` with `#[serde(skip)]`, as on `TransactionOutput`. The format does not affect JSON. JSON decoding gives `Conway`, the same format as `new` and `new_headerbody`. This follows [03 `Transaction`](03_SERIALIZATION_VARIANCE.md#--121-block_transaction-and-21-mempool_transaction), which also falls back to the legacy encoding when JSON carries no format. `Conway` CBOR drops the two new fields, so call `set_serialization_format` with `Dijkstra` before encoding such a header as Dijkstra CBOR.

Imports: `check_len` and `check_len_indefinite` from `crate::serialization::utils`. Relies on [1.1.1.1](#x-1111-vrf_cert), [01 `HeaderVersionInfo`](01_ZERO_CONFLICT.md#x-1112-header_version_info), and 01 `EbReferencesAnnouncement`. Later user: `Header`, then [1. block](#--1-block).

```rust
// rust/src/protocol_types/block/header_body.rs
#[wasm_bindgen]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum HeaderBodySerdeFormat {
    // Used by JSON decoding, which carries no format.
    #[default]
    Conway = 0,
    Dijkstra = 1,
}
```

```rust
// rust/src/protocol_types/block/header_body.rs
#[wasm_bindgen]
#[derive(Clone, Eq, Debug, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct HeaderBody {
    pub(crate) block_number: u32,
    pub(crate) slot: SlotBigNum,
    pub(crate) prev_hash: Option<BlockHash>,
    pub(crate) issuer_vkey: Vkey,
    pub(crate) vrf_vkey: VRFVKey,
    pub(crate) leader_cert: HeaderLeaderCertEnum,
    pub(crate) block_body_size: u32,
    pub(crate) block_body_hash: BlockHash,
    pub(crate) operational_cert: OperationalCert,
    // JSON field rename: old name `protocol_version`, new name `header_version_info`.
    // Inside it, `major` becomes `highest_supported_major_version`
    // and `minor` becomes `self_reported_software_tag`.
    pub(crate) header_version_info: HeaderVersionInfo,
    // The Conway format ignores these two fields in CBOR. JSON always writes them.
    pub(crate) block_body_contains_leios_cert: bool,
    pub(crate) eb_references_announcement: Option<EbReferencesAnnouncement>,
    // Hidden field. Never serialized to CBOR or JSON.
    // Records the decoded CBOR format so that CBOR encoding preserves the round trip.
    #[serde(skip)]
    pub(crate) serialization_format: HeaderBodySerdeFormat,
}

impl_to_from!(HeaderBody);
```

```rust
// rust/src/protocol_types/block/header_body.rs
impl HeaderBody {
    // Checked on every way in, because `to_bytes` unwraps the serializer result.
    pub(crate) fn check_serialization_format(
        leader_cert: &HeaderLeaderCertEnum,
        serialization_format: &HeaderBodySerdeFormat,
    ) -> Result<(), DeserializeError> {
        if *serialization_format == HeaderBodySerdeFormat::Dijkstra
            && matches!(leader_cert, HeaderLeaderCertEnum::NonceAndLeader(_, _))
        {
            return Err(DeserializeFailure::CustomError(String::from(
                "Dijkstra header_body uses a single vrf_result",
            ))
            .into());
        }
        Ok(())
    }
}
```

```rust
// rust/src/protocol_types/block/header_body.rs
    pub fn header_version_info(&self) -> HeaderVersionInfo {
        self.header_version_info.clone()
    }

    /// !!! DEPRECATED !!!
    /// Converts header_version_info into ProtocolVersion.
    /// Use header_version_info instead.
    #[deprecated(note = "Use header_version_info instead")]
    pub fn protocol_version(&self) -> ProtocolVersion {
        ProtocolVersion::new(
            self.header_version_info.highest_supported_major_version(),
            self.header_version_info.self_reported_software_tag(),
        )
    }

    pub fn block_body_contains_leios_cert(&self) -> bool {
        self.block_body_contains_leios_cert
    }

    pub fn eb_references_announcement(&self) -> Option<EbReferencesAnnouncement> {
        self.eb_references_announcement.clone()
    }

    pub fn serialization_format(&self) -> HeaderBodySerdeFormat {
        self.serialization_format.clone()
    }

    /// Changes the format used for CBOR encoding.
    /// The Conway format ignores `block_body_contains_leios_cert` and
    /// `eb_references_announcement`.
    pub fn set_serialization_format(
        &mut self,
        serialization_format: HeaderBodySerdeFormat,
    ) -> Result<(), JsError> {
        Self::check_serialization_format(&self.leader_cert, &serialization_format)?;
        self.serialization_format = serialization_format;
        Ok(())
    }
```

```rust
// rust/src/protocol_types/block/header_body.rs — in both `new` and `new_headerbody`
            header_version_info: HeaderVersionInfo::new(
                protocol_version.major(),
                protocol_version.minor(),
            ),
            block_body_contains_leios_cert: false,
            eb_references_announcement: None,
            serialization_format: HeaderBodySerdeFormat::Conway,
```

```rust
// rust/src/protocol_types/block/header_body.rs
    pub fn new_dijkstra(
        block_number: u32,
        slot: &SlotBigNum,
        prev_hash: Option<BlockHash>,
        issuer_vkey: &Vkey,
        vrf_vkey: &VRFVKey,
        vrf_result: &VRFCert,
        block_body_size: u32,
        block_body_hash: &BlockHash,
        operational_cert: &OperationalCert,
        header_version_info: &HeaderVersionInfo,
        block_body_contains_leios_cert: bool,
        eb_references_announcement: Option<EbReferencesAnnouncement>,
    ) -> Self {
        Self {
            block_number,
            slot: slot.clone(),
            prev_hash,
            issuer_vkey: issuer_vkey.clone(),
            vrf_vkey: vrf_vkey.clone(),
            leader_cert: HeaderLeaderCertEnum::VrfResult(vrf_result.clone()),
            block_body_size,
            block_body_hash: block_body_hash.clone(),
            operational_cert: operational_cert.clone(),
            header_version_info: header_version_info.clone(),
            block_body_contains_leios_cert,
            eb_references_announcement,
            serialization_format: HeaderBodySerdeFormat::Dijkstra,
        }
    }
```

```rust
// rust/src/protocol_types/block/header_body.rs
// Equality ignores `serialization_format`, which JSON does not carry.
impl PartialEq for HeaderBody {
    fn eq(&self, other: &Self) -> bool {
        self.block_number == other.block_number
            && self.slot == other.slot
            && self.prev_hash == other.prev_hash
            && self.issuer_vkey == other.issuer_vkey
            && self.vrf_vkey == other.vrf_vkey
            && self.leader_cert == other.leader_cert
            && self.block_body_size == other.block_body_size
            && self.block_body_hash == other.block_body_hash
            && self.operational_cert == other.operational_cert
            && self.header_version_info == other.header_version_info
            && self.block_body_contains_leios_cert == other.block_body_contains_leios_cert
            && self.eb_references_announcement == other.eb_references_announcement
    }
}
```

```rust
// rust/src/serialization/block/header_body.rs
use crate::serialization::utils::{check_len, check_len_indefinite};
use crate::*;

// `serialization_format` selects the CBOR layout and is not written itself.
impl cbor_event::se::Serialize for HeaderBody {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        match self.serialization_format {
            HeaderBodySerdeFormat::Conway => serialize_as_conway(self, serializer),
            HeaderBodySerdeFormat::Dijkstra => serialize_as_dijkstra(self, serializer),
        }
    }
}

// Keeps the pre-Dijkstra encoder output.
// The Conway format ends after the version pair and ignores
// `block_body_contains_leios_cert` and `eb_references_announcement`.
fn serialize_as_conway<'se, W: Write>(
    body: &HeaderBody,
    serializer: &'se mut Serializer<W>,
) -> cbor_event::Result<&'se mut Serializer<W>> {
    // ... current encoder body with `self` renamed to `body`, then: ...
    body.header_version_info
        .serialize_as_embedded_group(serializer)?;
    Ok(serializer)
}

// The 12-item layout from specs/dijkstra/dijkstra.cddl.
fn serialize_as_dijkstra<'se, W: Write>(
    body: &HeaderBody,
    serializer: &'se mut Serializer<W>,
) -> cbor_event::Result<&'se mut Serializer<W>> {
    serializer.write_array(cbor_event::Len::Len(12))?;
    body.block_number.serialize(serializer)?;
    body.slot.serialize(serializer)?;
    match &body.prev_hash {
        Some(x) => x.serialize(serializer),
        None => serializer.write_special(CBORSpecial::Null),
    }?;
    body.issuer_vkey.serialize(serializer)?;
    body.vrf_vkey.serialize(serializer)?;
    match &body.leader_cert {
        HeaderLeaderCertEnum::VrfResult(vrf_cert) => {
            vrf_cert.serialize(serializer)?;
        }
        // Unreachable through the public API: `check_serialization_format`
        // rejects this pair. No error here, because `to_bytes` would panic.
        HeaderLeaderCertEnum::NonceAndLeader(nonce_vrf, leader_vrf) => {
            nonce_vrf.serialize(serializer)?;
            leader_vrf.serialize(serializer)?;
        }
    }
    body.block_body_size.serialize(serializer)?;
    body.block_body_hash.serialize(serializer)?;
    body.operational_cert.serialize(serializer)?;
    body.header_version_info.serialize(serializer)?;
    body.block_body_contains_leios_cert.serialize(serializer)?;
    match &body.eb_references_announcement {
        Some(x) => x.serialize(serializer),
        None => serializer.write_special(CBORSpecial::Null),
    }?;
    Ok(serializer)
}
```

```rust
// rust/src/serialization/block/header_body.rs
// Only the Dijkstra layout puts a bool (0xf4 or 0xf5) after the version pair.
// End of input, a break, or the KES signature that follows inside `Header`
// all mean Conway. The declared length is not used here, because the old
// encoder declares 15 items and writes 14.
fn next_is_bool<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<bool, DeserializeError> {
    let buf = raw
        .as_mut_ref()
        .fill_buf()
        .map_err(|err| DeserializeFailure::IoError(err.to_string()))?;
    Ok(matches!(buf.first(), Some(0xf4) | Some(0xf5)))
}

impl Deserialize for HeaderBody {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            let ret = Self::deserialize_as_embedded_group(raw, len)?;
            check_len_indefinite(raw, len)?;
            Ok(ret)
        })()
        .map_err(|e| e.annotate("HeaderBody"))
    }
}

impl DeserializeEmbeddedGroup for HeaderBody {
    fn deserialize_as_embedded_group<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
        len: cbor_event::Len,
    ) -> Result<Self, DeserializeError> {
        // ... block_number through block_body_hash, unchanged ...
        let nested_operational_cert = raw.cbor_type()? == CBORType::Array;
        let operational_cert = (|| -> Result<_, DeserializeError> {
            if nested_operational_cert {
                Ok(OperationalCert::deserialize(raw)?)
            } else {
                Ok(OperationalCert::deserialize_as_embedded_group(raw, len)?)
            }
        })()
        .map_err(|e| e.annotate("operational_cert"))?;
        let nested_version_info = raw.cbor_type()? == CBORType::Array;
        let header_version_info = (|| -> Result<_, DeserializeError> {
            if nested_version_info {
                Ok(HeaderVersionInfo::deserialize(raw)?)
            } else {
                Ok(HeaderVersionInfo::deserialize_as_embedded_group(raw, len)?)
            }
        })()
        .map_err(|e| e.annotate("header_version_info"))?;

        let (block_body_contains_leios_cert, eb_references_announcement, serialization_format) =
            if next_is_bool(raw)? {
                check_len(len, 12, "Dijkstra header_body")?;
                Self::check_serialization_format(&leader_cert, &HeaderBodySerdeFormat::Dijkstra)?;
                if !nested_operational_cert || !nested_version_info {
                    return Err(DeserializeFailure::CustomError(String::from(
                        "Dijkstra header_body needs nested operational_cert and header_version_info",
                    ))
                    .into());
                }
                let block_body_contains_leios_cert =
                    bool::deserialize(raw).map_err(|e| {
                        DeserializeError::from(e).annotate("block_body_contains_leios_cert")
                    })?;
                let eb_references_announcement = (|| -> Result<_, DeserializeError> {
                    Ok(match raw.cbor_type()? != CBORType::Special {
                        true => Some(EbReferencesAnnouncement::deserialize(raw)?),
                        false => {
                            if raw.special()? != CBORSpecial::Null {
                                return Err(DeserializeFailure::ExpectedNull.into());
                            }
                            None
                        }
                    })
                })()
                .map_err(|e| e.annotate("eb_references_announcement"))?;
                (
                    block_body_contains_leios_cert,
                    eb_references_announcement,
                    HeaderBodySerdeFormat::Dijkstra,
                )
            } else {
                (false, None, HeaderBodySerdeFormat::Conway)
            };

        Ok(HeaderBody {
            // ... block_number through operational_cert, unchanged ...
            header_version_info,
            block_body_contains_leios_cert,
            eb_references_announcement,
            serialization_format,
        })
    }
}
```

Land [1.1.1.1](#x-1111-vrf_cert), 01 `HeaderVersionInfo`, and 01 `EbReferencesAnnouncement` first.

---

## [ ] 1. block

Status: UNVERIFIED PROPOSAL

CHANGES.md: [1. block](../CHANGES.md#1-block).

See previous decisions: [DIJK-0014](99_DECISIONS.md#dijk-0014), [DIJK-0027](99_DECISIONS.md#dijk-0027).

CHANGES.md kind: **CHANGING**. Conway `block` is a 5-tuple. Dijkstra `block` is a 2-tuple. The four Conway body fields are **REPLACED** by `block_body`. `transaction_index` is **REMOVING**.

Conway CDDL:

```
block =
  [ header
  , transaction_bodies       : [* transaction_body]
  , transaction_witness_sets : [* transaction_witness_set]
  , auxiliary_data_set       : {* transaction_index => auxiliary_data}
  , invalid_transactions     : [* transaction_index]
  ]
```

Dijkstra CDDL:

```
block = [header, block_body]
```

Keep this entry. [01 `block_body`](01_ZERO_CONFLICT.md#x-12-block_body) defines the new body type and leaves `Block` unchanged. [03](03_SERIALIZATION_VARIANCE.md#--121-block_transaction-and-21-mempool_transaction) updates `Transaction` encodings. Neither replaces the `Block` 5-tuple. A Conway block starts with `header` then `transaction_bodies`, an array of bodies. A Dijkstra block starts with `header` then `block_body`, a 3-array. The current decoder reads five Conway fields and cannot parse the 2-tuple. A Dijkstra decoder that expects `block_body` cannot parse the Conway 5-tuple. CHANGES.md [2. transaction](../CHANGES.md#2-transaction) stays out: [03](03_SERIALIZATION_VARIANCE.md#--121-block_transaction-and-21-mempool_transaction) already covers the transaction encodings.

`transaction_index` is `type TransactionIndex = u32` in `rust/src/lib.rs`. It also indexes `TransactionInput`. Keep that alias for input indexes. Drop its block-level use: `AuxiliaryDataSet`, `TransactionIndexes`, and `invalid_transactions`.

Folder: existing modules. Edit:

- `rust/src/protocol_types/block/block.rs`
- `rust/src/serialization/block/block.rs`
- `rust/src/protocol_types/block/fixed_block.rs`
- `rust/src/serialization/block/fixed_block.rs`
- `rust/src/protocol_types/block/versioned_block.rs`
- `rust/src/serialization/block/versioned_block.rs`
- `rust/src/protocol_types/block/fixed_versioned_block.rs`
- `rust/src/serialization/block/fixed_versioned_block.rs`

Current `Block` stores `header`, `transaction_bodies`, `transaction_witness_sets`, `auxiliary_data_set`, and `invalid_transactions`. Serialize writes array length 5. Deserialize reads those five fields. `invalid_transactions` may be omitted when the array length is 4.

Replace those body fields with `block_body: BlockBody`. Serialize array length 2: header, then body. Deserialize the same two fields.

`FixedBlock` today mirrors the Conway 5-tuple and hashes the header bytes. Point it at the Dijkstra body the same way, and keep header-byte hashing.

`VersionedBlock` is `[era_code, block]`. `VersionedBlock.era()` maps `era_code` 0–1 Byron, 2 Shelley, 3 Allegra, 4 Mary, 5 Alonzo, 6 Babbage, 7 Conway. Those are era indexes, not protocol majors. Conway era is 7. Add a Dijkstra `BlockEra` arm at era code 8. CHANGES.md [2.2.8.2.1](../CHANGES.md#22821-major_protocol_version) names protocol major 13. That major is not this `era_code`. Keep the current Conway `Block` codec for era 7 and earlier Shelley-family eras. Decode Dijkstra blocks with the new 2-tuple. Both block forms share `Header` and `HeaderBody`. The shared `HeaderBody` decoder from [1.1.1 header_body](#--111-header_body) detects the header format itself, so `era_code` selects only the block form.

Imports: none beyond `crate::*`. Relies on [1.1.1 header_body](#--111-header_body) and 01 `BlockBody`. `BlockBody` reads and writes each transaction in the `block_transaction` form through `BlockTransactions`, so this entry does not depend on the 03 `Transaction` formats. Later user: chain-sync and block tools.

```rust
// rust/src/protocol_types/block/block.rs
pub struct Block {
    pub(crate) header: Header,
    // JSON field change: old names `transaction_bodies`, `transaction_witness_sets`,
    // `auxiliary_data_set`, and `invalid_transactions`; new name `block_body`.
    pub(crate) block_body: BlockBody,
}
```

```rust
// rust/src/protocol_types/block/block.rs
    pub fn header(&self) -> Header {
        self.header.clone()
    }

    pub fn block_body(&self) -> BlockBody {
        self.block_body.clone()
    }

    pub fn new(header: &Header, block_body: &BlockBody) -> Self {
        Self {
            header: header.clone(),
            block_body: block_body.clone(),
        }
    }
```

```rust
// rust/src/serialization/block/block.rs
        serializer.write_array(cbor_event::Len::Len(2))?;
        self.header.serialize(serializer)?;
        self.block_body.serialize(serializer)?;
```

```rust
// rust/src/serialization/block/block.rs
            let header = Header::deserialize(raw)?;
            let block_body = BlockBody::deserialize(raw)?;
            Ok(Block { header, block_body })
```

```rust
// rust/src/protocol_types/block/fixed_block.rs
pub struct FixedBlock {
    pub(crate) header: Header,
    pub(crate) block_body: BlockBody,
    pub(crate) block_hash: BlockHash,
}
```

```rust
// rust/src/serialization/block/fixed_block.rs
        let header = Header::deserialize(raw)?;
        let block_body = BlockBody::deserialize(raw)?;
```

Keep header-byte hashing. Point `FixedVersionedBlock` at the matching `FixedBlock` form for the era.

```rust
// rust/src/protocol_types/block/versioned_block.rs
pub enum BlockEra {
    Byron,
    Shelley,
    Allegra,
    Mary,
    Alonzo,
    Babbage,
    Conway,
    Dijkstra,
    Unknown,
}

pub enum VersionedBlockInner {
    Conway(ConwayBlock),
    Dijkstra(Block),
}

pub struct VersionedBlock {
    pub(crate) era_code: u32,
    pub(crate) block: VersionedBlockInner,
}
```

```rust
// rust/src/protocol_types/block/versioned_block.rs
        match self.era_code {
            0 | 1 => BlockEra::Byron,
            2 => BlockEra::Shelley,
            3 => BlockEra::Allegra,
            4 => BlockEra::Mary,
            5 => BlockEra::Alonzo,
            6 => BlockEra::Babbage,
            7 => BlockEra::Conway,
            8 => BlockEra::Dijkstra,
            _ => BlockEra::Unknown,
        }
```

```rust
// rust/src/serialization/block/versioned_block.rs
        let era_code = u32::deserialize(raw)?;
        let block = if era_code == 8 {
            VersionedBlockInner::Dijkstra(Block::deserialize(raw)?)
        } else {
            VersionedBlockInner::Conway(ConwayBlock::deserialize(raw)?)
        };
```

Keep the current Conway `Block` struct and codec under a distinct name, for example `ConwayBlock`, so era 7 `VersionedBlock` still parses. `VersionedBlock.block` then needs an enum or two stored forms. That is the era split this entry requires.

Land [1.1.1](#--111-header_body) and 01 `BlockBody` first.

CHANGES.md [3. Removed types](../CHANGES.md#3-removed-types) lists `transaction` and `transaction_index` among removed names. `transaction` is covered by [03](03_SERIALIZATION_VARIANCE.md#--121-block_transaction-and-21-mempool_transaction). `transaction_index` as a block field is this entry.

---

## [ ] 2.2.2.1 account_registration_cert

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.2.1 account_registration_cert](../CHANGES.md#2221-account_registration_cert).

CHANGES.md kind: **REMOVING**. Conway `(0, stake_credential)`.

Conway CDDL:

```
account_registration_cert = (0, stake_credential)
```

Dijkstra CDDL: no `account_registration_cert` rule. Deposit registration stays `(7, stake_credential, coin)`.

Keep this entry. Current `StakeRegistration` uses tag 0 when `coin` is `None`, and tag 7 when `coin` is `Some`. `StakeRegistration::new` builds the tag-0 form. Deserialize accepts `CertificateIndexNames::StakeRegistrationLegacy = 0`. After removal, tag 0 fails. Tag 7 still parses.

Folder: existing modules. Edit:

- `rust/src/protocol_types/certificates/stake_registration.rs`
- `rust/src/serialization/certificates/stake_registration.rs`
- `rust/src/serialization/map_names/certificate_index_names.rs`
- `rust/src/serialization/certificates/certificate.rs`
- `rust/src/protocol_types/certificates/certificate.rs`

Drop the legacy serialize and deserialize paths. Require `coin` on Dijkstra encode and decode. `StakeRegistration::new` currently sets `coin: None`. Change it to require a deposit, or remove it and keep `new_with_explicit_deposit`. Keep `new_reg_cert`, which already requires `coin`.

`CertificateEnum::StakeRegistration` can stay as the in-memory variant for tag 7. Comments that treat tag 0 and tag 7 as the same certificate must change.

Imports: none beyond `crate::*`. Relies on existing `Credential` and `Coin`. Later user: [2.2.2 certificates](#--222-certificates).

```rust
// rust/src/serialization/certificates/stake_registration.rs
impl cbor_event::se::Serialize for StakeRegistration {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serialize_as_conway(self, serializer)
    }
}
```

```rust
// rust/src/serialization/certificates/stake_registration.rs
        match index_enum {
            Some(CertificateIndexNames::StakeRegistrationConway) => {
                deserialize_conway(raw, cert_index, len)
            }
            _ => Err(DeserializeFailure::FixedValuesMismatch {
                found: Key::Uint(cert_index),
                expected: vec![Key::OptUint(
                    CertificateIndexNames::StakeRegistrationConway.to_u64(),
                )],
            })
            .map_err(|e| DeserializeError::from(e).annotate("cert_index")),
        }
```

Historical Conway transactions that carry tag 0 need the current legacy decoder. Keep that path on a Conway-era transaction decode if the library still reads those bytes. A Dijkstra certificate decoder rejects tag 0.

---

## [ ] 2.2.2.2 account_unregistration_cert

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.2.2 account_unregistration_cert](../CHANGES.md#2222-account_unregistration_cert).

CHANGES.md kind: **REMOVING**. Conway `(1, stake_credential)`.

Conway CDDL:

```
account_unregistration_cert = (1, stake_credential)
```

Dijkstra CDDL: no `account_unregistration_cert` rule. Deposit unregistration stays `(8, stake_credential, coin)`.

Keep this entry. Same split as tag 0. `StakeDeregistration` serializes tag 1 when `coin` is `None`, and tag 8 when `coin` is `Some`. `StakeDeregistration::new` builds the tag-1 form. Deserialize accepts `StakeDeregistrationLegacy = 1`. After removal, tag 1 fails. Tag 8 still parses.

Folder: existing modules. Edit:

- `rust/src/protocol_types/certificates/stake_deregistration.rs`
- `rust/src/serialization/certificates/stake_deregistration.rs`
- `rust/src/serialization/map_names/certificate_index_names.rs`
- `rust/src/serialization/certificates/certificate.rs`
- `rust/src/protocol_types/certificates/certificate.rs`

Drop the legacy serialize and deserialize paths. Require `coin`. Keep `new_unreg_cert`, which already requires `coin`.

Imports: none beyond `crate::*`. Relies on existing `Credential` and `Coin`. Later user: [2.2.2 certificates](#--222-certificates).

Apply the same serialize and decode cut as [2.2.2.1](#--2221-account_registration_cert), with Conway tag 8.

Historical Conway tag 1 stays on a Conway-era decoder if the library still reads those bytes. A Dijkstra certificate decoder rejects tag 1.

---

## [ ] 2.2.2 certificates

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.2 certificates](../CHANGES.md#222-certificates).

CHANGES.md kind: **CHANGING**. The `certificate` union drops two variants. Remaining tags 2–4 and 7–18 stay.

Conway CDDL starts the union with:

```
certificate =
  [  account_registration_cert
  // account_unregistration_cert
  // delegation_to_stake_pool_cert
  ...
  ]
```

Dijkstra CDDL starts with:

```
certificate =
  [  delegation_to_stake_pool_cert
  // pool_registration_cert
  // pool_retirement_cert
  // account_registration_deposit_cert
  // account_unregistration_deposit_cert
  ...
  ]
```

Keep this entry. [2.2.2.1](#--2221-account_registration_cert) and [2.2.2.2](#--2222-account_unregistration_cert) drop the two cert types. This entry drops those arms from the union decoder and from `CertificateIndexNames`. A Conway certificate list that contains tag 0 or tag 1 fails Dijkstra decode. Tags 2–4 and 7–18 stay. CHANGES.md [2.2.2.3 pool_registration_cert](../CHANGES.md#2223-pool_registration_cert) stays out: the cert tag stays, and [02 `pool_params`](02_COMPATIBLE_EXPAND.md#--22231-pool_params) already expands the nested tuple.

Folder: existing modules. Edit:

- `rust/src/serialization/certificates/certificate.rs`
- `rust/src/serialization/map_names/certificate_index_names.rs`
- `rust/src/protocol_types/certificates/certificate.rs`

Current `DeserializeEmbeddedGroup for CertificateEnum` maps `StakeRegistrationLegacy` and `StakeDeregistrationLegacy` onto the same enums as the Conway deposit certs. Remove those two match arms. Unknown tags already fail as `UnknownKey`. After the names leave `CertificateIndexNames`, tags 0 and 1 take that path.

Leave `CertificateKind::StakeRegistration` and `StakeDeregistration`. They still name the deposit certs.

Imports: none beyond `crate::*`. Relies on [2.2.2.1](#--2221-account_registration_cert) and [2.2.2.2](#--2222-account_unregistration_cert). Later user: `Certificates` on `TransactionBody` key 4.

```rust
// rust/src/serialization/certificates/certificate.rs
            CertificateIndexNames::StakeRegistrationConway => {
                Ok(CertificateEnum::StakeRegistration(
                    StakeRegistration::deserialize_as_embedded_group(raw, len)?,
                ))
            }
            CertificateIndexNames::StakeDeregistrationConway => {
                Ok(CertificateEnum::StakeDeregistration(
                    StakeDeregistration::deserialize_as_embedded_group(raw, len)?,
                ))
            }
```

Land [2.2.2.1](#--2221-account_registration_cert) and [2.2.2.2](#--2222-account_unregistration_cert) first.

CHANGES.md [3. Removed types](../CHANGES.md#3-removed-types) lists these two cert names. This entry and the two child entries cover those rows.

---

## [ ] 2.2.3.2 sub_transaction_body

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.3.2 sub_transaction_body](../CHANGES.md#2232-sub_transaction_body).

CHANGES.md kind: **ADDING**. Subset of `transaction_body`. Required keys: 0 (`set<transaction_input>`), 1 (`[* transaction_output]`). Optional keys: 3, 4, 5, 7, 8, 9, 11, 14 (`guards`), 15, 18, 19, 20, 21, 22, 24, 25, 26.

Absent vs top-level body: fee (2), collateral (13), collateral return (16), total collateral (17), `sub_transactions` (23), `starting_account_balance_intervals` (27).

Conway CDDL: no `sub_transaction_body` rule.

Dijkstra CDDL:

```
sub_transaction_body =
  {   0  : set<transaction_input>
  ,   1  : [* transaction_output]
  , ? 3  : slot
  , ? 4  : certificates
  , ? 5  : withdrawals
  , ? 7  : auxiliary_data_hash
  , ? 8  : slot
  , ? 9  : mint
  , ? 11 : script_data_hash
  , ? 14 : guards
  , ? 15 : network_id
  , ? 18 : nonempty_set<transaction_input>
  , ? 19 : voting_procedures
  , ? 20 : proposal_procedures
  , ? 21 : coin
  , ? 22 : positive_coin
  , ? 24 : required_top_level_guards
  , ? 25 : direct_deposits
  , ? 26 : account_balance_intervals
  }
```

Keep this entry. 01 omitted it because key 14 is `guards`, and `Guards` is a 02 proposal. Current `TransactionBody` requires fee key 2 and stores `required_signers`. A sub-transaction body with no fee fails that decoder. A top-level body with a fee is the wrong map for this type. Defining `SubTransactionBody` is a new type. Wiring key 23 onto `TransactionBody` is [2.2.3](#--223-sub_transactions).

Folder: new modules beside `transaction_body`. New files:

- `rust/src/protocol_types/sub_transaction_body.rs`
- `rust/src/serialization/sub_transaction_body.rs`

Register in `rust/src/protocol_types/mod.rs`:

```rust
mod sub_transaction_body;
pub use sub_transaction_body::*;
```

Register in `rust/src/serialization/mod.rs`:

```rust
mod sub_transaction_body;
```

Follow the `TransactionBody` map codec in `rust/src/serialization/transaction_body.rs`. Require keys 0 and 1. Key 0 is `set<transaction_input>`, so an empty input set is valid. Reject keys 2, 13, 16, 17, 23, and 27 as unknown. Store key 14 as `Option<Guards>`. Map key 21 to `current_treasury_value` and key 22 to `donation`, same as `TransactionBody`. Store keys 24–26 as the 01 map types.

Imports: `use crate::*;`. Relies on [02 `guards`](02_COMPATIBLE_EXPAND.md#x-221-guards), 01 `RequiredTopLevelGuards`, `DirectDeposits`, and `AccountBalanceIntervals`, and existing input, output, cert, withdrawal, mint, and governance types. Later user: [2.2.3.1 sub_transaction](#--2231-sub_transaction).

```rust
// rust/src/protocol_types/sub_transaction_body.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Eq, PartialEq, Debug, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct SubTransactionBody {
    pub(crate) inputs: TransactionInputs,
    pub(crate) outputs: TransactionOutputs,
    pub(crate) ttl: Option<SlotBigNum>,
    pub(crate) certs: Option<Certificates>,
    pub(crate) withdrawals: Option<Withdrawals>,
    pub(crate) auxiliary_data_hash: Option<AuxiliaryDataHash>,
    pub(crate) validity_start_interval: Option<SlotBigNum>,
    pub(crate) mint: Option<Mint>,
    pub(crate) script_data_hash: Option<ScriptDataHash>,
    pub(crate) guards: Option<Guards>,
    pub(crate) network_id: Option<NetworkId>,
    pub(crate) reference_inputs: Option<TransactionInputs>,
    pub(crate) voting_procedures: Option<VotingProcedures>,
    pub(crate) voting_proposals: Option<VotingProposals>,
    pub(crate) donation: Option<Coin>,
    pub(crate) current_treasury_value: Option<Coin>,
    pub(crate) required_top_level_guards: Option<RequiredTopLevelGuards>,
    pub(crate) direct_deposits: Option<DirectDeposits>,
    pub(crate) account_balance_intervals: Option<AccountBalanceIntervals>,
}
```

Add `new(inputs, outputs)`, getters, and setters in the same pattern as `TransactionBody`.

```rust
// rust/src/protocol_types/sub_transaction_body.rs
impl_to_from!(SubTransactionBody);

#[wasm_bindgen]
impl SubTransactionBody {
    pub fn new(inputs: &TransactionInputs, outputs: &TransactionOutputs) -> Self {
        Self {
            inputs: inputs.clone(),
            outputs: outputs.clone(),
            ttl: None,
            certs: None,
            withdrawals: None,
            auxiliary_data_hash: None,
            validity_start_interval: None,
            mint: None,
            script_data_hash: None,
            guards: None,
            network_id: None,
            reference_inputs: None,
            voting_procedures: None,
            voting_proposals: None,
            donation: None,
            current_treasury_value: None,
            required_top_level_guards: None,
            direct_deposits: None,
            account_balance_intervals: None,
        }
    }

    pub fn inputs(&self) -> TransactionInputs {
        self.inputs.clone()
    }
    pub fn outputs(&self) -> TransactionOutputs {
        self.outputs.clone()
    }
    pub fn ttl_bignum(&self) -> Option<SlotBigNum> {
        self.ttl.clone()
    }
    pub fn set_ttl(&mut self, ttl: &SlotBigNum) {
        self.ttl = Some(ttl.clone());
    }
    pub fn certs(&self) -> Option<Certificates> {
        self.certs.clone()
    }
    pub fn set_certs(&mut self, certs: &Certificates) {
        self.certs = Some(certs.clone());
    }
    pub fn withdrawals(&self) -> Option<Withdrawals> {
        self.withdrawals.clone()
    }
    pub fn set_withdrawals(&mut self, withdrawals: &Withdrawals) {
        self.withdrawals = Some(withdrawals.clone());
    }
    pub fn auxiliary_data_hash(&self) -> Option<AuxiliaryDataHash> {
        self.auxiliary_data_hash.clone()
    }
    pub fn set_auxiliary_data_hash(&mut self, auxiliary_data_hash: &AuxiliaryDataHash) {
        self.auxiliary_data_hash = Some(auxiliary_data_hash.clone());
    }
    pub fn validity_start_interval_bignum(&self) -> Option<SlotBigNum> {
        self.validity_start_interval.clone()
    }
    pub fn set_validity_start_interval_bignum(&mut self, validity_start_interval: &SlotBigNum) {
        self.validity_start_interval = Some(validity_start_interval.clone());
    }
    pub fn mint(&self) -> Option<Mint> {
        self.mint.clone()
    }
    pub fn set_mint(&mut self, mint: &Mint) {
        self.mint = Some(mint.clone());
    }
    pub fn script_data_hash(&self) -> Option<ScriptDataHash> {
        self.script_data_hash.clone()
    }
    pub fn set_script_data_hash(&mut self, script_data_hash: &ScriptDataHash) {
        self.script_data_hash = Some(script_data_hash.clone());
    }
    pub fn guards(&self) -> Option<Guards> {
        self.guards.clone()
    }
    pub fn set_guards(&mut self, guards: &Guards) {
        self.guards = Some(guards.clone());
    }
    pub fn network_id(&self) -> Option<NetworkId> {
        self.network_id.clone()
    }
    pub fn set_network_id(&mut self, network_id: &NetworkId) {
        self.network_id = Some(network_id.clone());
    }
    pub fn reference_inputs(&self) -> Option<TransactionInputs> {
        self.reference_inputs.clone()
    }
    pub fn set_reference_inputs(&mut self, reference_inputs: &TransactionInputs) {
        self.reference_inputs = Some(reference_inputs.clone());
    }
    pub fn voting_procedures(&self) -> Option<VotingProcedures> {
        self.voting_procedures.clone()
    }
    pub fn set_voting_procedures(&mut self, voting_procedures: &VotingProcedures) {
        self.voting_procedures = Some(voting_procedures.clone());
    }
    pub fn voting_proposals(&self) -> Option<VotingProposals> {
        self.voting_proposals.clone()
    }
    pub fn set_voting_proposals(&mut self, voting_proposals: &VotingProposals) {
        self.voting_proposals = Some(voting_proposals.clone());
    }
    pub fn donation(&self) -> Option<Coin> {
        self.donation.clone()
    }
    pub fn set_donation(&mut self, donation: &Coin) {
        self.donation = Some(donation.clone());
    }
    pub fn current_treasury_value(&self) -> Option<Coin> {
        self.current_treasury_value.clone()
    }
    pub fn set_current_treasury_value(&mut self, current_treasury_value: &Coin) {
        self.current_treasury_value = Some(current_treasury_value.clone());
    }
    pub fn required_top_level_guards(&self) -> Option<RequiredTopLevelGuards> {
        self.required_top_level_guards.clone()
    }
    pub fn set_required_top_level_guards(&mut self, required_top_level_guards: &RequiredTopLevelGuards) {
        self.required_top_level_guards = Some(required_top_level_guards.clone());
    }
    pub fn direct_deposits(&self) -> Option<DirectDeposits> {
        self.direct_deposits.clone()
    }
    pub fn set_direct_deposits(&mut self, direct_deposits: &DirectDeposits) {
        self.direct_deposits = Some(direct_deposits.clone());
    }
    pub fn account_balance_intervals(&self) -> Option<AccountBalanceIntervals> {
        self.account_balance_intervals.clone()
    }
    pub fn set_account_balance_intervals(&mut self, account_balance_intervals: &AccountBalanceIntervals) {
        self.account_balance_intervals = Some(account_balance_intervals.clone());
    }
}
```

The serialize map length counts keys 0 and 1 plus each present optional key. Deserialize uses the same duplicate-key and unknown-key pattern as `TransactionBody`, and fails if key 0 or key 1 is missing. Do not require fee. A later builder can wrap this type the same way `TransactionBuilder` wraps `TransactionBody`. This entry does not add that builder.

Land [02 `guards`](02_COMPATIBLE_EXPAND.md#x-221-guards) and the 01 maps for keys 24–26 first. Leave `TransactionBody` unchanged in this entry.

---

## [ ] 2.2.3.1 sub_transaction

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.3.1 sub_transaction](../CHANGES.md#2231-sub_transaction).

CHANGES.md kind: **ADDING**. Nested transaction. No `is_valid` flag.

Conway CDDL: no `sub_transaction` rule.

Dijkstra CDDL:

```
sub_transaction =
  [sub_transaction_body, transaction_witness_set, auxiliary_data/ nil]
```

Keep this entry. Existing `Transaction` lives in `rust/src/lib.rs`. Its codec in `rust/src/serialization/general.rs` writes a 4-tuple with `is_valid`. A sub-transaction has a different body type and no flag. Reusing `Transaction` would accept or emit the wrong tuple. Defining `SubTransaction` is a new type.

Land the existing `TransactionWitnessSet` codec first. This type stores that set. The [2.3](#--23-transaction_witness_set) duplicate reject can land after this type, because decode of the set stays on the existing witness-set codec until that entry lands.

Folder: new modules. New files:

- `rust/src/protocol_types/sub_transaction.rs`
- `rust/src/serialization/sub_transaction.rs`

Register beside the sub-transaction body modules.

Imports: `use crate::*;`. Relies on [2.2.3.2](#--2232-sub_transaction_body) and existing `TransactionWitnessSet` and `AuxiliaryData`. Witness and aux Dijkstra changes apply through those existing types. Later user: [2.2.3 sub_transactions](#--223-sub_transactions).

```rust
// rust/src/protocol_types/sub_transaction.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Eq, PartialEq, Debug, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct SubTransaction {
    body: SubTransactionBody,
    witness_set: TransactionWitnessSet,
    auxiliary_data: Option<AuxiliaryData>,
}

impl_to_from!(SubTransaction);

#[wasm_bindgen]
impl SubTransaction {
    pub fn body(&self) -> SubTransactionBody {
        self.body.clone()
    }

    pub fn witness_set(&self) -> TransactionWitnessSet {
        self.witness_set.clone()
    }

    pub fn auxiliary_data(&self) -> Option<AuxiliaryData> {
        self.auxiliary_data.clone()
    }

    pub fn new(
        body: &SubTransactionBody,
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
// rust/src/serialization/sub_transaction.rs
use crate::*;

impl cbor_event::se::Serialize for SubTransaction {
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

impl Deserialize for SubTransaction {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            let body = SubTransactionBody::deserialize(raw)?;
            let witness_set = TransactionWitnessSet::deserialize(raw)?;
            let auxiliary_data = match raw.cbor_type()? != CBORType::Special {
                true => Some(AuxiliaryData::deserialize(raw)?),
                false => {
                    if raw.special()? != CBORSpecial::Null {
                        return Err(DeserializeFailure::ExpectedNull.into());
                    }
                    None
                }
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
        .map_err(|e| e.annotate("SubTransaction"))
    }
}
```

Land [2.2.3.2](#--2232-sub_transaction_body) first. Leave `Transaction` unchanged.

---

## [ ] 2.2.3 sub_transactions

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.3 sub_transactions](../CHANGES.md#223-sub_transactions).

CHANGES.md kind: **ADDING**. `sub_transactions = nonempty_oset<sub_transaction>`

Conway CDDL: no `sub_transactions` rule. Top-level `transaction_body` has no key 23.

Dijkstra CDDL:

```
sub_transactions = nonempty_oset<sub_transaction>

nonempty_oset<a0> = #6.258([+ a0])/ [+ a0]
```

and `transaction_body` gains `? 23 : sub_transactions`.

Keep this entry. Defining `SubTransactions` is a new ordered set. Adding optional key 23 edits existing `TransactionBody`. Current body decode treats key 23 as unknown and fails. A Conway body omits key 23 and still parses after the decoder accepts that key. An empty set is invalid.

[02 `transaction_body`](02_COMPATIBLE_EXPAND.md#x-22-transaction_body) adds keys 24–27 only. Key 23 stayed out of that entry.

Folder: new collection modules, then edit the body.

- `rust/src/protocol_types/sub_transactions.rs`
- `rust/src/serialization/sub_transactions.rs`
- `rust/src/protocol_types/transaction_body.rs`
- `rust/src/serialization/transaction_body.rs`

Use the tagged or untagged set wire form. Keep insertion order. Reject an empty list. Reject a duplicate `SubTransaction`. Current `Certificates` decode in `rust/src/serialization/certificates/certificates_collection.rs` allows an empty list and drops duplicates through `from_vec`. Do not copy those two behaviors. `nonempty_oset` forbids both.

Imports: `use crate::*;`. Relies on [2.2.3.1](#--2231-sub_transaction). Later user: top-level Dijkstra `TransactionBody` key 23. Sub-transaction bodies cannot carry key 23.

```rust
// rust/src/protocol_types/sub_transactions.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Debug, Default)]
pub struct SubTransactions {
    pub(crate) txs: Vec<SubTransaction>,
    pub(crate) cbor_set_type: CborSetType,
}

impl_to_from!(SubTransactions);
impl_vec_wrapper!(SubTransactions, SubTransaction, txs);

impl NoneOrEmpty for SubTransactions {
    fn is_none_or_empty(&self) -> bool {
        self.txs.is_empty()
    }
}

#[wasm_bindgen]
impl SubTransactions {
    pub fn new() -> Self {
        Self {
            txs: Vec::new(),
            cbor_set_type: CborSetType::Tagged,
        }
    }

    pub fn len(&self) -> usize {
        self.txs.len()
    }

    pub fn get(&self, index: usize) -> SubTransaction {
        self.txs[index].clone()
    }

    pub fn add(&mut self, elem: &SubTransaction) -> bool {
        if self.txs.iter().any(|existing| existing == elem) {
            false
        } else {
            self.txs.push(elem.clone());
            true
        }
    }

    pub(crate) fn get_set_type(&self) -> CborSetType {
        self.cbor_set_type.clone()
    }

    pub(crate) fn set_set_type(&mut self, cbor_set_type: CborSetType) {
        self.cbor_set_type = cbor_set_type;
    }
}

impl PartialEq for SubTransactions {
    fn eq(&self, other: &Self) -> bool {
        self.txs == other.txs
    }
}

impl Eq for SubTransactions {}

impl serde::Serialize for SubTransactions {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.txs.serialize(serializer)
    }
}

impl<'de> serde::de::Deserialize<'de> for SubTransactions {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let vec = <Vec<SubTransaction> as serde::de::Deserialize>::deserialize(deserializer)?;
        if vec.is_empty() {
            return Err(serde::de::Error::custom("sub_transactions must be nonempty"));
        }
        let mut txs = Self::new();
        for tx in vec {
            if !txs.add(&tx) {
                return Err(serde::de::Error::custom("duplicate SubTransaction"));
            }
        }
        Ok(txs)
    }
}

impl JsonSchema for SubTransactions {
    fn schema_name() -> String {
        String::from("SubTransactions")
    }
    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        Vec::<SubTransaction>::json_schema(gen)
    }
    fn is_referenceable() -> bool {
        Vec::<SubTransaction>::is_referenceable()
    }
}
```

```rust
// rust/src/serialization/sub_transactions.rs
use crate::serialization::utils::{is_break_tag, skip_set_tag};
use crate::*;

impl cbor_event::se::Serialize for SubTransactions {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        if self.get_set_type() == CborSetType::Tagged {
            serializer.write_tag(258)?;
        }
        serializer.write_array(cbor_event::Len::Len(self.len() as u64))?;
        for element in &self.txs {
            element.serialize(serializer)?;
        }
        Ok(serializer)
    }
}

impl Deserialize for SubTransactions {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        let has_set_tag = skip_set_tag(raw)?;
        let mut arr = Vec::new();
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            while match len {
                cbor_event::Len::Len(n) => arr.len() < n as usize,
                cbor_event::Len::Indefinite => true,
            } {
                if is_break_tag(raw, "SubTransactions")? {
                    break;
                }
                let tx = SubTransaction::deserialize(raw)?;
                if arr.iter().any(|existing| existing == &tx) {
                    return Err(DeserializeFailure::CustomError(String::from(
                        "duplicate SubTransaction",
                    ))
                    .into());
                }
                arr.push(tx);
            }
            if arr.is_empty() {
                return Err(DeserializeFailure::CustomError(String::from(
                    "sub_transactions must be nonempty",
                ))
                .into());
            }
            Ok(())
        })()
        .map_err(|e| e.annotate("SubTransactions"))?;
        let mut txs = SubTransactions::new();
        for tx in arr {
            txs.add(&tx);
        }
        if has_set_tag {
            txs.set_set_type(CborSetType::Tagged);
        } else {
            txs.set_set_type(CborSetType::Untagged);
        }
        Ok(txs)
    }
}
```

Deserialize: skip optional set tag, record tagged or untagged form, read the array, reject a duplicate `SubTransaction`, reject an empty list. Serialize writes tag 258 only when `cbor_set_type` is `Tagged`.

On `TransactionBody`, add `sub_transactions: Option<SubTransactions>`, getters and setters, serialize key 23 when present and nonempty, count that key in the map length, and deserialize key 23. Current decode accepts keys 24–27 and treats 23 as unknown. Key 23 on a body that omits it still parses after the decoder accepts the key. [02 `transaction_body`](02_COMPATIBLE_EXPAND.md#x-22-transaction_body) adds keys 24–27. If that entry has already landed, add key 23 beside those fields.

```rust
// rust/src/serialization/transaction_body.rs
                        23 => {
                            if sub_transactions.is_some() {
                                return Err(DeserializeFailure::DuplicateKey(Key::Uint(23)).into());
                            }
                            sub_transactions = Some(
                                (|| -> Result<_, DeserializeError> {
                                    read_len.read_elems(1)?;
                                    Ok(SubTransactions::deserialize(raw)?)
                                })()
                                    .map_err(|e| e.annotate("sub_transactions"))?,
                            );
                        }
```

Land [2.2.3.1](#--2231-sub_transaction) first.

---

## [ ] 2.2.9.1.1 multiasset

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.9.1.1 multiasset](../CHANGES.md#22911-multiasset).

CHANGES.md kind: **CHANGING**. Outer map was `{* policy_id => ...}`. Dijkstra requires `{+ policy_id => ...}`. Empty policy maps are invalid. Inner asset maps were already `{+ ...}`.

Conway CDDL:

```
multiasset<a0> = {* policy_id => {+ asset_name => a0}}
```

Dijkstra CDDL:

```
multiasset<a0> = {+ policy_id => {+ asset_name => a0}}
```

Keep this entry. `Deserialize for MultiAsset` in `rust/src/serialization/general.rs` accepts an empty map and returns `MultiAsset::new()`. After the tighten, that encoding fails. Non-empty maps still parse. Inner `Assets` decode also accepts an empty asset map today. Conway CDDL already wrote the inner map as `{+ ...}`. This entry tightens the outer map named by CHANGES.md. Empty inner maps are a separate codec gap, not a new Dijkstra CDDL change.

`Value` serialize already drops an empty multiasset through `reduce_empty_to_none` and writes a bare coin. Deserialize of `value` still accepts `[coin, {}]`. After this entry, that array fails inside `MultiAsset::deserialize`.

CHANGES.md [2.2.9 transaction_output](../CHANGES.md#229-transaction_output) and [2.2.9.1 value](../CHANGES.md#2291-value) stay out. Output formats stay. `value` keeps Conway shape `coin/ [coin, multiasset<positive_coin>]`. The real change is this nested map.

`mint` is a separate CDDL rule and was already `{+ policy_id => ...}` in Conway. `Mint` deserialize lives beside `MultiAsset`. Leave `Mint` unchanged unless a later read finds it accepts an empty outer map that Conway already forbade.

Folder: existing modules. Edit:

- `rust/src/serialization/general.rs`
- `rust/src/lib.rs` only if `MultiAsset::new` must stay able to build an empty value in memory. Decode is the wire tighten. An empty in-memory `MultiAsset` can remain; serialize of `Value` already omits it.

Imports: none beyond `crate::*`. Relies on existing `PolicyID` and `Assets`. Later users: `Value`, then `TransactionOutput`.

```rust
// rust/src/serialization/general.rs
        })()
        .map_err(|e| e.annotate("MultiAsset"))?;
        if table.is_empty() {
            return Err(DeserializeError::new(
                "MultiAsset",
                DeserializeFailure::CustomError(String::from(
                    "multiasset must be nonempty",
                )),
            ));
        }
        Ok(Self(table))
```

---

## [ ] 2.3.1 bootstrap_witness

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.3.1 bootstrap_witness](../CHANGES.md#231-bootstrap_witness).

CHANGES.md kind: **CHANGING**. `chain_code` was unconstrained `bytes`. Dijkstra requires `bytes .size 32`.

Conway CDDL:

```
bootstrap_witness =
  [ public_key : vkey
  , signature  : signature
  , chain_code : bytes
  , attributes : bytes
  ]
```

Dijkstra CDDL:

```
bootstrap_witness =
  [ public_key : vkey
  , signature  : signature
  , chain_code : bytes .size 32
  , attributes : bytes
  ]
```

Keep this entry. Current deserialize reads `raw.bytes()?` for `chain_code` and stores any length. `BootstrapWitness::new` also accepts any length. After the tighten, a chain code whose length is not 32 fails. A 32-byte chain code still parses. The other three fields stay.

Folder: existing modules. Edit:

- `rust/src/protocol_types/witnesses/bootstrap_witness.rs`
- `rust/src/serialization/witnesses/bootstrap_witness.rs`

Imports: none beyond `crate::*`. Relies on existing `Vkey` and `Ed25519Signature`. Later user: witness-set key 2.

```rust
// rust/src/protocol_types/witnesses/bootstrap_witness.rs
impl BootstrapWitness {
    pub const CHAIN_CODE_LEN: usize = 32;
}
```

```rust
// rust/src/protocol_types/witnesses/bootstrap_witness.rs
    pub fn new(
        vkey: &Vkey,
        signature: &Ed25519Signature,
        chain_code: Vec<u8>,
        attributes: Vec<u8>,
    ) -> Result<Self, JsError> {
        if chain_code.len() != Self::CHAIN_CODE_LEN {
            return Err(JsError::from_str(&format!(
                "chain_code len must be {} - found {}",
                Self::CHAIN_CODE_LEN,
                chain_code.len()
            )));
        }
        Ok(Self {
            vkey: vkey.clone(),
            signature: signature.clone(),
            chain_code,
            attributes,
        })
    }
```

```rust
// rust/src/serialization/witnesses/bootstrap_witness.rs
        let chain_code = (|| -> Result<_, DeserializeError> {
            let bytes = raw.bytes()?;
            if bytes.len() != BootstrapWitness::CHAIN_CODE_LEN {
                return Err(DeserializeFailure::CBOR(cbor_event::Error::WrongLen(
                    BootstrapWitness::CHAIN_CODE_LEN as u64,
                    cbor_event::Len::Len(bytes.len() as u64),
                    "chain code length",
                ))
                .into());
            }
            Ok(bytes)
        })()
            .map_err(|e| e.annotate("chain_code"))?;
```

`BootstrapWitness::new` is a breaking API change: it currently returns `Self`. Callers that pass a 32-byte chain code still succeed after they handle `Result`.

---

## [ ] 2.3 transaction_witness_set

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.3 transaction_witness_set](../CHANGES.md#23-transaction_witness_set).

CHANGES.md kind: **CHANGING** and **EXPANDING**. This entry keeps the `nonempty_list` to `nonempty_set` rename and duplicate rejection on keys 0, 1, 2, and 4. Key 8 stays in [02](02_COMPATIBLE_EXPAND.md#--23-transaction_witness_set). Nested `bootstrap_witness` is [2.3.1](#--231-bootstrap_witness). Nested `redeemers` is [2.3.2](#--232-redeemers).

Conway CDDL:

```
transaction_witness_set =
  { ? 0 : nonempty_list<vkeywitness>
  , ? 1 : nonempty_list<native_script>
  , ? 2 : nonempty_list<bootstrap_witness>
  , ? 3 : nonempty_set<plutus_v1_script>
  , ? 4 : nonempty_list<plutus_data>
  , ? 5 : redeemers
  , ? 6 : nonempty_set<plutus_v2_script>
  , ? 7 : nonempty_set<plutus_v3_script>
  }

nonempty_list<a0> = #6.258([+ a0])/ [+ a0]
```

Dijkstra CDDL:

```
transaction_witness_set =
  { ? 0 : nonempty_set<vkeywitness>
  , ? 1 : nonempty_set<native_script>
  , ? 2 : nonempty_set<bootstrap_witness>
  , ? 3 : nonempty_set<plutus_v1_script>
  , ? 4 : nonempty_set<plutus_data>
  , ? 5 : redeemers
  , ? 6 : nonempty_set<plutus_v2_script>
  , ? 7 : nonempty_set<plutus_v3_script>
  , ? 8 : nonempty_set<plutus_v4_script>
  }

nonempty_set<a0> = #6.258([+ a0])/ [+ a0]
```

`nonempty_list` is **REMOVING**. The wire shape stays `#6.258([+ a0])/ [+ a0]`. Unique Conway encodings for keys 0, 1, and 4 still decode. A Conway encoding that repeats a witness fails Dijkstra decode.

Keep this entry. [02](02_COMPATIBLE_EXPAND.md#--23-transaction_witness_set) covers key 8 only and leaves the rename out because duplicate rejection is not a compatible expansion.

Current decoders:

- `Vkeywitnesses::deserialize` in `rust/src/serialization/witnesses/vkeywitnesses.rs` calls `add_move`, which drops a duplicate and still returns success.
- `NativeScripts::deserialize` in `rust/src/serialization/native_scripts.rs` keeps every element, including duplicates. `NativeScripts::add` always pushes and returns `()`.
- `BootstrapWitnesses::deserialize` in `rust/src/serialization/witnesses/bootstrap_witnesses.rs` collects every element, then builds the collection with `from_vec`, which drops duplicates and still returns success.
- `PlutusList::deserialize` in `rust/src/serialization/plutus/plutus_data.rs` keeps every element, including duplicates. `PlutusList::add` always pushes.
- `PlutusScripts::deserialize` in `rust/src/serialization/plutus/plutus_scripts.rs` keeps duplicates through `from_vec`. Keys 3, 6, and 7 use that decoder.

These decoders also accept an empty array today. Dijkstra `nonempty_set` requires `[+ a0]`. This entry's required change is duplicate rejection. Reject an empty list on the same decode if the same edit is already open.

`TransactionWitnessSet::set_native_scripts` and `set_plutus_data` already dedupe on the setter. Decode does not reject.

Folder: existing modules. Edit:

- `rust/src/serialization/witnesses/transaction_witnesses_set.rs`
- `rust/src/serialization/witnesses/vkeywitnesses.rs`
- `rust/src/serialization/native_scripts.rs`
- `rust/src/serialization/witnesses/bootstrap_witnesses.rs`
- `rust/src/serialization/plutus/plutus_data.rs`
- `rust/src/serialization/plutus/plutus_scripts.rs`
- `rust/src/serialization/utils.rs`

Put duplicate rejection in witness-set-only decoders. Leave the existing `Deserialize` impls and `PlutusScripts::deserialize_with_version` as they are. `NativeScripts::deserialize` also reads native-script children and auxiliary data, `PlutusList::deserialize` also reads Plutus data lists and constructors, and the `PlutusScripts` decoders also read auxiliary data. Those uses allow duplicates.

Add a `pub(crate)` `deserialize_as_witness_set` decoder to each collection. It reads the same tagged or untagged array and returns `DuplicateKey` when an element repeats. Call these decoders only from the `deserialize` function in `rust/src/serialization/witnesses/transaction_witnesses_set.rs`, which also serves `FixedTxWitnessesSet`.

`Vkeywitnesses` and `BootstrapWitnesses` drop duplicates while decoding, so their witness-set decoders must check each element as they read it. `NativeScripts`, `PlutusList`, and `PlutusScripts` keep every element, so their witness-set decoders call the existing decoder and then check the result. Nested native-script children and nested Plutus lists still go through the existing decoders.

Keys 3, 6, and 7 were already `nonempty_set` in Conway. Apply the same witness-set-only decoder there, and on key 8 from [02 2.3](02_COMPATIBLE_EXPAND.md#--23-transaction_witness_set).

Imports: add `DeserializeFailure` and `Key` to `vkeywitnesses.rs` and `bootstrap_witnesses.rs`, and `is_break_tag` to both. Relies on [2.3.1](#--231-bootstrap_witness) for the chain-code tighten on key 2 elements. Later user: `Transaction` and [2.2.3.1](#--2231-sub_transaction).

```rust
// rust/src/serialization/witnesses/vkeywitnesses.rs
use crate::{CborSetType, DeserializeError, DeserializeFailure, Key, Vkeywitness, Vkeywitnesses};
use crate::serialization::utils::{is_break_tag, skip_set_tag};

impl Vkeywitnesses {
    pub(crate) fn deserialize_as_witness_set<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
    ) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let has_set_tag = skip_set_tag(raw)?;
            let mut wits = Vkeywitnesses::new();
            let mut total = 0u64;
            let len = raw.array()?;
            while match len {
                cbor_event::Len::Len(n) => total < n,
                cbor_event::Len::Indefinite => !is_break_tag(raw, "Vkeywitnesses")?,
            } {
                let witness = Vkeywitness::deserialize(raw)?;
                if !wits.add(&witness) {
                    return Err(
                        DeserializeFailure::DuplicateKey(Key::Str(witness.to_hex())).into()
                    );
                }
                total += 1;
            }
            wits.set_set_type(if has_set_tag {
                CborSetType::Tagged
            } else {
                CborSetType::Untagged
            });
            Ok(wits)
        })()
        .map_err(|e| e.annotate("Vkeywitnesses"))
    }
}
```

Write `BootstrapWitnesses::deserialize_as_witness_set` the same way with `BootstrapWitnesses::new`, `BootstrapWitness::deserialize`, and `add`.

```rust
// rust/src/serialization/utils.rs
pub(super) fn check_no_duplicates<T: Ord>(
    elements: &[T],
    to_hex: impl Fn(&T) -> String,
) -> Result<(), DeserializeError> {
    let mut seen = std::collections::BTreeSet::new();
    for element in elements {
        if !seen.insert(element) {
            return Err(DeserializeFailure::DuplicateKey(Key::Str(to_hex(element))).into());
        }
    }
    Ok(())
}
```

```rust
// rust/src/serialization/native_scripts.rs
use crate::serialization::utils::{check_no_duplicates, is_break_tag, skip_set_tag};

impl NativeScripts {
    pub(crate) fn deserialize_as_witness_set<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
    ) -> Result<Self, DeserializeError> {
        let scripts = Self::deserialize(raw)?;
        check_no_duplicates(&scripts.scripts, NativeScript::to_hex)
            .map_err(|e| e.annotate("NativeScripts"))?;
        Ok(scripts)
    }
}
```

```rust
// rust/src/serialization/plutus/plutus_data.rs
impl PlutusList {
    pub(crate) fn deserialize_as_witness_set<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
    ) -> Result<Self, DeserializeError> {
        let list = Self::deserialize(raw)?;
        crate::serialization::utils::check_no_duplicates(&list.elems, PlutusData::to_hex)
            .map_err(|e| e.annotate("PlutusList"))?;
        Ok(list)
    }
}
```

```rust
// rust/src/serialization/plutus/plutus_scripts.rs
use crate::serialization::utils::{check_no_duplicates, is_break_tag, skip_set_tag};

impl PlutusScripts {
    pub(crate) fn deserialize_as_witness_set<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
        version: &Language,
    ) -> Result<Self, DeserializeError> {
        let scripts = Self::deserialize_with_version(raw, version)?;
        check_no_duplicates(&scripts.view(version), |script| script.to_hex())
            .map_err(|e| e.annotate("PlutusScripts"))?;
        Ok(scripts)
    }
}
```

```rust
// rust/src/serialization/witnesses/transaction_witnesses_set.rs
// replace the collection decoder in each arm
// 0: Vkeywitnesses::deserialize_as_witness_set(raw)
// 1: NativeScripts::deserialize_as_witness_set(raw)
// 2: BootstrapWitnesses::deserialize_as_witness_set(raw)
// 3: PlutusScripts::deserialize_as_witness_set(raw, &Language::new_plutus_v1())
// 4: PlutusList::deserialize_as_witness_set(raw)
// 6: PlutusScripts::deserialize_as_witness_set(raw, &Language::new_plutus_v2())
// 7: PlutusScripts::deserialize_as_witness_set(raw, &Language::new_plutus_v3())
// 8: PlutusScripts::deserialize_as_witness_set(raw, &Language::new_plutus_v4())
```

After this change, a repeated element inside a witness set fails. A unique list still parses. The same collections outside a witness set keep their current behavior.

CHANGES.md [3. Removed types](../CHANGES.md#3-removed-types) lists `nonempty_list`. This entry covers that row.

Land [2.3.1](#--231-bootstrap_witness) first so key 2 elements already enforce the 32-byte chain code.

---

## [ ] 2.3.2.1 redeemer

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.3.2.1 redeemer](../CHANGES.md#2321-redeemer).

CHANGES.md kind: **REMOVING**. Conway 4-tuple `[tag, index, data, ex_units]` existed for the array form.

Conway CDDL:

```
redeemer =
  [ tag      : redeemer_tag
  , index    : uint .size 4
  , data     : plutus_data
  , ex_units : ex_units
  ]
```

Dijkstra CDDL: no `redeemer` rule. Map redeemers keep the same four logical fields as a key `[tag, index]` and a value `[data, ex_units]`.

Keep this entry. The in-memory `Redeemer` struct still holds tag, index, data, and ex units. The wire 4-tuple goes away. Current `Serialize for Redeemer` writes the 4-tuple through `serialize_as_array_item`. Current `Deserialize for Redeemer` reads that 4-tuple. After removal, those standalone 4-tuple bytes fail. Map-item helpers stay.

Folder: existing modules. Edit:

- `rust/src/serialization/plutus/redeemer.rs`
- `rust/src/protocol_types/plutus/redeemer.rs` only if a public byte API documents the 4-tuple as the CDDL type.

Keep the struct and the four getters. Point `Serialize` / `Deserialize` for `Redeemer` at the map-item form, or stop exporting standalone `Redeemer` CBOR and keep the map-item helpers crate-private for `Redeemers`. The map form is the remaining encoding.

Imports: none beyond `crate::*`. Relies on existing `RedeemerTag`, `BigNum`, `PlutusData`, and `ExUnits`. Later user: [2.3.2 redeemers](#--232-redeemers).

```rust
// rust/src/serialization/plutus/redeemer.rs
impl cbor_event::se::Serialize for Redeemer {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        self.serialize_as_map_item(serializer)?;
        Ok(serializer)
    }
}

impl Deserialize for Redeemer {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        Self::deserialize_as_map_item(raw).map_err(|e| e.annotate("Redeemer"))
    }
}
```

`serialize_as_array_item` and `deserialize_as_array_item` can leave the crate once [2.3.2](#--232-redeemers) drops the array container. Keep them until that entry lands if the array decoder still calls them.

CHANGES.md [3. Removed types](../CHANGES.md#3-removed-types) lists `redeemer`. This entry covers that row.

---

## [ ] 2.3.2 redeemers

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.3.2 redeemers](../CHANGES.md#232-redeemers).

CHANGES.md kind: **CHANGING**. Map format only. Conway array form is **REMOVING**.

Conway CDDL:

```
redeemers =
  [ + redeemer ]
  / { + [tag : redeemer_tag, index : uint .size 4] => [ data : plutus_data
                                                      , ex_units : ex_units ] }
```

Dijkstra CDDL:

```
redeemers =
  { + [tag : redeemer_tag, index : uint .size 4] => [ data     : plutus_data
                                                    , ex_units : ex_units
                                                    ]
  }
```

Keep this entry. Current `Redeemers` records `serialization_format` and can encode or decode either container. `get_container_type` defaults to map when the format is `None`. Array bytes still decode today. After the drop, an array fails. A nonempty map still parses. Empty maps were already invalid: Conway and Dijkstra both use `{ + ... }`.

[02 `redeemer_tag`](02_COMPATIBLE_EXPAND.md#--2322-redeemer_tag) adds tag 6 and leaves the array codec unchanged. This entry removes the array.

Folder: existing modules. Edit:

- `rust/src/protocol_types/plutus/redeemers.rs`
- `rust/src/serialization/plutus/redeemers.rs`

Drop `deserialize_as_array` and the array serialize arm. Reject `CBORType::Array`. Keep map decode and encode. `serialization_format` can stay for round-trip of a decoded map, or leave once only one form remains. The comment on `get_container_type` already says the array form goes away after the next hard fork.

Imports: none beyond `crate::*`. Relies on [2.3.2.1](#--2321-redeemer) and existing `Redeemer` map-item helpers. Later user: witness-set key 5.

```rust
// rust/src/serialization/plutus/redeemers.rs
impl cbor_event::se::Serialize for Redeemers {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_map(Len::Len(self.redeemers.len() as u64))?;
        for element in &self.redeemers {
            element.serialize_as_map_item(serializer)?;
        }
        Ok(serializer)
    }
}

impl Deserialize for Redeemers {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<Self, DeserializeError> {
            let cbor_type = raw.cbor_type()?;
            match cbor_type {
                cbor_event::Type::Map => Self::deserialize_as_map(raw),
                _ => {
                    return Err(DeserializeFailure::ExpectedType(
                        "Map".to_string(),
                        cbor_type,
                    )
                    .into())
                }
            }
        })()
        .map_err(|e| e.annotate("Redeemers"))
    }
}
```

Historical Conway transactions that carry array redeemers need the current array decoder if the library still reads those bytes. A Dijkstra witness decoder rejects the array.

Land [2.3.2.1](#--2321-redeemer) first. The witness-set list-to-set tighten is [2.3](#--23-transaction_witness_set) in this file.
