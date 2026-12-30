# Decisions

This file tracks architectural design decisions about implementation details. Those details change as humans modify what the specs propose.

## Tracking rule

- Simple targeted changes within the same spec and section, such as fixes to proposed code, naming, or wording, do not need a decision record.
- Any STRUCTURAL change must be accompanied by a new append-only record in this file. Structural means moving a proposed change to a higher-complexity spec, completely replacing a proposed change with another solution, or drastically changing the proposed code or API.
- Each record explains, for history: what was proposed initially, what it is changing to, and why.
- Any other change that is worth recording so it is not accidentally rolled back may also be added.

## DIJK-0001

CHANGE: `1.1.1.2 header_version_info` moved from `01_ZERO_CONFLICT.md` to `00_NO_CHANGE.md`. The proposal now reuses the existing `ProtocolVersion` type instead of adding `HeaderVersionInfo`.

REASON: The existing `ProtocolVersion` struct is fully binary compatible with the changed CDDL type and will serve better the adaptation of any existing usage without having to change to a new type. A type alias `HeaderVersionInfo = ProtocolVersion` and duplicate getters such as `highest_supported_major_version(&self)` that would just return the major field were considered. Both were rejected for the moment as a completely unnecessary complication of the API. Unless the change brings a functional or behavioral difference, there is no need to multiply names without a purpose. Comments and documentation will be added to cover the fact that the existing entity handles both the old and the new protocol type.

## DIJK-0002

CHANGE: Entries in `01_ZERO_CONFLICT.md` and `02_COMPATIBLE_EXPAND.md` are reordered so a dependency appears above the entry that uses it. No entry moves between specs. Statuses stay. In 01, `block_transaction`, `leios_signature`, `leios_certificate`, and `peras_certificate` move above `block_body`; `nonempty_omap_sized16` moves above `eb_references`; `account_balance_interval` moves above `account_balance_intervals`; `max_word32` moves above `positive_word32`. In 02, `language` moves above `transaction_witness_set`, `auxiliary_data_map`, and `script`.

REASON: A reader should see the lower-dependency change before the change that names it. The proposed type or expansion refers to another entry in the same spec, so that other entry has to land first. Keeping the earlier file order would show `block_body` before `block_transaction`, `leios_certificate`, and `peras_certificate`, and would show the language consumers before `language`. The order change does not alter the proposed types, APIs, or encodings.

## DIJK-0003

CHANGE: `1.2.1 block_transaction` and `2.1 mempool_transaction` moved from `01_ZERO_CONFLICT.md` to `03_SERIALIZATION_VARIANCE.md` as one combined entry. The proposal no longer declares `BlockTransaction` or `MempoolTransaction`. It keeps existing `Transaction`, adds `serialization_format: Option<TransactionSerdeFormat>` with `LegacyTx`, `MempoolTx`, and `BlockTx`, and updates the parser, serializer, and builder default. Remaining `01` `block_body` / `BlockTransactions` now hold `Transaction` instead of `BlockTransaction`.

REASON: Existing `Transaction` already stores body, witnesses, `is_valid`, and aux data. The Dijkstra change is three encodings of that same payload: Conway flag-before-aux, mempool with no flag, and in-block flag-after-aux. New types would duplicate the public API and split callers that already pass `Transaction`. Recording the format on decode and emitting that format on encode keeps round-trip and still lets the builder default stay `LegacyTx` until Dijkstra is on mainnet. A serializer that rewrote a recorded `LegacyTx` with `is_valid = false` would hide historical bytes, so serialization stays truthful and any later true-flag check belongs on the builder.

## DIJK-0004

CHANGE: Added `04_INCOMPATIBLE_CHANGE.md` for remaining CHANGES.md sections that 00, 01, 02, and 03 do not cover as proposals. The 04 entries are `1.1.1.1 vrf_cert`, `1.1.1 header_body`, `1. block`, `2.2.2.1 account_registration_cert`, `2.2.2.2 account_unregistration_cert`, `2.2.2 certificates`, `2.2.3.2 sub_transaction_body`, `2.2.3.1 sub_transaction`, `2.2.3 sub_transactions`, `2.2.9.1.1 multiasset`, `2.3.1 bootstrap_witness`, `2.3 transaction_witness_set` for the list-to-set rename and duplicate rejection, `2.3.2.1 redeemer`, and `2.3.2 redeemers`. `2.2.8.2 protocol_version`, `2.2.8.2.1 major_protocol_version`, and `2.7 withdrawals` go to `00_NO_CHANGE.md` because the current types and codecs already accept the Dijkstra bytes. Section `2. transaction` stays covered by the 03 entry for `1.2.1` and `2.1`. The 02 entry for `2.3` stays, and still covers key 8 only.

