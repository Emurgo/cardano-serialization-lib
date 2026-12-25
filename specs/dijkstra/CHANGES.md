# Dijkstra changes

Protocol type changes from `specs/conway.cddl` to `specs/dijkstra/dijkstra.cddl`.

Change kinds:

- **CHANGING**: same type name, encoding or shape changes. Old Conway bytes may fail to decode.
- **REPLACING**: an existing type or field is swapped for a new type or field.
- **EXPANDING**: existing type gains variants, fields, or range. Old encodings stay valid.
- **ADDING**: new type that did not exist in Conway.
- **REMOVING**: type or field dropped. Conway encodings that use it are invalid in Dijkstra.

Unchanged types are omitted.

CIP tags use these sources:

- [CIP-0050](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0050) Pledge leverage-based staking rewards
- [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112) Observe Script Type
- [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118) Nested Transactions
- [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140) Ouroboros Peras
- [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159) Account Address Enhancement
- [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) Ouroboros Linear Leios
- [CIP-0167](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0167) Remove isValid from transactions
- [CIP-0176](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176) Non-segregated block body serialization
- [CIP-0181](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0181) Remove DRep requirement for reward withdrawals

Sections with no CIP tag are Dijkstra CDDL changes that none of the CIPs above specify.

---

# 1. block

**CHANGING.** Conway `block` is a 5-tuple. Dijkstra `block` is a 2-tuple.

**CIP:** [CIP-0176](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176). Related: [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164), [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140).

**Usage:** Block tools decode one body blob. Wallet tx builders that never touch blocks stay on the mempool format. The new body also carries Leios and Peras certificates.

**Motivation:** CIP-0176 says segregated encoding of nested transactions would be hard to specify and implement, because splitting and concatenating nested and non-nested parts needs offset tracking, buffering, and copying. The CIP also says segregated layout gives little practical benefit, since nodes already decode the full block, including witnesses, in one pass. The new 2-tuple writes each transaction in full before the next, which CIP-0176 says supports nested transactions and lets Peras and Leios certificates join the body hash as one hash of `block_body`.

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

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Header parsers must read the new Dijkstra header fields. Wallets that only build transactions can ignore them.

**Motivation:** CIP-0164 extends Praos blocks so a ranking block can announce an endorser block in its header. Nodes that receive the ranking-block header discover that endorser block and fetch it.

### 1.1.1 header_body

**CHANGING.** Conway ends with `protocol_version`. Dijkstra replaces that field and appends two more.

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Every Dijkstra header carries a Leios cert bit and an optional endorser-block announcement. The producer reports supported major version in `header_version_info`.

**Motivation:** CIP-0164 adds `block_body_contains_leios_cert` and a nullable `eb_references_announcement` so a ranking block can optionally certify a previously announced endorser block and announce one for the next ranking block. The CIP keeps both fields on every Dijkstra header so a header has fixed shape and a decoder never has to infer which trailing field it is reading.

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

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Header parsers stop reading `[major, minor]` from the header. Field 0 is the producer’s highest supported major. Field 1 is a self-reported software tag. Hard-fork votes still use `protocol_version`.

```
header_version_info =
  [ highest_supported_major_version : uint .size 4
  , self_reported_software_tag : uint .size 4
  ]
```

#### 1.1.1.3 eb_references_announcement

**ADDING.**

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Pool nodes and chain-sync clients use this pair to find and size the endorser block this producer just created. Wallets can ignore it.

**Motivation:** CIP-0164 says the announcement pairs the endorser-block hash with `eb_size` so a peer can budget the endorser-block fetch before requesting it. The two parts travel as one group that is either wholly present or `nil`.

```
eb_references_announcement =
  [ eb_hash : hash32
  , eb_size : uint .size 4 ; size of the EB references
  ]
```

