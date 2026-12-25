# Migration to Dijkstra

Protocol type changes from `specs/conway.cddl` to `specs/dijkstra.cddl`.

Change kinds:

- **CHANGING**: same type name, encoding or shape changes. Old Conway bytes may fail to decode.
- **REPLACING**: an existing type or field is swapped for a new type or field.
- **EXPANDING**: existing type gains variants, fields, or range. Old encodings stay valid.
- **ADDING**: new type that did not exist in Conway.
- **REMOVING**: type or field dropped. Conway encodings that use it are invalid in Dijkstra.

Unchanged types are omitted.

---

# 1. block

**CHANGING.** Conway `block` is a 5-tuple. Dijkstra `block` is a 2-tuple.

Conway:

```
block =
  [ header
  , transaction_bodies       : [* transaction_body]
  , transaction_witness_sets : [* transaction_witness_set]
  , auxiliary_data_set       : {* transaction_index => auxiliary_data}
  , invalid_transactions     : [* transaction_index]
  ]
```

Dijkstra:

```
block = [header, block_body]
```

The four Conway body fields are **REPLACED** by `block_body`. `transaction_index` is **REMOVING**.

Conway comments required equal `transaction_bodies` / `transaction_witness_sets` lengths, and in-range `transaction_index` values. The new 2-tuple drops those separate arrays, so those constraints go away.

## 1.1 header

**CHANGING** through `header_body`. The `header` tuple itself stays `[header_body, body_signature]`.

### 1.1.1 header_body

**CHANGING.** Conway ends with `protocol_version`. Dijkstra replaces that field and appends two more.

