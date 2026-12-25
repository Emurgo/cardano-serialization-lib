# No change (1/1 verified ; 0/1 done)

This spec lists protocol CDDL changes deemed compatible with the existing library implementation and requiring no implementation change.

Each subsection below:

- names the CHANGES.md section
- states the CDDL change
- shows the existing Rust type and codec that already cover it
- states why those bytes already parse and serialize with no update

---

## [ ] 1.1.1.2 header_version_info

Status: VERIFIED PROPOSAL

CHANGES.md: [1.1.1.2 header_version_info](../CHANGES.md#1112-header_version_info).

See previous decisions: [DIJK-0001](99_DECISIONS.md#dijk-0001).

CDDL change:

```
header_version_info =
  [ highest_supported_major_version : uint .size 4
  , self_reported_software_tag : uint .size 4
  ]
```

Conway header field 9 is `protocol_version = [major_protocol_version, uint .size 4]`. Dijkstra puts `header_version_info` in that same block-header position. Both encodings are a 2-tuple of `uint .size 4`. Field names and ledger meaning change. The CBOR shape does not. Conway bounds major to `0 .. 12`. The header pair allows any `uint .size 4` in field 0. The existing codec does not enforce the Conway major cap.

The existing type is `ProtocolVersion` in `rust/src/lib.rs`. Two `u32` fields. Getters `major` and `minor`.

```rust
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
pub struct ProtocolVersion {
    major: u32,
    minor: u32,
}

impl_to_from!(ProtocolVersion);

#[wasm_bindgen]
impl ProtocolVersion {
    pub fn major(&self) -> u32 {
        self.major
    }

    pub fn minor(&self) -> u32 {
        self.minor
    }

    pub fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }
}
```

The codec lives in `rust/src/serialization/general.rs`. Serialize writes a 2-element array, then `major`, then `minor`. Deserialize reads an array and two `u32` values. It does not check major `0 .. 12`.

```rust
impl cbor_event::se::Serialize for ProtocolVersion {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        serializer.write_array(cbor_event::Len::Len(2))?;
        self.serialize_as_embedded_group(serializer)
    }
}

impl SerializeEmbeddedGroup for ProtocolVersion {
    fn serialize_as_embedded_group<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        self.major.serialize(serializer)?;
        self.minor.serialize(serializer)?;
        Ok(serializer)
    }
}

impl Deserialize for ProtocolVersion {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let len = raw.array()?;
            let ret = Self::deserialize_as_embedded_group(raw, len);
            match len {
                cbor_event::Len::Len(_) =>
                /* TODO: check finite len somewhere */
                {
                    ()
                }
                cbor_event::Len::Indefinite => match raw.special()? {
                    CBORSpecial::Break =>
                    /* it's ok */
                    {
                        ()
                    }
                    _ => return Err(DeserializeFailure::EndingBreakMissing.into()),
                },
            }
            ret
        })()
        .map_err(|e| e.annotate("ProtocolVersion"))
    }
}

impl DeserializeEmbeddedGroup for ProtocolVersion {
    fn deserialize_as_embedded_group<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
        _: cbor_event::Len,
    ) -> Result<Self, DeserializeError> {
        let major = (|| -> Result<_, DeserializeError> { Ok(u32::deserialize(raw)?) })()
            .map_err(|e| e.annotate("major"))?;
        let minor = (|| -> Result<_, DeserializeError> { Ok(u32::deserialize(raw)?) })()
            .map_err(|e| e.annotate("minor"))?;
        Ok(ProtocolVersion { major, minor })
    }
}
```

`u32` serialize and deserialize match `uint .size 4`. Those impls already parse Conway `protocol_version` bytes and Dijkstra `header_version_info` bytes. No new type. No codec update. Leave `ProtocolVersion` unchanged for this CDDL type. Parent CHANGES.md [1.1.1 header_body](../CHANGES.md#111-header_body) is CHANGING because the header gains later fields. That parent edit stays out of this section.

Hard-fork votes still use `protocol_version`. `ProtocolVersion` already serves that type.

### TODO

- [ ] Comments in the `ProtocolVersion` module in `rust/src/lib.rs` must be added. The comments must say this type covers `HeaderVersionInfo` / `header_version_info`, and must reference this spec and [DIJK-0001](99_DECISIONS.md#dijk-0001). Comments on the methods must explain that after major version N (Dijkstra), `major` is the same as `highest_supported_major_version`, and `minor` is the same as `self_reported_software_tag`.
- [ ] A proper backward compatibility tracking document must be created explaining this fact. Syncers that parse blocks will know they keep using the same getter and the same type before and after Dijkstra blocks.