The header carries this announcement pair. It does not embed the `eb_references` map. See [1.3](#13-eb_references).

## 1.2 block_body

**ADDING.** Replaces Conway `transaction_bodies`, `transaction_witness_sets`, `auxiliary_data_set`, and `invalid_transactions`.

**CIP:** [CIP-0176](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176). Related: [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164), [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140).

**Usage:** Block producers write whole transactions in order. After the tx list, the body may carry a Leios certificate and a Peras certificate. Decoders must read both cert slots even when they are `nil`.

**Motivation:** CIP-0176 replaces the four segregated body arrays with one body so each transaction is serialized in full before the next. CIP-0164 embeds the endorser-block certificate in the ranking-block body, and CIP-0140 adds a certificate to the block so a voting quorum can boost chain weight. CIP-0176 says hashing the new `block_body` as a whole lets those certificates join without further hashing changes.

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

**CIP:** [CIP-0176](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176). Related: [CIP-0167](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0167).

**Usage:** Indexers and block deserializers read body, witnesses, and aux data as a prefix, then the producer-set `is_valid` flag. Conway `[body, wits, bool, aux]` order is wrong for in-block txs.

**Motivation:** CIP-0176 serializes each in-block transaction in full, with `is_valid` set by the block producer, not the author. CIP-0167 says that flag is unsigned and not trusted on submission, so it stays off the author encoding. CIP-0176 puts the flag after auxiliary data so author fields stay a contiguous prefix.

```
block_transaction =
  [transaction_body, transaction_witness_set, auxiliary_data/ nil, bool]
```

See [2. transaction](#2-transaction) for body, witness, and aux-data changes.

### 1.2.2 leios_certificate

**ADDING.**

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** A ranking block that certifies an endorser block embeds this signer bitfield and aggregate BLS signature. Wallets do not build this object.

**Motivation:** CIP-0164 aggregates committee votes into a compact certificate that a ranking block includes to prove an endorser block is valid. The certificate is a nullable field that is always present in the body.

```
leios_certificate =
  [ signers   : bytes .size (0 .. 8192) ; bitfield with up to 65536 entries
  , signature : leios_signature
  ]
```

#### 1.2.2.1 leios_signature

**ADDING.** `leios_signature = bytes .size 48`

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Compressed BLS signature bytes on the Leios certificate.

**Motivation:** CIP-0164 uses BLS12-381 MinSig, so a certificate signature is a compressed 48-byte G1 point. The CIP chooses MinSig because vote traffic, not certificate size, dominates the on-wire cost of the voting layer.

### 1.2.3 peras_certificate

**ADDING.** `peras_certificate = bytes`

**CIP:** [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140)

**Usage:** A block may carry an opaque Peras certificate that boosts chain weight after a stake-committee vote. Serializers treat the bytes as opaque. Wallets mostly pass them through.

**Motivation:** CIP-0140 adds a certificate to the block so a quorum of votes can boost that block's weight and sharply cut rollback odds. Praos settlement is only probabilistic, and uses such as exchanges, partner chains, and bridges need high certainty in a short wait. CIP-0140 leaves the certificate format to a separate voting CIP; Dijkstra stores the bytes as opaque.

## 1.3 eb_references

**ADDING.** Ordered map from transaction hash to transaction size in bytes. The size is the transaction as encoded in a block body, including the trailing `is_valid` flag. That size is one byte more than the size the transaction fee is based on. Entry order is significant and must be preserved. Duplicate transaction hashes are forbidden.

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164). Related: [CIP-0176](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176), [CIP-0167](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0167).

**Usage:** Leios fetch clients encode the endorser block as this ordered hash→size map. Size uses in-block encoding, so it includes the trailing `is_valid` byte.

**Motivation:** CIP-0164 says endorser blocks carry transaction references rather than full bodies, so nodes do not re-transmit data already diffused and fetch only missing transactions. The ordered hash-to-size map keeps insertion order, forbids duplicates, and makes serialization deterministic. Size follows the in-block encoding from CIP-0176, including the producer `is_valid` flag from CIP-0167.

```
eb_references = nonempty_omap_sized16<hash32, uint .size 4>
```

No other Dijkstra rule references `eb_references`. The header carries `eb_references_announcement`: `[eb_hash, eb_size]`.

### 1.3.1 nonempty_omap_sized16

**ADDING.** Non-empty ordered map, `1*65535` entries, duplicate keys forbidden. Entry order is significant.

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Container type for the endorser-block map. Order is part of EB identity.

**Motivation:** CIP-0164 defines the endorser-block map as order-preserving with unique keys, so transaction sequence is kept and serialization stays deterministic. The CIP also says the endorser block *is* the map, because the block hash is the hash of those bytes.

---

# 2. transaction

**REPLACING.** Conway `transaction` is gone. Submitted transactions use `mempool_transaction`. In-block transactions use `block_transaction` ([1.2.1](#121-block_transaction)).

**CIP:** [CIP-0167](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0167), [CIP-0176](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176)

**Usage:** Serializers split two encodings. Submit uses the mempool tuple. Blocks use the in-block tuple with trailing `is_valid`.

**Motivation:** CIP-0167 removes `isValid` from standalone transaction CBOR because the author does not sign it, consensus supplies the value used for block validation, and untrusted submissions ignore the incoming flag. CIP-0176 keeps a producer-set `is_valid` on each in-block transaction, so submitted and in-block encodings split.

Conway:

```
transaction =
  [transaction_body, transaction_witness_set, bool, auxiliary_data/ nil]
```

## 2.1 mempool_transaction

**ADDING.** Replaces Conway `transaction`.

**CIP:** [CIP-0167](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0167)

**Usage:** Wallets and tx builders should submit the 3-tuple with no `is_valid` flag. Decoders may still accept the flag only as `true`. Nodes ignore the author flag. Next era drops the legacy 4-tuple.

**Motivation:** CIP-0167 says the submitted flag is not signed, cannot be trusted, and invites inconsistency because it is excluded from the transaction id. Removing it simplifies encoding and decoding and drops semantic ambiguity. The CIP keeps a legacy `true` only so mempool transactions at the hard-fork boundary still decode.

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

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112), [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118), [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159)

**Usage:** Tx builders gain guards, nested txs, direct deposits, and account-balance checks. Old bodies that omit keys 23–27 still encode if they use the new `guards` field rules.

**Motivation:** CIP-0112 replaces key 14 so a transaction can require a script with no matching spend, mint, or withdrawal, instead of dummy spends or withdraw-zero. CIP-0118 adds nested transactions so unbalanced or fee-less sub-transactions can settle swaps, Babel fees, and fee sponsorship with one-way communication. CIP-0159 adds direct deposits and balance intervals so account addresses can receive small ADA credits and transactions can check balances without a witness.

| Key | Conway | Dijkstra | Kind | CIP |
|---|---|---|---|---|
| 14 | `required_signers` | `guards` | **REPLACING** | [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112) |
| 23 | — | `sub_transactions` | **ADDING** | [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118) |
| 24 | — | `required_top_level_guards` | **ADDING** | [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118) |
| 25 | — | `direct_deposits` | **ADDING** | [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159) |
| 26 | — | `account_balance_intervals` | **ADDING** | [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159) |
| 27 | — | `starting_account_balance_intervals` | **ADDING** | [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159) |

### 2.2.1 guards

**REPLACING** `required_signers`.

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112). Related: [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118).

**Usage:** Field 14 can require a key signature or a script run with no spend, mint, or withdrawal. That replaces dummy spends and withdraw-zero. A Conway keyhash set still decodes. Script guards use the credential ordered-set form. Nested txs reuse this field. See [guard scripts](guard-scripts.md) for Plutus script purposes and how a script can run with no spend, mint, or withdrawal.

**Motivation:** CIP-0112 says scripts currently run only when the transaction performs the matching ledger action, so shared checks today use dummy spends or the withdraw-zero staking trick. The upgraded field lets a transaction require a key or a script with no such action. CIP-0118 needs this so sub-transactions can require scripts to run at the top level with the whole batch in view.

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

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Pool registration can carry a Leios voting key. Pools that skip the key stay valid.

**Motivation:** CIP-0164 requires voting stake pools to register one extra cryptographic key beside VRF and KES. The CIP extends the existing pool registration certificate so the voting key is registered, re-registered, and retired with the pool, with no new certificate type. A pool that skips the key still occupies a keyless committee seat and cannot sign.

##### 2.2.2.3.1 pool_params

**EXPANDING.** Optional `bls_key` is inserted after `vrf_keyhash`. Later fields shift by one when the new field is present.

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** A pool that wants a Leios voting seat re-registers with a BLS key and proof of possession. Builders must allow omit, `nil`, or the key pair. A Conway 9-tuple remains valid if the field is omitted.

**Motivation:** CIP-0164 carries the voting key in an optional `bls_key` field of pool parameters so a pool can join voting without a new certificate type. The field may be omitted or `nil` so Conway registrations stay valid, and a pool that skips the key occupies a keyless seat.

Conway tuple: `operator, vrf_keyhash, pledge, cost, margin, reward_account, pool_owners, relays, pool_metadata`

Dijkstra tuple: `operator, vrf_keyhash, ? bls_key, pledge, cost, margin, reward_account, pool_owners, relays, pool_metadata`

`bls_key` type: `bls_key/ nil`. Three encodings are valid: omit the field, encode `nil`, or encode the BLS pair. A Conway 9-tuple remains valid.

###### 2.2.2.3.1.1 bls_key

**ADDING.**

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Pool voting key plus proof of possession. This repo’s CDDL uses 192-byte pubkey and 96-byte proof.

**Motivation:** CIP-0164 requires a public key plus a proof of possession, because BLS aggregate signatures are otherwise open to rogue-key attacks. Only a key with a valid proof may occupy a committee seat or contribute to a certificate.

```
bls_key = [bls_pubkey : bytes .size 192, bls_possession_proof : bytes .size 96]
```

### 2.2.3 sub_transactions

**ADDING.** `sub_transactions = nonempty_oset<sub_transaction>`

**CIP:** [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118). Related: [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159).

**Usage:** A top-level tx can carry unbalanced or fee-less sub-txs. The batch must balance as a whole. CIP-0159 uses sub-txs so old Plutus scripts can sit beside new account fields.

**Motivation:** CIP-0118 lets a batch contain one top-level transaction and several sub-transactions that need not balance or pay fees on their own, so swaps, Babel fees, and DApp sponsorship can settle with one-way communication. CIP-0159 and CIP-0118 both use this isolation so older Plutus scripts can sit on the top level while a sub-transaction uses new account fields.

#### 2.2.3.1 sub_transaction

**ADDING.** Nested transaction. No `is_valid` flag.

**CIP:** [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118). Related: [CIP-0167](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0167).

**Usage:** Builders encode a nested tx as body + witnesses + optional aux data. Authors do not set `is_valid`. Partial sub-txs stay off the mempool.

**Motivation:** CIP-0118 encodes a sub-transaction as body, witnesses, and optional auxiliary data, with no author `is_valid` flag. CIP-0167 says that flag is not part of the serialization used by the transaction author. CIP-0118 also keeps partially valid transactions off the mempool, because they cannot be communicated as standalone network transactions.

```
sub_transaction =
  [sub_transaction_body, transaction_witness_set, auxiliary_data/ nil]
```

Witness set and aux data follow the same Dijkstra rules as a top-level transaction.

#### 2.2.3.2 sub_transaction_body

**ADDING.** Subset of `transaction_body`. Required keys: 0 (`set<transaction_input>`), 1 (`[* transaction_output]`). Optional keys: 3, 4, 5, 7, 8, 9, 11, 14 (`guards`), 15, 18, 19, 20, 21, 22, 24, 25, 26.

Absent vs top-level body: fee (2), collateral (13), collateral return (16), total collateral (17), `sub_transactions` (23), `starting_account_balance_intervals` (27).

**CIP:** [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118). Related: [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159).

**Usage:** A sub-tx cannot nest, pay its own fee, or carry collateral. The top-level tx pays the batch fee. Sub-txs may carry deposits and balance intervals.

**Motivation:** CIP-0118 forbids a sub-transaction from nesting, carrying collateral, or naming a fee, because the top-level transaction must supply collateral for every script in the batch and the final fee depends on the complete batch. CIP-0159 allows deposits and balance intervals on sub-transactions so those fields can sit beside older scripts on the top level.

### 2.2.4 required_top_level_guards

**ADDING.** `{+ credential => plutus_data/ nil}`

**CIP:** [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118). Related: [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112).

**Usage:** A sub-tx can require scripts that run at the top level and see the whole batch. The parent must list those credentials in top-level `guards` and supply redeemers.

**Motivation:** CIP-0118 says a sub-transaction builder may not see the full batch, so the sub-transaction names scripts that must run at the top level and may supply the argument those scripts receive. CIP-0112 supplies the guard scripts those names refer to; only top-level guard scripts see every sub-transaction.

### 2.2.5 direct_deposits

**ADDING.** `{+ reward_account => coin}`. Same map shape as `withdrawals`.

**CIP:** [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159)

**Usage:** A tx can credit ADA to a registered stake account with no UTxO output and no witness from that account. Builders must include deposits in the balance check. Phase 1 is ADA only.

**Motivation:** CIP-0159 says account addresses today cannot receive user deposits, and `minUTxO` makes a direct UTxO payment of a small fee impractical, so wallets and batchers are pushed toward ~1 ADA charges. Direct deposits let a user credit a registered account with no witness from that account. Phase 1 is ADA only because that is enough for those small-fee uses and is quicker to implement.

### 2.2.6 account_balance_intervals

**ADDING.** `{+ reward_account => account_balance_interval}`

**CIP:** [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159)

**Usage:** A tx is valid only if each named account’s ADA balance falls in the given interval. No witness from that credential is required.

**Motivation:** CIP-0159 proposes balance intervals so a transaction can depend on an account balance without requiring global exact-balance state. Checking an interval is cheap in Phase 1, like a slot interval, and needs no witness from that credential. Incrementing the balance does not invalidate other transactions until an interval bound is met.

#### 2.2.6.1 account_balance_interval

**ADDING.**

**CIP:** [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159)

**Usage:** Builders encode a half-open range, or a bare `coin` for an exact balance. A bare `coin` is not rewritten to `[n, n+1)`.

**Motivation:** CIP-0159 uses half-open bounds so a transaction can require a balance range. For ADA, a bare `coin` is a first-class exact assertion, kept distinct from `[n, n+1)` so a Plutus script can tell them apart.

```
account_balance_interval =
  [inclusive_lower_bound : coin, exclusive_upper_bound : coin/ nil]
  / [inclusive_lower_bound : coin/ nil, exclusive_upper_bound : coin]
  / coin
```

### 2.2.7 starting_account_balance_intervals

**ADDING.** Same map type as `account_balance_intervals`. Top-level body only.

**CIP:** [CIP-0159](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0159). Related: [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118).

**Usage:** Nested txs run sub-txs first, so top-level intervals see later balances. This field asserts balances at the start of the whole tx. Scripts do not see it.

**Motivation:** CIP-0159 says nested transactions process sub-transactions before the top level, so a top-level `account_balance_intervals` map sees balances those sub-transactions already moved. `account_balance_intervals` cannot assert the balances at the start of the whole transaction, so this top-level field fills that gap. CIP-0118 supplies the nested-transaction processing order this gap comes from.

### 2.2.8 proposal_procedures

Governance actions keep Conway tags. Nested `protocol_param_update` and `protocol_version` change.

#### 2.2.8.1 protocol_param_update

**EXPANDING.** Keys 0–33 stay. Keys 34–56 are **ADDING**.

**Usage:** Governance parameter-change actions and param codecs must accept the new keys. Wallets that display protocol parameters need the new fields.

| Key | Type | Meaning | CIP |
|---|---|---|---|
| 34 | `uint .size 4` | max refScript size per block | — |
| 35 | `uint .size 4` | max refScript size per tx | — |
| 36 | `positive_word32` | refScript cost stride | — |
| 37 | `positive_interval` | refScript cost multiplier | — |
| 38 | `max_pledge_leverage` | max pledge leverage | [CIP-0050](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0050) |
| 39 | `unit_interval` | min pool margin | — |
| 40 | `uint .size 4` | Leios announcement period ms | [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) |
| 41 | `uint .size 4` | Leios vote period ms | [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) |
| 42 | `uint .size 4` | Leios diffusion period ms | [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) |
| 43 | `uint .size 2` | Leios committee size | [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) |
| 44 | `unit_interval` | Leios quorum stake threshold | [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) |
| 45 | `uint .size 4` | max endorser block references size | [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) |
| 46 | `uint .size 4` | max endorser block txs size | [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) |
| 47 | `ex_units` | max endorser block ex units | [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) |
| 48 | `uint .size 4` | max ref script size per endorser block | [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) |
| 49 | `slot_interval` | Peras minimum candidate block age in slots | [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140) |
| 50 | `positive_interval` | Peras healing factor | [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140) |
| 51 | `uint .size 2` | Peras certificate boost | [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140) |
| 52 | `uint .size 2` | Peras target committee size | [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140) |
| 53 | `nil / uint .size 4` | Peras bootstrap round | [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140) |
| 54 | `unit_interval` | Peras quorum threshold safety margin | [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140) |
| 55 | `coin` | minfee per multi-asset byte overhead in ref inputs | — |
| 56 | `coin` | minfee per datum byte in ref inputs | — |

Key 38 usage: governance can cap reward-eligible stake by pledge leverage. Pool registration does not carry this value.

**Motivation (key 38):** CIP-0050 says current reward parameters `k` and `a₀` do not stop Sybil pool-splitting: an operator can run many low-pledge pools and still earn nearly full rewards. The new pledge-leverage parameter caps reward-eligible stake when a pool’s stake is high relative to its pledge.

Keys 40–48 usage: Leios timing is milliseconds on the wire. Nodes use these for voting windows, committee size, and endorser-block limits.

**Motivation (keys 40–48):** CIP-0164 adds these Leios parameters so governance can tune announcement, vote, and diffusion windows, committee size, quorum, and endorser-block size and Plutus limits. The CIP says those limits exist so endorser blocks and their transactions diffuse and validate in time, and it encodes the timing values in milliseconds so sub-second values stay expressible.

Keys 49–54 usage: Peras settlement and committee settings. Key 53 `nil` is distinct from omit.

##### 2.2.8.1.1 cost_models

**EXPANDING.** Conway already accepted key 3 through the catch-all `* 3 .. 255 => [* int64]`. Dijkstra names Plutus v4 as `? 3 : [* int64]` and shrinks the catch-all to `* 4 .. 255`. Old encodings stay valid. CDDL comment: Plutus v4 cost-model integer count is TBD.

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112), [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118)