REASON: After 00–03, some CHANGES.md sections still had no proposal. Those leftovers split into two kinds. Tightening, shape replacement, and type removal cannot keep accepting the old bytes, so they need their own spec. `protocol_version` keeps the same 2-tuple, `major` is already `u32` with no `0 .. 12` check, and `withdrawals` has no CDDL change and no DRep check in this codec, so those three need no implementation change and belong in 00. Putting a no-change section in 04 would ask for codec work the current code does not need. Parent headings whose own CDDL did not change stay out when the real nested change is already proposed or covered.

## DIJK-0005

CHANGE: `1.1.1.2 header_version_info` moves from `00_NO_CHANGE.md` back to `01_ZERO_CONFLICT.md`. The proposal no longer reuses `ProtocolVersion`. It adds `HeaderVersionInfo`, with methods `highest_supported_major_version` and `self_reported_software_tag`. Dijkstra `HeaderBody` stores that type. It gains getter `header_version_info`. Getter `protocol_version` stays, marked deprecated, and converts the header value into `ProtocolVersion`. This supersedes the reuse choice in DIJK-0001. DIJK-0001 stays as written.

REASON: Conway and earlier eras already used this header slot for the same semantics. The first number was already the highest major the producer supports. Conway named the pair `protocol_version`. Dijkstra does not change the meaning. Dijkstra only reflects that existing meaning in the naming. The main source is ledger issue 5763. Reusing `ProtocolVersion` keeps the old names and treats the header pair as protocol version. A new type with the Dijkstra names makes the existing meaning visible. The bytes stay a 2-tuple of `uint .size 4`, so the new type is binary compatible. Hard-fork actions still use the real `protocol_version`, so `ProtocolVersion` stays for that field. The deprecated `protocol_version` getter keeps old header callers working while they move to `header_version_info`.

## DIJK-0006

CHANGE: `1.3.1 nonempty_omap_sized16` moves from `01_ZERO_CONFLICT.md` to `00_NO_CHANGE.md`. The entry body stays. Status stays `UNVERIFIED PROPOSAL`. `1.3 eb_references` stays in 01 and now points at the moved entry for the map bounds.

REASON: `nonempty_omap_sized16` is not to be implemented as a standalone protocol entity available for use, so it moves into the 00 no-change spec. The single specific entity `EbReferences` is to be implemented in a compatible way using underlying Rust collections, and that is covered by the `EbReferences` section itself. This CDDL change is therefore a no-change in this library and belongs in the 00 spec.

## DIJK-0007

CHANGE: `2.2.6.1 account_balance_interval` keeps `new_exact` and `new_range`. The proposed wasm API replaces `as_exact` with `get_exact`, and adds `is_exact`, `is_range`, `get_inclusive_lower_bound`, and `get_exclusive_upper_bound`. Each `get_*` returns `Option`. Status stays `UNVERIFIED PROPOSAL`.

REASON: `as` does not make sense here. In scripts the entity itself was returned as one thing or another. Here the method reads a content field. Callers also need to tell an exact assertion from a range, and to read either bound. A range bound may be absent, so the bound getters return `Option`.

## DIJK-0008

CHANGE: `2.2.8.1.3 max_word32` and `2.2.8.1.2 positive_word32` move from `01_ZERO_CONFLICT.md` to `00_NO_CHANGE.md`. The proposals no longer add `MAX_WORD32` or `PositiveWord32`. Status stays `UNVERIFIED PROPOSAL`. The 02 `protocol_param_update` entry no longer depends on `PositiveWord32` for key 36.