| Index | Conway | Dijkstra | Kind |
|---|---|---|---|
| 0–4, 6–8 | same field names and types | same field names and types | — |
| 5 | `vrf_result : vrf_cert` | `vrf_result : vrf_cert` | nested **CHANGING** ([1.1.1.1](#1111-vrf_cert)) |
| 9 | `protocol_version` | `header_version_info` | **REPLACING** |
| 10 | — | `block_body_contains_leios_cert : bool` | **ADDING** |
| 11 | — | `eb_references_announcement / nil` | **ADDING** |

`protocol_version` still exists. It moves out of the header. See [2.2.8](#228-proposal_procedures).

#### 1.1.1.1 vrf_cert

**CHANGING.** First element was unconstrained `bytes`. Dijkstra requires `bytes .size 64`.

Conway: `vrf_cert = [bytes, bytes .size 80]`

Dijkstra: `vrf_cert = [bytes .size 64, bytes .size 80]`

#### 1.1.1.2 header_version_info

**ADDING.** Replaces `protocol_version` in the header.

```
header_version_info =
  [ highest_supported_major_version : uint .size 4
  , self_reported_software_tag : uint .size 4
  ]
```

#### 1.1.1.3 eb_references_announcement

**ADDING.**

```
eb_references_announcement =
  [ eb_hash : hash32
  , eb_size : uint .size 4 ; size of the EB references
  ]
```

The header carries this announcement pair. It does not embed the `eb_references` map. See [1.3](#13-eb_references).

## 1.2 block_body

**ADDING.** Replaces Conway `transaction_bodies`, `transaction_witness_sets`, `auxiliary_data_set`, and `invalid_transactions`.

```
block_body =
  [ transactions      : [0*65535 block_transaction]
  , leios_certificate : leios_certificate/ nil
  , peras_certificate : peras_certificate/ nil
  ]
```

`transactions` is capped at 65535 entries. Conway used unbounded `[* transaction_body]`.

### 1.2.1 block_transaction

**ADDING.** In-block transaction. `is_valid` sits at the end and is set by the block producer. Conway stored bodies, witnesses, aux data, and invalid indexes in separate block fields.

```
block_transaction =
  [transaction_body, transaction_witness_set, auxiliary_data/ nil, bool]
```

See [2. transaction](#2-transaction) for body, witness, and aux-data changes.

### 1.2.2 leios_certificate

**ADDING.**

```
leios_certificate =
  [ signers   : bytes .size (0 .. 8192) ; bitfield with up to 65536 entries
  , signature : leios_signature
  ]
```

#### 1.2.2.1 leios_signature

**ADDING.** `leios_signature = bytes .size 48`

### 1.2.3 peras_certificate

**ADDING.** `peras_certificate = bytes`

## 1.3 eb_references

**ADDING.** Ordered map from transaction hash to transaction size in bytes. The size is the transaction as encoded in a block body, including the trailing `is_valid` flag. That size is one byte more than the size the transaction fee is based on. Entry order is significant and must be preserved. Duplicate transaction hashes are forbidden.

```
eb_references = nonempty_omap_sized16<hash32, uint .size 4>
```

No other Dijkstra rule references `eb_references`. The header carries `eb_references_announcement`: `[eb_hash, eb_size]`.

### 1.3.1 nonempty_omap_sized16

**ADDING.** Non-empty ordered map, `1*65535` entries, duplicate keys forbidden. Entry order is significant.

---

# 2. transaction

**REPLACING.** Conway `transaction` is gone. Submitted transactions use `mempool_transaction`. In-block transactions use `block_transaction` ([1.2.1](#121-block_transaction)).

Conway:

```
transaction =
  [transaction_body, transaction_witness_set, bool, auxiliary_data/ nil]
```

## 2.1 mempool_transaction

**ADDING.** Replaces Conway `transaction`.

```
mempool_transaction =
  [ transaction_body, transaction_witness_set, auxiliary_data/ nil
  ]
  / [transaction_body, transaction_witness_set, true, auxiliary_data/ nil]
```

Preferred encoding omits `is_valid`. The flag may still appear, and only as `true`. When the flag is present, field order stays Conway order: `true`, then `auxiliary_data/ nil`. When the flag is omitted, the tuple has three fields and aux data is last.

The block producer sets `is_valid`. After the transaction is added to a block, the flag moves to the end (`block_transaction`). The next era will forbid the flag on mempool transactions.

Aux-before-`bool` is the in-block `block_transaction` rule. See [1.2.1](#121-block_transaction).

## 2.2 transaction_body

**CHANGING** and **EXPANDING**. Map keys 0–13 and 15–22 keep Conway key numbers and roles. Nested encodings on some of those keys still change: outputs / `multiasset` ([2.2.9](#229-transaction_output)), certificates ([2.2.2](#222-certificates)), and `proposal_procedures` ([2.2.8](#228-proposal_procedures)). Key 14 is **REPLACING**. Keys 23–27 are **ADDING**.

| Key | Conway | Dijkstra | Kind |
|---|---|---|---|
| 14 | `required_signers` | `guards` | **REPLACING** |
| 23 | — | `sub_transactions` | **ADDING** |
| 24 | — | `required_top_level_guards` | **ADDING** |
| 25 | — | `direct_deposits` | **ADDING** |
| 26 | — | `account_balance_intervals` | **ADDING** |
| 27 | — | `starting_account_balance_intervals` | **ADDING** |

### 2.2.1 guards

**REPLACING** `required_signers`.

Conway: `required_signers = nonempty_set<addr_keyhash>`

Dijkstra: `guards = nonempty_set<addr_keyhash>/ nonempty_oset<credential>`

A Conway keyhash set remains a valid `guards` encoding. The credential ordered-set form is new.

`required_signers` is **REMOVING**.

### 2.2.2 certificates

**CHANGING.** The `certificate` union drops two variants. Remaining tags 2–4 and 7–18 stay.

#### 2.2.2.1 account_registration_cert

**REMOVING.** Conway `(0, stake_credential)`.

#### 2.2.2.2 account_unregistration_cert

**REMOVING.** Conway `(1, stake_credential)`.

#### 2.2.2.3 pool_registration_cert

**EXPANDING** through `pool_params`. Cert tag 3 stays.

##### 2.2.2.3.1 pool_params

**EXPANDING.** Optional `bls_key` is inserted after `vrf_keyhash`. Later fields shift by one when the new field is present.

Conway tuple: `operator, vrf_keyhash, pledge, cost, margin, reward_account, pool_owners, relays, pool_metadata`

Dijkstra tuple: `operator, vrf_keyhash, ? bls_key, pledge, cost, margin, reward_account, pool_owners, relays, pool_metadata`

`bls_key` type: `bls_key/ nil`. Three encodings are valid: omit the field, encode `nil`, or encode the BLS pair. A Conway 9-tuple remains valid.

###### 2.2.2.3.1.1 bls_key

**ADDING.**

```
bls_key = [bls_pubkey : bytes .size 192, bls_possession_proof : bytes .size 96]
```

### 2.2.3 sub_transactions

**ADDING.** `sub_transactions = nonempty_oset<sub_transaction>`

#### 2.2.3.1 sub_transaction

**ADDING.** Nested transaction. No `is_valid` flag.

```
sub_transaction =
  [sub_transaction_body, transaction_witness_set, auxiliary_data/ nil]
```

Witness set and aux data follow the same Dijkstra rules as a top-level transaction.

#### 2.2.3.2 sub_transaction_body

**ADDING.** Subset of `transaction_body`. Required keys: 0 (`set<transaction_input>`), 1 (`[* transaction_output]`). Optional keys: 3, 4, 5, 7, 8, 9, 11, 14 (`guards`), 15, 18, 19, 20, 21, 22, 24, 25, 26.

Absent vs top-level body: fee (2), collateral (13), collateral return (16), total collateral (17), `sub_transactions` (23), `starting_account_balance_intervals` (27).

### 2.2.4 required_top_level_guards

**ADDING.** `{+ credential => plutus_data/ nil}`

### 2.2.5 direct_deposits

**ADDING.** `{+ reward_account => coin}`. Same map shape as `withdrawals`.

### 2.2.6 account_balance_intervals

**ADDING.** `{+ reward_account => account_balance_interval}`

#### 2.2.6.1 account_balance_interval

**ADDING.**

```
account_balance_interval =
  [inclusive_lower_bound : coin, exclusive_upper_bound : coin/ nil]
  / [inclusive_lower_bound : coin/ nil, exclusive_upper_bound : coin]
  / coin
```

### 2.2.7 starting_account_balance_intervals

**ADDING.** Same map type as `account_balance_intervals`. Top-level body only.

### 2.2.8 proposal_procedures

Governance actions keep Conway tags. Nested `protocol_param_update` and `protocol_version` change.

#### 2.2.8.1 protocol_param_update

**EXPANDING.** Keys 0–33 stay. Keys 34–56 are **ADDING**.

| Key | Type | Meaning |
|---|---|---|
| 34 | `uint .size 4` | max refScript size per block |
| 35 | `uint .size 4` | max refScript size per tx |
| 36 | `positive_word32` | refScript cost stride |
| 37 | `positive_interval` | refScript cost multiplier |
| 38 | `max_pledge_leverage` | max pledge leverage |
| 39 | `unit_interval` | min pool margin |
| 40 | `uint .size 4` | Leios announcement period ms |
| 41 | `uint .size 4` | Leios vote period ms |
| 42 | `uint .size 4` | Leios diffusion period ms |
| 43 | `uint .size 2` | Leios committee size |
| 44 | `unit_interval` | Leios quorum stake threshold |
| 45 | `uint .size 4` | max endorser block references size |
| 46 | `uint .size 4` | max endorser block txs size |
| 47 | `ex_units` | max endorser block ex units |
| 48 | `uint .size 4` | max ref script size per endorser block |
| 49 | `slot_interval` | Peras minimum candidate block age in slots |
| 50 | `positive_interval` | Peras healing factor |
| 51 | `uint .size 2` | Peras certificate boost |
| 52 | `uint .size 2` | Peras target committee size |
| 53 | `nil / uint .size 4` | Peras bootstrap round |
| 54 | `unit_interval` | Peras quorum threshold safety margin |
| 55 | `coin` | minfee per multi-asset byte overhead in ref inputs |
| 56 | `coin` | minfee per datum byte in ref inputs |

##### 2.2.8.1.1 cost_models

**EXPANDING.** Conway already accepted key 3 through the catch-all `* 3 .. 255 => [* int64]`. Dijkstra names Plutus v4 as `? 3 : [* int64]` and shrinks the catch-all to `* 4 .. 255`. Old encodings stay valid. CDDL comment: Plutus v4 cost-model integer count is TBD.

##### 2.2.8.1.2 positive_word32

**ADDING.** `1 .. max_word32`

##### 2.2.8.1.3 max_word32

**ADDING.** `4294967295`

##### 2.2.8.1.4 positive_interval

**ADDING.** `#6.30([positive_int, positive_int])`

##### 2.2.8.1.5 max_pledge_leverage

**ADDING.** `nonnegative_interval/ nil`

##### 2.2.8.1.6 slot_interval

**ADDING.** `uint .size 4`. Same encoding as `epoch_interval`.

#### 2.2.8.2 protocol_version

**EXPANDING.** Still `[major_protocol_version, uint .size 4]`. Used by `hard_fork_initiation_action`. Removed from the block header ([1.1.1](#111-header_body)).

##### 2.2.8.2.1 major_protocol_version

**EXPANDING.** `0 .. 13` (Conway: `0 .. 12`).

### 2.2.9 transaction_output

Output formats stay. Nested `value` / `multiasset` tighten. Nested `script_ref` follows [2.5 script](#25-script).

#### 2.2.9.1 value

**CHANGING** through `multiasset`.

##### 2.2.9.1.1 multiasset

**CHANGING.** Outer map was `{* policy_id => ...}`. Dijkstra requires `{+ policy_id => ...}`. Empty policy maps are invalid. Inner asset maps were already `{+ ...}`.

## 2.3 transaction_witness_set

**CHANGING** and **EXPANDING**.

| Key | Conway | Dijkstra | Kind |
|---|---|---|---|
| 0 | `nonempty_list<vkeywitness>` | `nonempty_set<vkeywitness>` | rename; same CDDL shape |
| 1 | `nonempty_list<native_script>` | `nonempty_set<native_script>` | rename; nested `native_script` **EXPANDING** |
| 2 | `nonempty_list<bootstrap_witness>` | `nonempty_set<bootstrap_witness>` | rename; nested `bootstrap_witness` **CHANGING** ([2.3.1](#231-bootstrap_witness)) |
| 4 | `nonempty_list<plutus_data>` | `nonempty_set<plutus_data>` | rename; same CDDL shape |
| 5 | `redeemers` | `redeemers` | nested **CHANGING** ([2.3.2](#232-redeemers)) |
| 8 | — | `nonempty_set<plutus_v4_script>` | **ADDING** |

Keys 3, 6, and 7 keep Conway container types.

`nonempty_list` is **REMOVING**. Conway `nonempty_list` and Dijkstra `nonempty_set` share the same CDDL shape (`#6.258([+ a0])/ [+ a0]`). Old Conway bytes for keys 0, 1, and 4 still decode. The name change records set semantics.

### 2.3.1 bootstrap_witness

**CHANGING.** `chain_code` was unconstrained `bytes`. Dijkstra requires `bytes .size 32`.

### 2.3.2 redeemers

**CHANGING.** Map format only. Conway array form is **REMOVING**.

Conway:

```
redeemers =
  [ + redeemer ]
  / { + [tag : redeemer_tag, index : uint .size 4] => [ data : plutus_data
                                                      , ex_units : ex_units ] }
```

Dijkstra: map form only.

#### 2.3.2.1 redeemer

**REMOVING.** Conway 4-tuple `[tag, index, data, ex_units]` existed for the array form.

#### 2.3.2.2 redeemer_tag

**EXPANDING.** Adds `6 ; guarding`. Conway was `0 .. 5`.

## 2.4 auxiliary_data

**EXPANDING** through `auxiliary_data_map`. The three outer formats stay.

### 2.4.1 auxiliary_data_map

**EXPANDING.** Adds `? 5 : [* plutus_v4_script]`.

### 2.4.2 auxiliary_data_array

**EXPANDING** through nested `native_script`. See [2.5.1](#251-native_script). The array shape itself stays. Old encodings stay valid.

## 2.5 script

**EXPANDING.** Adds `(4, plutus_v4_script)`. Native scripts also expand. Used in witness sets, `script_ref` on outputs, and auxiliary data.

Dijkstra adds the script arm and `plutus_v4_script`. The hash-tag comment `"\x04"` for Plutus V4 was already in Conway.

### 2.5.1 native_script

**EXPANDING.** Adds `script_require_guard`. Variants 0–5 stay.

#### 2.5.1.1 script_require_guard

**ADDING.** `(6, credential)`

### 2.5.2 plutus_v4_script

**ADDING.** `plutus_v4_script = bytes`

## 2.6 language

**EXPANDING.** `0 .. 3` (Conway: `0 .. 2`). Language id 3 is Plutus v4. Used with scripts and cost models.

---

# 3. Removed types

These Conway types have no Dijkstra rule:

| Type | Reason |
|---|---|
| `transaction` | **REPLACING** by `mempool_transaction` and `block_transaction` |
| `transaction_index` | Block no longer indexes invalid txs |
| `required_signers` | **REPLACING** by `guards` |
| `account_registration_cert` | Cert tag 0 dropped |
| `account_unregistration_cert` | Cert tag 1 dropped |
| `redeemer` | Array redeemers dropped |
| `nonempty_list` | Witness containers now `nonempty_set` |

`protocol_version` is not removed. It leaves the header and stays on hard-fork actions.