**Usage:** Nodes and builders that run Plutus v4 scripts need a cost model at language key 3.

##### 2.2.8.1.2 positive_word32

**ADDING.** `1 .. max_word32`

##### 2.2.8.1.3 max_word32

**ADDING.** `4294967295`

##### 2.2.8.1.4 positive_interval

**ADDING.** `#6.30([positive_int, positive_int])`

##### 2.2.8.1.5 max_pledge_leverage

**ADDING.** `nonnegative_interval/ nil`

**CIP:** [CIP-0050](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0050)

**Usage:** Codecs encode pledge leverage as a rational or `nil`. `nil` is the encoding for “no cap” on the wire; CIP-0050 itself specifies range `1 ≤ L ≤ 10,000`.

**Motivation:** CIP-0050 adds maximum pledge leverage `L` because `k` limits stake per pool but not how many pools one entity runs, and `a₀` is too weak to force meaningful pledge. `L` caps reward-eligible stake by pledge so severely under-pledged pools stop earning full rewards, while well-pledged or small pools stay largely unaffected.

##### 2.2.8.1.6 slot_interval

**ADDING.** `uint .size 4`. Same encoding as `epoch_interval`.

**CIP:** [CIP-0140](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0140)

**Usage:** Slot-count type for Peras minimum candidate block age.