REASON: `max_word32` is `u32::MAX`, so a `u32` already complies. Positive is a decoder constraint, or built-in `NonZeroU32` can be used. These CDDL changes are no-change and belong in 00.

## DIJK-0009

CHANGE: `2.2.8.1.4 positive_interval` moves from `01_ZERO_CONFLICT.md` to `00_NO_CHANGE.md`. The proposal no longer adds `PositiveInterval`. Status becomes `VERIFIED PROPOSAL`. The 02 `protocol_param_update` entry stores keys 37 and 50 as `UnitInterval`.

REASON: `UnitInterval` is to be used for all these interval types. Positive is just a decoder constraint. This CDDL change is no-change and belongs in 00.

## DIJK-0010

CHANGE: `2.2.8.1.6 slot_interval` moves from `01_ZERO_CONFLICT.md` to `00_NO_CHANGE.md`. The proposal no longer adds `SlotInterval`. It reuses existing `Slot32`. Status becomes `VERIFIED PROPOSAL`. The 02 `protocol_param_update` entry stores key 49 as `Slot32`.

REASON: Existing `Slot32` is `u32`. `slot_interval` is `uint .size 4`. The encoding already matches. A new alias would add a name with no encoding difference. This CDDL change is no-change and belongs in 00.

## DIJK-0011

CHANGE: `2.5.1.1 script_require_guard` moves from `01_ZERO_CONFLICT.md` to `02_COMPATIBLE_EXPAND.md` and joins `2.5.1 native_script` as one combined entry. `ScriptRequireGuard` and its codec are appended to the existing `native_script` modules instead of new `script_require_guard` files. The rest of the proposed code stays the same. Status stays `UNVERIFIED PROPOSAL`.

REASON: `ScriptRequireGuard` is a native script constructor, like `ScriptPubkey` and the other native script types that already live in `native_script`. Keeping it in those modules puts all native script types in one place and avoids a separate module and its registration. The type exists to back the new `NativeScript` variant, so one entry covers both the new type and the variant that uses it.

## DIJK-0012

CHANGE: `2.5.2 plutus_v4_script` moves from `01_ZERO_CONFLICT.md` to `00_NO_CHANGE.md`. The proposal no longer adds `PlutusV4Script` or its modules. A Plutus v4 script is an existing `PlutusScript` with `LanguageKind::PlutusV4`. Status becomes `VERIFIED DONE`. The 02 `script` and `transaction_witness_set` entries no longer mention a separate type. The 02 `transaction_witness_set` entry also checks the v4 set type in `has_transaction_witnesses_set_tag`.

REASON: The library handles every previous Plutus version with one `PlutusScript` type and a `LanguageKind` tag. `plutus_v4_script` is `bytes`, like the earlier versions. A separate type would duplicate the `PlutusScript` API, codec, and JSON form, and no container would use it. The 02 entries already add the v4 language tag, constructors, hash tag, and container wiring. The set-type check completes that wiring, so v4 sets are tracked like v3 sets. This CDDL change is no-change and belongs in 00.

## DIJK-0013

CHANGE: `1.2.3 peras_certificate` in `01_ZERO_CONFLICT.md` changes the `PerasCertificate` JSON form from an array of byte numbers to a hex string. Hand-written serde and `JsonSchema` impls replace the derived ones. `impl_to_from!` replaces `to_from_bytes!` and adds `to_json` and `from_json`. Status stays `VERIFIED DONE`.

REASON: Other standalone byte wrappers, such as `AssetName` and `LeiosSignature`, use a hex string in JSON. `BlockBody` will embed `PerasCertificate`, so the JSON form has to be settled before release. The other new 01 types use `impl_to_from!`, and wasm callers need `to_json` and `from_json` to use the JSON form directly.

## DIJK-0014

