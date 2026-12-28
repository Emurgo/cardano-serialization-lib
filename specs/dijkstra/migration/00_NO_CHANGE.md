# No change (11/11 verified ; 11/11 done)

This spec lists protocol CDDL changes deemed compatible with the existing library implementation and requiring no implementation change.

Each subsection below:

- names the CHANGES.md section
- states the CDDL change
- shows the existing Rust type and codec that already cover it
- states why those bytes already parse and serialize with no update

---

## [x] 1.3.1 nonempty_omap_sized16

Status: VERIFIED DONE

CHANGES.md: [1.3.1 nonempty_omap_sized16](../CHANGES.md#131-nonempty_omap_sized16).

See previous decisions: [DIJK-0006](99_DECISIONS.md#dijk-0006).

Era compatibility: [nonempty_omap_sized16](../../../doc/ERA_COMPATIBILITY.md#nonempty_omap_sized16).

CDDL addition:

```
nonempty_omap_sized16<a0, b0> = {1*65535 a0 => b0}
```

New generic container: non-empty ordered map, 1 to 65535 entries, unique keys, insertion order kept.

`wasm_bindgen` cannot export a generic struct. The library already realises generic CDDL containers as concrete collections (`Certificates` for `nonempty_oset<certificate>`). Realise this container as `EbReferences`, the only Dijkstra use.

No extra Rust type. The bounds live in `EbReferences::check_references_len` in [1.3](01_ZERO_CONFLICT.md#x-13-eb_references). `insert`, the CBOR decoder, and the JSON decoder share that check.

Imports: none beyond `EbReferences`. Relies on `EbReferences` as the concrete map. Later user: none besides `EbReferences`.

If a second concrete map appears later, extract a crate-private helper then. That extraction would edit `eb_references.rs`, which is a new file from this migration.

---

## [x] 2.2.7 starting_account_balance_intervals

Status: VERIFIED DONE

CHANGES.md: [2.2.7 starting_account_balance_intervals](../CHANGES.md#227-starting_account_balance_intervals).

See previous decisions: [DIJK-0024](99_DECISIONS.md#dijk-0024), [DIJK-0025](99_DECISIONS.md#dijk-0025).

Era compatibility: [starting_account_balance_intervals](../../../doc/ERA_COMPATIBILITY.md#starting_account_balance_intervals).

CDDL addition:

```
starting_account_balance_intervals =
  {+ reward_account => account_balance_interval}
```

`starting_account_balance_intervals` is a complete duplicate of `account_balance_intervals`. Both are `{+ reward_account => account_balance_interval}`. The library covers both with the single `AccountBalanceIntervals` type from [01 2.2.6](01_ZERO_CONFLICT.md#x-226-account_balance_intervals). No new type and no alias.

The existing type is in `rust/src/protocol_types/account_balance_intervals.rs`:

```rust
pub struct AccountBalanceIntervals(pub(crate) LinkedHashMap<RewardAddress, AccountBalanceInterval>);
```

The codec in `rust/src/serialization/account_balance_intervals.rs` and the JSON form of `AccountBalanceIntervals` already read and write this map. `new`, CBOR decoding, and JSON decoding accept an empty map. Transaction building validates emptiness in [20 `TransactionBuilder`](20_BUILDERS.md#transactionbuilder), and body encoding omits key 27 for an empty map.

Only the top-level body carries this field. The API that makes sense is a setter `.set_starting_account_balance_intervals(AccountBalanceIntervals)`, which names the role of the map in the method and takes the shared type. Parent CHANGES.md [2.2 transaction_body](../CHANGES.md#22-transaction_body) is CHANGING and EXPANDING, so adding body key 27 stays out of this section. [02 `transaction_body`](02_COMPATIBLE_EXPAND.md#--22-transaction_body) adds that setter.

Leave `AccountBalanceIntervals` unchanged here.

---

## [x] 2.2.8.1.3 max_word32

Status: VERIFIED DONE

CHANGES.md: [2.2.8.1.3 max_word32](../CHANGES.md#22813-max_word32).

See previous decisions: [DIJK-0008](99_DECISIONS.md#dijk-0008).

Era compatibility: [max_word32 and positive_word32](../../../doc/ERA_COMPATIBILITY.md#max_word32-and-positive_word32).

CDDL addition: `max_word32 = 4294967295`.

`max_word32` is `u32::MAX`. A `u32` already complies. The library already uses `u32` for `uint .size 4`. No new constant. No codec update. Leave existing `u32` fields unchanged.

Parent CHANGES.md [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) is EXPANDING. Using this bound on that map stays out of this section. Later user: [2.2.8.1.2](#x-22812-positive_word32).

---

## [x] 2.2.8.1.2 positive_word32

Status: VERIFIED DONE

CHANGES.md: [2.2.8.1.2 positive_word32](../CHANGES.md#22812-positive_word32).

See previous decisions: [DIJK-0008](99_DECISIONS.md#dijk-0008).

Era compatibility: [max_word32 and positive_word32](../../../doc/ERA_COMPATIBILITY.md#max_word32-and-positive_word32).

CDDL addition: `positive_word32 = 1 .. max_word32`.

A `u32` already holds every value in `1 .. max_word32`, because [max_word32](#x-22813-max_word32) is `u32::MAX`. The only extra `u32` value is `0`. Positive is a decoder constraint: decode `u32` and reject `0`. Built-in `NonZeroU32` can be used instead. No new `PositiveWord32` type. No separate codec file for a new type.

Parent CHANGES.md [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) is EXPANDING. Adding key 36 stays out of this section. The 02 expand can store key 36 as `u32` and reject `0` on decode, or store `NonZeroU32`.

Land [2.2.8.1.3](#x-22813-max_word32) first. Leave `ProtocolParamUpdate` unchanged here.

---

## [x] 2.2.8.1.4 positive_interval

Status: VERIFIED DONE

CHANGES.md: [2.2.8.1.4 positive_interval](../CHANGES.md#22814-positive_interval).

See previous decisions: [DIJK-0009](99_DECISIONS.md#dijk-0009).

Era compatibility: [positive_interval](../../../doc/ERA_COMPATIBILITY.md#positive_interval).

CDDL addition: `positive_interval = #6.30([positive_int, positive_int])`.

Use `UnitInterval` for these interval types: `unit_interval`, `nonnegative_interval`, and `positive_interval`. All three are tag 30 with a 2-array of unsigned integers. The existing type is `UnitInterval` in `rust/src/lib.rs`. Serialize writes tag 30, the array, numerator, and denominator. Deserialize reads that same shape. `UnitInterval::new` stores any `BigNum` pair.

Positive is a decoder constraint: after `UnitInterval` decode, reject a zero numerator or a zero denominator. No new `PositiveInterval` type. No separate codec file for a new type.

```rust
pub struct UnitInterval {
    numerator: BigNum,
    denominator: BigNum,
}
```

Parent CHANGES.md [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) is EXPANDING. Adding keys 37 and 50 stays out of this section. The 02 expand can store those keys as `UnitInterval` and reject zero parts on decode.

Leave `UnitInterval` unchanged here. Leave `ProtocolParamUpdate` unchanged here.

---

## [x] 2.2.8.1.6 slot_interval

Status: VERIFIED DONE

CHANGES.md: [2.2.8.1.6 slot_interval](../CHANGES.md#22816-slot_interval).

See previous decisions: [DIJK-0010](99_DECISIONS.md#dijk-0010).

Era compatibility: [slot_interval](../../../doc/ERA_COMPATIBILITY.md#slot_interval).

CDDL addition: `slot_interval = uint .size 4`. Same encoding as `epoch_interval`.

Reuse existing `Slot32`. The existing alias is in `rust/src/lib.rs`:

```rust
type Slot32 = u32;
```

`Slot32` is `u32`. `u32` already serializes and deserializes as an unsigned integer. `Slot32` already holds every `uint .size 4` value. No new `SlotInterval` type. No codec update.

Parent CHANGES.md [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) is EXPANDING. Adding key 49 stays out of this section. The 02 expand can store key 49 as `Slot32`.

Leave `Slot32` unchanged here. Leave `ProtocolParamUpdate` unchanged here.

---

## [x] 2.2.8.2.1 major_protocol_version

Status: VERIFIED DONE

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

## [x] 2.2.8.2 protocol_version

Status: VERIFIED DONE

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

`protocol_param_update` key for `protocol_version` also uses `ProtocolVersion`. Those codecs already parse the unchanged 2-tuple. Major 13 is [2.2.8.2.1](#x-22821-major_protocol_version). Header field 9 is [1.1.1.2](01_ZERO_CONFLICT.md#x-1112-header_version_info). No new type. No codec update on `protocol_version` itself.

Re-read against the current files: both this section and [2.2.8.2.1](../CHANGES.md#22821-major_protocol_version) need no implementation change. They were unreferenced, so they land here.

---

## [x] 2.2.8 proposal_procedures

Status: VERIFIED DONE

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

Land [2.2.8.2](#x-2282-protocol_version) first. The 02 expand of `protocol_param_update` can land on its own.

---

## [x] 2.5.2 plutus_v4_script

Status: VERIFIED DONE

CHANGES.md: [2.5.2 plutus_v4_script](../CHANGES.md#252-plutus_v4_script).

See previous decisions: [DIJK-0012](99_DECISIONS.md#dijk-0012).

Era compatibility: [plutus_v4_script](../../../doc/ERA_COMPATIBILITY.md#plutus_v4_script).

CDDL addition: `plutus_v4_script = bytes`. Same encoding as `plutus_v1_script`, `plutus_v2_script`, and `plutus_v3_script`.

No new type declaration is needed. The library handles every previous Plutus version with one `PlutusScript` type and a `LanguageKind` tag. The existing type is in `rust/src/protocol_types/plutus/plutus_script.rs`:

```rust
pub struct PlutusScript {
    pub(crate) bytes: Vec<u8>,
    pub(crate) language: LanguageKind,
}
```

The codec in `rust/src/serialization/plutus/plutus_script.rs` writes and reads `bytes`. The container that holds the script supplies the version. The JSON form already carries `language`. No separate codec file for a new type.

Parent CHANGES.md [2.5 script](../CHANGES.md#25-script) is EXPANDING, and [2.6 language](../CHANGES.md#26-language) is EXPANDING. Those edits stay out of this section. [02 2.5 script and 2.6 language](02_COMPATIBLE_EXPAND.md#--25-script-and-26-language) adds `LanguageKind::PlutusV4`, `PlutusScript::new_v4`, `PlutusScript::from_bytes_v4`, and the `"\x04"` hash tag. [02 2.3](02_COMPATIBLE_EXPAND.md#--23-transaction_witness_set) and [02 2.4.1](02_COMPATIBLE_EXPAND.md#--241-auxiliary_data_map) store v4 scripts in `PlutusScripts`.

Leave `PlutusScript` and `LanguageKind` unchanged here.

---

## [x] 2.7 withdrawals

Status: VERIFIED DONE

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