#### 2.2.8.2 protocol_version

**EXPANDING.** Still `[major_protocol_version, uint .size 4]`. Used by `hard_fork_initiation_action`. Removed from the block header ([1.1.1](#111-header_body)).

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Hard-fork actions still carry protocol version. Headers no longer do.

**Motivation:** CIP-0164 says Leios changes consensus, requires a hard-fork event, and needs a new ledger era because the block format changes. Hard-fork actions still carry protocol version for that reason.

##### 2.2.8.2.1 major_protocol_version

**EXPANDING.** `0 .. 13` (Conway: `0 .. 12`).

**CIP:** [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164)

**Usage:** Hard-fork initiation may name major 13 for the Dijkstra era. CIP-0164 requires a new major because Leios changes consensus; it does not name the number 13.

**Motivation:** CIP-0164 says Leios changes the consensus algorithm used to create a valid chain and thus requires a new major protocol version.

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

Key 8:

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112), [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118)

**Usage:** Witness sets can carry Plutus v4 scripts used by guards and nested txs.

**Motivation:** CIP-0112 requires a new Plutus language version because the script context gains observer/guard data. CIP-0118 requires PlutusV4 because nested transactions change what a valid transaction is. Witness sets therefore need a slot for Plutus v4 scripts.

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

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112). Related: [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118).