CHANGE: `1.2 block_body` in `01_ZERO_CONFLICT.md` gives `BlockTransactions` its own `block_transaction` codec. The proposal had called `Transaction::deserialize`, required a recorded `BlockTx` format from 03, and serialized each element with the `Transaction` codec. `BlockTransactions` now always reads and writes `[transaction_body, transaction_witness_set, auxiliary_data/ nil, bool]`. The types and the API stay the same. When 03 lands, decoding inside `BlockTransactions` must tag each transaction as `BlockTx`, and `BlockTransactions` and the `BlockTx` format must share one `block_transaction` codec. Once the 03 spec and its `TransactionSerdeFormat` encoding types land, `BlockTransactions` must also either reject any encoding type except `BlockTx`, or change the encoding type to `BlockTx` on the accepted clone. The 03 and 04 specs no longer treat `BlockTransactions` as depending on 03. A human approved this decision, so the entry stays `VERIFIED DONE`.

REASON: The 03 `Transaction` format change is unverified and not implemented, so the proposed codec could not compile. Even after 03, a `Transaction` from `Transaction::new`, the builder, or JSON would carry a legacy or missing format, and `BlockTransactions` would emit Conway order that its own decoder rejects. The block body allows only the in-block encoding, so the container fixes that encoding itself. Tagging decoded transactions as `BlockTx` after 03 lands makes a transaction read from the body serialize again in the form it arrived in. One shared codec keeps the two `block_transaction` paths from drifting apart. Rejecting other encoding types or retagging the accepted clone keeps every transaction stored in `BlockTransactions` marked as `BlockTx`, so `get(i).to_bytes()` writes the in-block form.

## DIJK-0015

CHANGE: `1.2 block_body` in `01_ZERO_CONFLICT.md` makes `BlockTransactions::add` return `Result<(), JsError>` and fail past 65535 transactions. `TryFrom<Vec<Transaction>>` replaces `From<Vec<Transaction>>` and enforces the same limit. `impl_vec_wrapper!` is removed and `Default` is derived. Status stays `VERIFIED DONE`.

REASON: `add` and `From` used to accept any length, so a standalone `BlockTransactions` could emit CBOR and JSON that its own decoders reject. `EbReferences::insert` already enforces its 65535 limit the same way. The serializers stay unchecked because `to_bytes` unwraps the serializer result. `impl_vec_wrapper!` cannot be used because its `From`, `FromIterator`, and `Extend` impls cannot fail.

## DIJK-0016

CHANGE: `1.3 eb_references` in `01_ZERO_CONFLICT.md` makes `EbReferences::keys` return a new `TransactionHashes` wrapper. The proposal returned a bare `Vec<TransactionHash>`. `TransactionHashes` sits next to `ScriptHashes` in `rust/src/lib.rs`, and its codec sits next to the `ScriptHashes` codec in `rust/src/serialization/general.rs`. Status stays `VERIFIED DONE`.

REASON: Every other `keys` method in the crate returns a named collection wrapper, and the crate's collection-wrapper pattern gives lists of custom class types their own `#[wasm_bindgen]` class. A bare `Vec<TransactionHash>` crosses the wasm boundary as up to 65535 separately owned objects that the caller must free one by one. `TransactionHashes` crosses as one object. It lives with the other hash-list wrappers so later users can share it.

## DIJK-0017

CHANGE: `2.2.2.3.1.1 bls_key` in `01_ZERO_CONFLICT.md` keeps the derived serde and `JsonSchema` impls on `BlsKey`. `bls_pubkey` and `bls_possession_proof` stay byte arrays in JSON. A switch to hex strings was considered and rejected. Status stays `VERIFIED DONE`.

REASON: Similar library types encode their byte fields as arrays in JSON. `VRFCert` derives serde for its `output` and `proof` fields, and `LeiosCertificate.signers` uses the same derived form with a `deserialize_with` length check. Keeping derived serde makes `BlsKey` consistent with those types and needs no hand-written serde or schema code. The JSON form has to be settled before release, because changing it later breaks callers.

## DIJK-0018

CHANGE: `2.2.4 required_top_level_guards` in `01_ZERO_CONFLICT.md` gives `RequiredTopLevelGuards` a JSON form: a list of objects with the fields `credential` and `plutus_data`, where `plutus_data` is `null` for `nil`. Hand-written serde and `JsonSchema` impls back that form. The proposal had used `impl_to_from!` without any serde or `JsonSchema` impls. Status stays `VERIFIED PROPOSAL`.

