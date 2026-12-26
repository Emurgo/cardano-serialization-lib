# No change (1/5 verified ; 0/5 done)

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

---

## [ ] 2.2.8.2.1 major_protocol_version

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.8.2.1 major_protocol_version](../CHANGES.md#22821-major_protocol_version).

See previous decisions: [DIJK-0004](99_DECISIONS.md#dijk-0004).

CDDL change:

Conway: `major_protocol_version = 0 .. 12`

Dijkstra: `major_protocol_version = 0 .. 13`

The bound widens by one. Old majors `0 .. 12` stay valid. Major 13 is new.

The existing type is `ProtocolVersion` in `rust/src/lib.rs`. Field `major` is `u32`. `ProtocolVersion::new` stores any `u32`. Deserialize reads `u32` and does not check `0 .. 12`. Serialize writes that `u32`.

```rust
pub struct ProtocolVersion {
    major: u32,
    minor: u32,
}

impl ProtocolVersion {
    pub fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }
}
```

`u32` already holds 13. Tests already construct majors such as 12. No new type. No codec update. No constructor check to relax. Leave `ProtocolVersion` unchanged for this bound.

Parent CHANGES.md [2.2.8.2 protocol_version](../CHANGES.md#2282-protocol_version) keeps the same 2-tuple. That parent needs no codec change either; see the next entry.

---

## [ ] 2.2.8.2 protocol_version

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.8.2 protocol_version](../CHANGES.md#2282-protocol_version).

See previous decisions: [DIJK-0004](99_DECISIONS.md#dijk-0004).

CDDL change:

```
protocol_version = [major_protocol_version, uint .size 4]
```

The tuple shape stays. Conway and Dijkstra both write `[major, minor]`. The type leaves the block header ([1.1.1](../CHANGES.md#111-header_body)) and stays on `hard_fork_initiation_action`.

The existing type is the same `ProtocolVersion`. Hard-fork actions already store and codec that type:

```rust
// rust/src/protocol_types/governance/proposals/hard_fork_initiation_action.rs
pub struct HardForkInitiationAction {
    pub(crate) gov_action_id: Option<GovernanceActionId>,
    pub(crate) protocol_version: ProtocolVersion,
}
```

```rust
// rust/src/serialization/governance/proposals/hard_fork_initiation_action.rs
        self.protocol_version.serialize(serializer)?;
```

```rust
        let protocol_version = ProtocolVersion::deserialize(raw)?;
```

`protocol_param_update` key for `protocol_version` also uses `ProtocolVersion`. Those codecs already parse the unchanged 2-tuple. Major 13 is [2.2.8.2.1](#--22821-major_protocol_version). Header field 9 is [1.1.1.2](#--1112-header_version_info). No new type. No codec update on `protocol_version` itself.

Re-read against the current files: both this section and [2.2.8.2.1](../CHANGES.md#22821-major_protocol_version) need no implementation change. They were unreferenced, so they land here.

---

## [ ] 2.2.8 proposal_procedures

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.8 proposal_procedures](../CHANGES.md#228-proposal_procedures).

CDDL change: none on this section. Conway and Dijkstra both write:

```
proposal_procedures = nonempty_oset<proposal_procedure>

proposal_procedure = [deposit : coin, reward_account, gov_action, anchor]

nonempty_oset<a0> = #6.258([+ a0])/ [+ a0]

gov_action =
  [  parameter_change_action
  // hard_fork_initiation_action
  // treasury_withdrawals_action
  // no_confidence
  // update_committee
  // new_constitution
  // info_action
  ]
```

Governance action tags stay 0–6. Nested `protocol_param_update` gains keys 34–56. Nested `protocol_version` keeps the same 2-tuple. Those nested sections already have proposals: [2.2.8.1](../CHANGES.md#2281-protocol_param_update) in [02](02_COMPATIBLE_EXPAND.md#--2281-protocol_param_update), and [2.2.8.2](../CHANGES.md#2282-protocol_version) in this file.

The existing collection is `VotingProposals` in `rust/src/protocol_types/governance/proposals/voting_proposals.rs`. The existing item is `VotingProposal` in `rust/src/protocol_types/governance/proposals/voting_proposal.rs`. `TransactionBody` key 20 already stores `Option<VotingProposals>`.

```rust
pub struct VotingProposal {
    pub(crate) governance_action: GovernanceAction,
    pub(crate) anchor: Anchor,
    pub(crate) reward_account: RewardAddress,
    pub(crate) deposit: Coin,
}

pub struct VotingProposals {
    proposals: Vec<Arc<VotingProposal>>,
    dedup: HashSet<Arc<VotingProposal>>,
    cbor_set_type: CborSetType,
}
```

`Serialize for VotingProposal` writes array length 4: deposit, reward account, governance action, anchor. Deserialize requires that 4-tuple. `Serialize for VotingProposals` writes tag 258 and the array. Deserialize skips an optional set tag and reads the array. `GovernanceAction` decode maps tags 0–6 through `VotingProposalIndexNames`. Those tags match both CDDLs.

A Conway proposal list still parses. A Dijkstra list uses the same outer bytes. New parameter-update keys parse only after [02 `protocol_param_update`](02_COMPATIBLE_EXPAND.md#--2281-protocol_param_update) lands. That nested expand is not a change to `VotingProposals`.

Current decode does not reject an empty list, and `from_vec` drops a duplicate. Conway CDDL already wrote `nonempty_oset`. That gap is older than Dijkstra. This section needs no new type and no codec update on `VotingProposals`, `VotingProposal`, or `GovernanceAction`.

Land [2.2.8.2](#--2282-protocol_version) first. The 02 expand of `protocol_param_update` can land on its own.

---

## [ ] 2.7 withdrawals

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.7 withdrawals](../CHANGES.md#27-withdrawals).

See previous decisions: [DIJK-0004](99_DECISIONS.md#dijk-0004).

CDDL change: none. Conway and Dijkstra both write:

```
withdrawals = {+ reward_account => coin}
```

CIP-0181 is a ledger rule. Missing DRep, Abstain, or No Confidence delegation is no longer a withdrawal failure. The bytes stay the same.

The existing type is `Withdrawals` in `rust/src/lib.rs`: `LinkedHashMap<RewardAddress, Coin>`. Deserialize in `rust/src/serialization/general.rs` reads that map and rejects duplicate keys. It does not inspect DRep delegation.

```rust
pub struct Withdrawals(LinkedHashMap<RewardAddress, Coin>);
```

`WithdrawalsBuilder::add` checks only whether the reward address needs a script witness. It does not require a DRep vote delegation.

No new type. No codec update. Leave `Withdrawals` and `WithdrawalsBuilder` unchanged. Wallet claim-rewards copy that demanded a DRep step lives outside this codec.