**Usage:** Tx builders attach a guarding redeemer for each Plutus guard, indexed into `guards`. Native guards need no redeemer. Closed Conway tag enums reject Dijkstra txs that run guards.

**Motivation:** CIP-0112 adds an Observe/guard script purpose so a Plutus validator can run with no matching ledger action. A Plutus guard needs a redeemer for that new purpose. CIP-0118 reuses those guards so nested transactions can require top-level scripts.

## 2.4 auxiliary_data

**EXPANDING** through `auxiliary_data_map`. The three outer formats stay.

### 2.4.1 auxiliary_data_map

**EXPANDING.** Adds `? 5 : [* plutus_v4_script]`.

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112), [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118)

**Usage:** Auxiliary data maps can carry Plutus v4 scripts.

**Motivation:** CIP-0112 requires a new Plutus language version for the new script context. CIP-0118 requires PlutusV4 for nested transactions. Both CIPs need a place to carry those Plutus v4 scripts, including auxiliary data.

### 2.4.2 auxiliary_data_array

**EXPANDING** through nested `native_script`. See [2.5.1](#251-native_script). The array shape itself stays. Old encodings stay valid.

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112)

**Usage:** Auxiliary native scripts may use the new guard constructor.

**Motivation:** CIP-0112 extends native scripts so they can require that a named script observed the transaction. Native scripts in auxiliary data use that same extended form.