REASON: `impl_to_from!` and the derived JSON on `TransactionBody` need those impls to compile. `Credential` is an object in JSON, so it cannot be a JSON object key. The existing maps keyed by `Credential`, `MIRToStakeCredentials` and `Committee`, use a list of objects with named fields, and this form follows them. The field names come from the CDDL. The tuple-list form of `EbReferences` was not used because that map is keyed by a hash and uses tuples to keep entry order.

## DIJK-0019

CHANGE: `2.2.6 account_balance_intervals` in `01_ZERO_CONFLICT.md` gives `AccountBalanceIntervals` a JSON form: an object keyed by the bech32 reward address, with `AccountBalanceInterval` values. The serde and `JsonSchema` impls copy `DirectDeposits`. The proposal had used `impl_to_from!` without any serde or `JsonSchema` impls. Status stays `VERIFIED PROPOSAL`.

REASON: `impl_to_from!` and the derived JSON on `TransactionBody` need those impls to compile. `Withdrawals` and `DirectDeposits` are keyed by `RewardAddress` and use this object form, so the same key type gets the same JSON form.

## DIJK-0020

CHANGE: `2.2.1 guards` in `02_COMPATIBLE_EXPAND.md` renames the `TransactionBody` JSON field `required_signers` to `guards`. The value takes the `Guards` JSON form. No serde alias keeps the old name. The proposal already stored the field as `guards`, and this decision confirms that the JSON key follows that name. Status stays `VERIFIED PROPOSAL`.

REASON: The library will get a major version update for Dijkstra, so a breaking JSON field rename is acceptable. One name for the Rust field, the CDDL field, and the JSON key keeps the API simple. A compatible JSON form would need custom serde code on `TransactionBody` to carry both names and both value shapes.

## DIJK-0021

CHANGE: `2.2.8.1 protocol_param_update` in `02_COMPATIBLE_EXPAND.md` makes `set_ref_script_cost_stride`, `set_ref_script_cost_multiplier`, and `set_peras_healing_factor` return `Result<(), JsError>` and reject zero. The proposal had infallible setters that accepted zero. The setters, the CBOR decoder, and JSON decoding share the checks `check_positive_word32` and `check_positive_interval`. Status stays `UNVERIFIED PROPOSAL`.

REASON: Keys 36, 37, and 50 are `positive_word32` and `positive_interval`. An infallible setter could store zero and produce CBOR that the decoder rejects. The serializer stays unchecked because `to_bytes` unwraps the serializer result, so the check belongs on every way in, as `BlockTransactions::add` does in DIJK-0015.

## DIJK-0022

CHANGE: `2.2.5 direct_deposits` in `01_ZERO_CONFLICT.md` lets `DirectDeposits` hold an empty map. The proposal had rejected an empty map in CBOR and JSON decoding through `check_deposits_len`. That check is removed. `new`, CBOR decoding, and JSON decoding all accept an empty map. CBOR decoding still rejects duplicate keys. `2.2 transaction_body` in `02_COMPATIBLE_EXPAND.md` records that body encoding omits key 25 for an empty map. Statuses stay `VERIFIED DONE` in 01 and `VERIFIED PROPOSAL` in 02.

REASON: The user decided that the protocol type should not validate emptiness. Validation moves to transaction building, where `20_BUILDERS.md` already has `TransactionBuilder::set_direct_deposits` reject an empty map. Body encoding omits an empty map, so a built body does not write the empty map that the CDDL forbids. This matches `Withdrawals`, whose decoders also accept an empty map and which body encoding omits when empty. An empty `DirectDeposits` can now round-trip through CBOR and JSON.

## DIJK-0023

CHANGE: `2.6 language` in `02_COMPATIBLE_EXPAND.md` joins `2.5 script` as one combined entry, `2.5 script and 2.6 language`. The combined entry takes the place of `2.6 language`, above `transaction_witness_set` and `auxiliary_data_map`. The proposed code stays the same. Status stays `UNVERIFIED PROPOSAL`.

REASON: Both entries already said they must land together. `PlutusScript::script_namespace` matches every `LanguageKind` variant, so `LanguageKind::PlutusV4` does not compile without the `ScriptHashNamespace::PlutusScriptV4` arm from `2.5 script`. One entry keeps that change in one place. Its position keeps the dependency order from DIJK-0002, so the entries that need `LanguageKind::PlutusV4` still come after it.