## 2.5 script

**EXPANDING.** Adds `(4, plutus_v4_script)`. Native scripts also expand. Used in witness sets, `script_ref` on outputs, and auxiliary data.

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112), [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118)

**Usage:** Serializers must accept Plutus v4. Guards and nested txs need v4. V1–V3 scripts stay valid on txs that do not use those features.

**Motivation:** CIP-0112 says changing the script context needs a new Plutus language version, and old scripts cannot run in a transaction that uses the new observer/guard field. CIP-0118 likewise requires PlutusV4 because nested transactions change transaction structure and validity.

Dijkstra adds the script arm and `plutus_v4_script`. The hash-tag comment `"\x04"` for Plutus V4 was already in Conway.

### 2.5.1 native_script

**EXPANDING.** Adds `script_require_guard`. Variants 0–5 stay.

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112)

**Usage:** Native-script parsers must accept constructor 6. A native policy can require a guard credential without wrapping itself in Plutus.

**Motivation:** CIP-0112 adds a native-script assertion that a script hash is among the required observers/guards, so that script must run successfully. The CIP says this lets UTxOs share one spending condition through a native script instead of re-running the same spending checks.

#### 2.5.1.1 script_require_guard

**ADDING.** `(6, credential)`

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112)

**Usage:** Native script succeeds only if the named credential is in `guards` and is satisfied.

**Motivation:** CIP-0112 lets a native script require that a given script observed the transaction. Presence in the required list means that script was executed successfully, which the CIP presents as a clear replacement for redundant spending-script checks.

### 2.5.2 plutus_v4_script

**ADDING.** `plutus_v4_script = bytes`

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112), [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118)

**Usage:** Opaque Plutus v4 bytes. Hash with tag `"\x04"`.

**Motivation:** CIP-0112 requires a new Plutus version for the new script context. CIP-0118 requires PlutusV4 for nested transactions and top-level guards. The new script type holds those Plutus v4 bytes.

## 2.6 language

**EXPANDING.** `0 .. 3` (Conway: `0 .. 2`). Language id 3 is Plutus v4. Used with scripts and cost models.

**CIP:** [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112), [CIP-0118](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0118)

**Usage:** Language id 3 selects Plutus v4 cost models and script hashes.

**Motivation:** CIP-0112 says the new observer/guard context needs a new Plutus language version. CIP-0118 requires PlutusV4 because nested transactions change validity and transaction structure. Language id 3 names that version.

## 2.7 withdrawals

No CDDL change. Key 5 stays `withdrawals = {+ reward_account => coin}`.

**CIP:** [CIP-0181](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0181)

**Usage:** Encoding of a reward withdrawal stays the same. Wallets and submit tools must stop treating missing DRep, Abstain, or No Confidence delegation as a withdrawal failure. Claim-rewards flow must not require a DRep step.