## DIJK-0024

CHANGE: `2.2.6 account_balance_intervals` in `01_ZERO_CONFLICT.md` lets `AccountBalanceIntervals` hold an empty map. The implementation had rejected an empty map in CBOR and JSON decoding through `check_intervals_len`. That check is removed. `new`, CBOR decoding, and JSON decoding all accept an empty map. CBOR decoding still rejects duplicate keys. `2.2.7 starting_account_balance_intervals` inherits this behavior through the `StartingAccountBalanceIntervals` alias. `2.2 transaction_body` in `02_COMPATIBLE_EXPAND.md` records that body encoding omits key 26 or key 27 for an empty map. Statuses stay `VERIFIED DONE` in 01 and `VERIFIED PROPOSAL` in 02.

REASON: The user decided that `AccountBalanceIntervals` and `StartingAccountBalanceIntervals` should match `DirectDeposits` after DIJK-0022. Validation moves to transaction building, where `20_BUILDERS.md` already has the `TransactionBuilder` setters for both fields reject an empty map. Body encoding omits an empty map, so a built body does not write the empty map that the CDDL forbids. An empty map can now round-trip through CBOR and JSON.

## DIJK-0025

CHANGE: `2.2.7 starting_account_balance_intervals` moves from `01_ZERO_CONFLICT.md` to `00_NO_CHANGE.md`. The verified proposal had added the alias `pub type StartingAccountBalanceIntervals = AccountBalanceIntervals;`. That alias is removed. `AccountBalanceIntervals` from `2.2.6 account_balance_intervals` covers both CDDL rules. Status stays `VERIFIED DONE`. `2.2 transaction_body` in `02_COMPATIBLE_EXPAND.md` and `TransactionBuilder` in `20_BUILDERS.md` now store key 27 as `AccountBalanceIntervals`, and `set_starting_account_balance_intervals` takes that type.

REASON: `starting_account_balance_intervals` is a complete duplicate of `account_balance_intervals`. Both are `{+ reward_account => account_balance_interval}`. An alias adds a name with no encoding difference, and WASM does not export it. The setter name `set_starting_account_balance_intervals` already says which role the map has. This CDDL change needs no new type and belongs in 00.

## DIJK-0026

CHANGE: `2.2.8.1.5 max_pledge_leverage` in `01_ZERO_CONFLICT.md` lets JSON decoding treat a missing `value` as uncapped. The stricter decoder required `value`, including `null`. Decoding is derived serde again: `{}` and a bare `UnitInterval` object decode as uncapped. JSON encoding still writes `{ "value": null }` when uncapped and `{ "value": { ... } }` when capped. The generated schema no longer lists `value` as required. Status stays `VERIFIED DONE`.

REASON: `Nonce` and `NoConfidenceAction` also store only `Option<T>` and use derived serde, so a missing inner field decodes as `None`. Requiring `value` on `MaxPledgeLeverage` made this wrapper stricter than those nearby types. The user chose simpler consistency with `Nonce` and `NoConfidenceAction`.

## DIJK-0027

CHANGE: `1.1.1 header_body` in `04_INCOMPATIBLE_CHANGE.md` keeps one `HeaderBody` and one shared decoder for Conway and Dijkstra headers. The proposal had a Dijkstra-only `HeaderBody` codec, kept the current decoder for pre-Dijkstra eras, and chose between them by `VersionedBlock.era_code`. `HeaderBody` now stores `header_version_info` for both layouts and gains a hidden, unserialized field `serialization_format: HeaderBodySerdeFormat`, an enum of `Conway` or `Dijkstra`. The CBOR decoder peeks after the version pair. A bool means `Dijkstra`. Anything else means the array stopped there, so the decoder sets `block_body_contains_leios_cert` to `false`, `eb_references_announcement` to `None`, and the format to `Conway`. A getter reads the format and `set_serialization_format` changes it. In CBOR, the `Conway` format ignores the two new fields. The format applies to CBOR only. JSON keeps the proposed rename to `header_version_info` for every header, as DIJK-0028 records. `new` and `new_headerbody` keep their signatures and produce `Conway`, and `new_dijkstra` produces `Dijkstra`. `Conway` CBOR keeps the current encoder. `Dijkstra` CBOR uses the 12-item CDDL layout with nested `operational_cert` and `header_version_info`, in place of the proposed 16-item inline layout. The setter and the CBOR decoder reject `Dijkstra` on a header with two VRF certs. `1. block` now says both block forms share this decoder. Status stays `UNVERIFIED PROPOSAL`. The same decision renames `CborTransactionType` to `TransactionSerdeFormat` in `03_SERIALIZATION_VARIANCE.md`, `20_BUILDERS.md`, DIJK-0003, and DIJK-0014. The `Transaction` field stays `serialization_format`, and the 03 entry stays `VERIFIED PROPOSAL`.

REASON: The user chose this design mainly to preserve the CBOR round trip. Recording the format on CBOR decode and writing the same format back lets one `HeaderBody` type and one decoder handle old and new headers, as `Transaction` does in DIJK-0003. The field is hidden and unserialized because it only selects the CBOR layout. The setter lets the user change that layout. Ignoring the new fields in CBOR keeps a `Conway` header in its Conway form. Only a Dijkstra header has a bool after the version pair, so peeking works for a bare `HeaderBody` and inside `Header`, where the KES signature follows. The declared length cannot decide this, because the current encoder declares 15 items and writes 14 for a single-VRF header. That encoder stays for `Conway`, so real Babbage and Conway headers, which use 10 items, round-trip as values but not as bytes. Keeping the old constructors and adding a new one follows `StakeRegistration`. Rejecting two VRF certs on the way in keeps the encoder infallible, because `to_bytes` unwraps its result. The rename gives the transaction format enum the same `SerdeFormat` naming as `HeaderBodySerdeFormat`.

## DIJK-0028

CHANGE: JSON compatibility between major library versions is abandoned. JSON produced by the last version may not parse in any newer major version. Any such break is treated as a major version update, and a major version update is a clear signal that JSON may not parse relative to the previous major version. JSON is reliably encoded and decoded only within the same major library version. CBOR is different: the library tries to keep parsing and round trips across all versions. This generalizes the choice made for one field in DIJK-0020. Under this rule, `1.1.1 header_body` in `04_INCOMPATIBLE_CHANGE.md` drops its JSON compatibility handling. The proposal had two JSON shapes in an untagged enum, selected by `serialization_format`. The `Conway` shape wrote `header_version_info` as `protocol_version` and ignored the two new fields, and JSON decoding inferred the format from the shape. `HeaderBody` JSON now has one shape for both formats, with `header_version_info`, `block_body_contains_leios_cert`, and `eb_references_announcement`. No serde alias keeps `protocol_version`. `HeaderBody` keeps derived serde, and JSON carries `serialization_format` as a required field with no default. This extends DIJK-0027, which left the field unserialized. Derived `PartialEq` stays and includes the format. Derived JSON decoding does not reject `Dijkstra` on a header with two VRF certs. The CBOR round trip through `serialization_format` stays as in DIJK-0027, and the old JSON mapping is removed from that record. Status becomes `VERIFIED PROPOSAL`.

REASON: JSON breaks when a field is renamed or reshaped, while CBOR positions let older shapes stay decodable. A rename such as `protocol_version` to `header_version_info` leaves the CBOR slot unchanged but changes the JSON key. Keeping both JSON names needs custom serde code for each such change, as DIJK-0020 also noted. One JSON shape that follows the Rust field names keeps the API and the code simple. Limiting these breaks to major version updates tells callers when to check their JSON. CBOR is the on-chain format, and historical blocks and transactions stay in their original encoding, so the library keeps trying to read and round-trip it across versions. The user chose to carry `serialization_format` in `HeaderBody` JSON. A fixed default would change the format of some headers, and a `Conway` default would drop the two new fields on the next CBOR encoding. Carrying the format keeps it through a JSON round trip, including inside `Header` and `Block`, so equality can include it. Derived serde cannot check two fields together without a copy of the struct, so the two-VRF check stays out of JSON decoding. Only hand-edited JSON can hold that pair, and the CBOR decoder rejects the bytes it produces.