**Motivation:** CIP-0181 says Conway blocks reward withdrawal unless the stake credential is delegated for voting, which forces holders to combine two distinct decisions just to claim earned rewards. That gating also pressures wallets toward convenience delegation and can concentrate voting power. The CIP decouples reward withdrawal from governance delegation.

---

# 3. Removed types

These Conway types have no Dijkstra rule:

| Type | Reason | CIP |
|---|---|---|
| `transaction` | **REPLACING** by `mempool_transaction` and `block_transaction` | [CIP-0167](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0167), [CIP-0176](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176) |
| `transaction_index` | Block no longer indexes invalid txs | [CIP-0176](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0176) |
| `required_signers` | **REPLACING** by `guards` | [CIP-0112](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0112) |
| `account_registration_cert` | Cert tag 0 dropped | — |
| `account_unregistration_cert` | Cert tag 1 dropped | — |
| `redeemer` | Array redeemers dropped | — |
| `nonempty_list` | Witness containers now `nonempty_set` | — |

`protocol_version` is not removed. It leaves the header and stays on hard-fork actions.

**Motivation:** CIP-0167 and CIP-0176 split Conway `transaction` into a submitted encoding and an in-block encoding, because the author flag is untrusted and in-block transactions now serialize in full. CIP-0176 drops `transaction_index` because invalidity is a trailing flag on each in-block transaction, not a block-level index list. CIP-0112 replaces `required_signers` with a credential set so a transaction can require a script as well as a key.
