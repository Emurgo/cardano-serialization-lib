# Compatible expand changes (2/10 verified ; 0/10 done)

A change belongs here only when implementing it edits an existing protocol type, field, constructor, or function, and only by expanding that entity. Both the old Conway encoding and the new Dijkstra encoding of that entity must still parse into the expanded version.

A CHANGES.md section whose kind is CHANGING, REPLACING, or REMOVING stays out when some old encodings can no longer parse. A tightening that rejects previously valid bytes stays out. A new type that 01_ZERO_CONFLICT.md already defines stays out. Wiring that new type into an existing entity belongs here when that wiring is the expansion.

A parent section that mixes compatible expansion with an incompatible nested change lists only the compatible expansion.

Each subsection below:

- names the CHANGES.md section
- quotes the CHANGES.md kind
- quotes the Conway CDDL and the Dijkstra CDDL
- states why both encodings parse into the expanded Rust type
- names the folder, module, and file
- gives the Rust declaration and the code to add or edit
- states imports and type dependencies in both directions

Land the 01 types first. Land order inside this file follows dependencies: language first, then script and witness and auxiliary-data expansions that need `LanguageKind::PlutusV4`, then the remaining expansions.

These CHANGES.md sections stay out:

- CHANGING or REPLACING with a different shape, including [1. block](../CHANGES.md#1-block), [1.1.1 header_body](../CHANGES.md#111-header_body), [2. transaction](../CHANGES.md#2-transaction), and [2.3.2 redeemers](../CHANGES.md#232-redeemers)
- tightening that rejects old bytes, including [1.1.1.1 vrf_cert](../CHANGES.md#1111-vrf_cert), [2.2.9.1.1 multiasset](../CHANGES.md#22911-multiasset), [2.3.1 bootstrap_witness](../CHANGES.md#231-bootstrap_witness), and the duplicate-reject rename in [2.3 transaction_witness_set](../CHANGES.md#23-transaction_witness_set)
- REMOVING certificate tags 0 and 1 in [2.2.2 certificates](../CHANGES.md#222-certificates)
- [2.2.3 sub_transactions](../CHANGES.md#223-sub_transactions) and its children: those are new types, and `sub_transaction_body` uses `guards`
- [2.2.8.2 protocol_version](../CHANGES.md#2282-protocol_version) and [2.2.8.2.1 major_protocol_version](../CHANGES.md#22821-major_protocol_version): `ProtocolVersion` already stores `major` as `u32` and already decodes major 13
- [2.7 withdrawals](../CHANGES.md#27-withdrawals): no CDDL change
- [2.4 auxiliary_data](../CHANGES.md#24-auxiliary_data) and [2.4.2 auxiliary_data_array](../CHANGES.md#242-auxiliary_data_array): the outer formats stay; the map expand is [2.4.1](#--241-auxiliary_data_map); the array expand follows [2.5.1](#--251-native_script-and-2511-script_require_guard)
- [2.2.2.3 pool_registration_cert](../CHANGES.md#2223-pool_registration_cert): the cert tag stays; the expand is [2.2.2.3.1](#--22231-pool_params)
- [2.2.8.1.1 cost_models](../CHANGES.md#22811-cost_models): `Costmdls` already keys by `Language`; naming key 3 is the language expand in [2.6](#--26-language)

Key 23 `sub_transactions` on `transaction_body` stays out of [2.2](#--22-transaction_body). Adding keys 24–27 does not need that type.

See previous decisions: [DIJK-0002](99_DECISIONS.md#dijk-0002).

---

## [ ] 2.2 transaction_body

Status: VERIFIED PROPOSAL

CHANGES.md: [2.2 transaction_body](../CHANGES.md#22-transaction_body).

See previous decisions: [DIJK-0022](99_DECISIONS.md#dijk-0022).

CHANGES.md kind: **CHANGING** and **EXPANDING**. This entry keeps only the optional-key expansion for keys 24–27.

Conway CDDL:

```
transaction_body =
  {   0  : set<transaction_input>
  ,   1  : [* transaction_output]
  ,   2  : coin
  , ? 3  : slot
  , ? 4  : certificates
  , ? 5  : withdrawals
  , ? 7  : auxiliary_data_hash
  , ? 8  : slot
  , ? 9  : mint
  , ? 11 : script_data_hash
  , ? 13 : nonempty_set<transaction_input>
  , ? 14 : required_signers
  , ? 15 : network_id
  , ? 16 : transaction_output
  , ? 17 : coin
  , ? 18 : nonempty_set<transaction_input>
  , ? 19 : voting_procedures
  , ? 20 : proposal_procedures
  , ? 21 : coin
  , ? 22 : positive_coin
  }
```

Dijkstra CDDL adds:

```
  , ? 23 : sub_transactions
  , ? 24 : required_top_level_guards
  , ? 25 : direct_deposits
  , ? 26 : account_balance_intervals
  , ? 27 : starting_account_balance_intervals
```

and changes key 14 to `guards`.

Keep this entry for keys 24–27 only. A Conway body omits those keys and still parses after the map decoder accepts them. A Dijkstra body that adds only those optional keys also parses. Key 14 stays `required_signers` in this entry. A Dijkstra body whose key 14 is a credential ordered set needs [2.2.1](#--221-guards). Key 23 stays out. Nested CHANGING encodings on outputs, certificates, and `proposal_procedures` stay out.

Folder: existing modules. Edit:

- `rust/src/protocol_types/transaction_body.rs`
- `rust/src/serialization/transaction_body.rs`

Add four optional fields on `TransactionBody`. Keep `required_signers` until [2.2.1](#--221-guards). Add getters and setters in the same pattern as `set_donation`. Initialize the new fields to `None` in `new_tx_body`.

Imports: none beyond `crate::*`. Relies on 01 types `RequiredTopLevelGuards`, `DirectDeposits`, `AccountBalanceIntervals`, and `StartingAccountBalanceIntervals`. Later user: nested `sub_transaction_body` keys 24–26, after those types exist.

```rust
// rust/src/protocol_types/transaction_body.rs
// add after current_treasury_value
    pub(crate) required_top_level_guards: Option<RequiredTopLevelGuards>,
    pub(crate) direct_deposits: Option<DirectDeposits>,
    pub(crate) account_balance_intervals: Option<AccountBalanceIntervals>,
    pub(crate) starting_account_balance_intervals: Option<StartingAccountBalanceIntervals>,
```

```rust
// rust/src/protocol_types/transaction_body.rs
// add on impl TransactionBody, after current_treasury_value()
    pub fn set_required_top_level_guards(&mut self, required_top_level_guards: &RequiredTopLevelGuards) {
        self.required_top_level_guards = Some(required_top_level_guards.clone());
    }

    pub fn required_top_level_guards(&self) -> Option<RequiredTopLevelGuards> {
        self.required_top_level_guards.clone()
    }

    pub fn set_direct_deposits(&mut self, direct_deposits: &DirectDeposits) {
        self.direct_deposits = Some(direct_deposits.clone());
    }

    pub fn direct_deposits(&self) -> Option<DirectDeposits> {
        self.direct_deposits.clone()
    }

    pub fn set_account_balance_intervals(&mut self, account_balance_intervals: &AccountBalanceIntervals) {
        self.account_balance_intervals = Some(account_balance_intervals.clone());
    }

    pub fn account_balance_intervals(&self) -> Option<AccountBalanceIntervals> {
        self.account_balance_intervals.clone()
    }

    pub fn set_starting_account_balance_intervals(
        &mut self,
        starting_account_balance_intervals: &StartingAccountBalanceIntervals,
    ) {
        self.starting_account_balance_intervals = Some(starting_account_balance_intervals.clone());
    }

    pub fn starting_account_balance_intervals(&self) -> Option<StartingAccountBalanceIntervals> {
        self.starting_account_balance_intervals.clone()
    }
```

```rust
// rust/src/protocol_types/transaction_body.rs
// in new_tx_body, after current_treasury_value: None,
            required_top_level_guards: None,
            direct_deposits: None,
            account_balance_intervals: None,
            starting_account_balance_intervals: None,
```

```rust
// rust/src/serialization/transaction_body.rs
// add to the serialize map-length sum, after current_treasury_value
                + opt64_non_empty(&self.required_top_level_guards)
                + opt64_non_empty(&self.direct_deposits)
                + opt64_non_empty(&self.account_balance_intervals)
                + opt64_non_empty(&self.starting_account_balance_intervals),
```

```rust
// rust/src/serialization/transaction_body.rs
// after the donation serialize arm
        if let Some(field) = &self.required_top_level_guards {
            if !field.is_none_or_empty() {
                serializer.write_unsigned_integer(24)?;
                field.serialize(serializer)?;
            }
        }
        if let Some(field) = &self.direct_deposits {
            if !field.is_none_or_empty() {
                serializer.write_unsigned_integer(25)?;
                field.serialize(serializer)?;
            }
        }
        if let Some(field) = &self.account_balance_intervals {
            if !field.is_none_or_empty() {
                serializer.write_unsigned_integer(26)?;
                field.serialize(serializer)?;
            }
        }
        if let Some(field) = &self.starting_account_balance_intervals {
            if !field.is_none_or_empty() {
                serializer.write_unsigned_integer(27)?;
                field.serialize(serializer)?;
            }
        }
```

`DirectDeposits` accepts an empty map when it is built or decoded. CBOR encoding of `TransactionBody` omits key 25 when `direct_deposits` is empty, as the code above does. Decoding accepts an empty map at key 25, and re-encoding that body drops the key. Transaction building validates emptiness in [20 `TransactionBuilder`](20_BUILDERS.md#transactionbuilder).

```rust
// rust/src/serialization/transaction_body.rs
// declare beside donation
            let mut required_top_level_guards = None;
            let mut direct_deposits = None;
            let mut account_balance_intervals = None;
            let mut starting_account_balance_intervals = None;
```

```rust
// rust/src/serialization/transaction_body.rs
// add deserialize arms before unknown_key
                        24 => {
                            if required_top_level_guards.is_some() {
                                return Err(DeserializeFailure::DuplicateKey(Key::Uint(24)).into());
                            }
                            required_top_level_guards = Some(
                                (|| -> Result<_, DeserializeError> {
                                    read_len.read_elems(1)?;
                                    Ok(RequiredTopLevelGuards::deserialize(raw)?)
                                })()
                                    .map_err(|e| e.annotate("required_top_level_guards"))?,
                            );
                        }
                        25 => {
                            if direct_deposits.is_some() {
                                return Err(DeserializeFailure::DuplicateKey(Key::Uint(25)).into());
                            }
                            direct_deposits = Some(
                                (|| -> Result<_, DeserializeError> {
                                    read_len.read_elems(1)?;
                                    Ok(DirectDeposits::deserialize(raw)?)
                                })()
                                    .map_err(|e| e.annotate("direct_deposits"))?,
                            );
                        }
                        26 => {
                            if account_balance_intervals.is_some() {
                                return Err(DeserializeFailure::DuplicateKey(Key::Uint(26)).into());
                            }
                            account_balance_intervals = Some(
                                (|| -> Result<_, DeserializeError> {
                                    read_len.read_elems(1)?;
                                    Ok(AccountBalanceIntervals::deserialize(raw)?)
                                })()
                                    .map_err(|e| e.annotate("account_balance_intervals"))?,
                            );
                        }
                        27 => {
                            if starting_account_balance_intervals.is_some() {
                                return Err(DeserializeFailure::DuplicateKey(Key::Uint(27)).into());
                            }
                            starting_account_balance_intervals = Some(
                                (|| -> Result<_, DeserializeError> {
                                    read_len.read_elems(1)?;
                                    Ok(StartingAccountBalanceIntervals::deserialize(raw)?)
                                })()
                                    .map_err(|e| e.annotate("starting_account_balance_intervals"))?,
                            );
                        }
```

```rust
// rust/src/serialization/transaction_body.rs
// add to the Ok(Self { ... }) constructor
                required_top_level_guards,
                direct_deposits,
                account_balance_intervals,
                starting_account_balance_intervals,
```

`new_tx_body` is not the only `TransactionBody { ... }` constructor. `TransactionBuilder::build_and_size` in `rust/src/builders/tx_builder.rs` also writes the struct. Initialize the four new fields to `None` there as well.

```rust
// rust/src/builders/tx_builder.rs
// in build_and_size, after current_treasury_value: self.current_treasury_value.clone(),
            required_top_level_guards: None,
            direct_deposits: None,
            account_balance_intervals: None,
            starting_account_balance_intervals: None,
```

`TxBodyNames` in `rust/src/serialization/map_names/tx_body_names.rs` currently stops at `ReferenceInputs = 18`. The body codec uses integer keys directly. Leave that enum unchanged unless a later edit starts using it for keys 24–27.

---

## [ ] 2.2.1 guards

Status: VERIFIED PROPOSAL

CHANGES.md: [2.2.1 guards](../CHANGES.md#221-guards).

See previous decisions: [DIJK-0020](99_DECISIONS.md#dijk-0020).

CHANGES.md kind: **REPLACING** `required_signers`.

Conway CDDL:

```
nonempty_set<a0> = #6.258([+ a0])/ [+ a0]
required_signers = nonempty_set<addr_keyhash>
```

Dijkstra CDDL:

```
nonempty_set<a0> = #6.258([+ a0])/ [+ a0]
nonempty_oset<a0> = #6.258([+ a0])/ [+ a0]
guards = nonempty_set<addr_keyhash>/ nonempty_oset<credential>
```

Keep this entry. The CHANGES label is REPLACING, and nested-transaction types stayed out of 01 because they depend on `Guards`. The encoding test still passes. Conway key 14 is a nonempty set of 28-byte key hashes, tagged or untagged. That same byte form is the first arm of Dijkstra `guards`. The proposed `Guards` decoder peeks the first element: a byte string takes the key-hash arm and calls the existing `Ed25519KeyHashes` decoder, which already accepts the Conway form. A credential is a 2-array, so the new arm is distinct. Both the Conway key-hash encoding and the Dijkstra credential encoding parse into `Guards`.

Folder: new module `guards`, beside `transaction_body.rs`. New files:

- `rust/src/protocol_types/guards.rs`
- `rust/src/serialization/guards.rs`

Then edit `TransactionBody` key 14.

Register in `rust/src/protocol_types/mod.rs`:

```rust
mod guards;
pub use guards::*;
```

Register in `rust/src/serialization/mod.rs`:

```rust
mod guards;
```

Imports: `use crate::*;`. Relies on existing `Ed25519KeyHashes`, `Credentials`, and `Credential`. Later users: Dijkstra `TransactionBody` key 14, and later `SubTransactionBody` key 14.

Keep `set_required_signers` and `required_signers` as helpers that read and write the keyhash arm, so Conway callers still compile. Store the field as `guards`.

```rust
// rust/src/protocol_types/guards.rs
use crate::*;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub enum GuardsEnum {
    KeyHashes(Ed25519KeyHashes),
    Credentials(Credentials),
}

#[wasm_bindgen]
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, JsonSchema)]
pub struct Guards(pub(crate) GuardsEnum);

impl_to_from!(Guards);

impl NoneOrEmpty for Guards {
    fn is_none_or_empty(&self) -> bool {
        match &self.0 {
            GuardsEnum::KeyHashes(hashes) => hashes.is_none_or_empty(),
            GuardsEnum::Credentials(creds) => creds.len() == 0,
        }
    }
}

#[wasm_bindgen]
impl Guards {
    pub fn new_key_hashes(key_hashes: &Ed25519KeyHashes) -> Self {
        Self(GuardsEnum::KeyHashes(key_hashes.clone()))
    }

    pub fn new_credentials(credentials: &Credentials) -> Self {
        Self(GuardsEnum::Credentials(credentials.clone()))
    }

    pub fn key_hashes(&self) -> Option<Ed25519KeyHashes> {
        match &self.0 {
            GuardsEnum::KeyHashes(hashes) => Some(hashes.clone()),
            GuardsEnum::Credentials(_) => None,
        }
    }

    pub fn credentials(&self) -> Option<Credentials> {
        match &self.0 {
            GuardsEnum::Credentials(creds) => Some(creds.clone()),
            GuardsEnum::KeyHashes(_) => None,
        }
    }
}
```

Save the position before `skip_set_tag`, peek the first element, rewind, then call the existing collection decoder, which itself calls `skip_set_tag`.

```rust
// rust/src/serialization/guards.rs
use crate::*;
use crate::serialization::utils::skip_set_tag;
use std::io::SeekFrom;

impl cbor_event::se::Serialize for Guards {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        match &self.0 {
            GuardsEnum::KeyHashes(hashes) => hashes.serialize(serializer),
            GuardsEnum::Credentials(creds) => creds.serialize(serializer),
        }
    }
}

impl Deserialize for Guards {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let start = raw.as_mut_ref().seek(SeekFrom::Current(0)).unwrap();
            let _ = skip_set_tag(raw)?;
            let len = raw.array()?;
            let first_is_credential = match len {
                cbor_event::Len::Len(0) => false,
                _ => raw.cbor_type()? == CBORType::Array,
            };
            raw.as_mut_ref().seek(SeekFrom::Start(start)).unwrap();
            if first_is_credential {
                Ok(Guards::new_credentials(&Credentials::deserialize(raw)?))
            } else {
                Ok(Guards::new_key_hashes(&Ed25519KeyHashes::deserialize(raw)?))
            }
        })()
        .map_err(|e| e.annotate("Guards"))
    }
}
```

```rust
// rust/src/protocol_types/transaction_body.rs
// replace
//     pub(crate) required_signers: Option<Ed25519KeyHashes>,
// with
    // JSON field rename: old name `required_signers`, new name `guards`.
    pub(crate) guards: Option<Guards>,
```

`TransactionBody` derives serde, so the JSON key also changes from `required_signers` to `guards`. The value takes the `Guards` form, `{ "KeyHashes": [...] }` or `{ "Credentials": [...] }`. Add no serde alias for `required_signers`.

```rust
// rust/src/protocol_types/transaction_body.rs
// replace set_required_signers / required_signers with
    pub fn set_required_signers(&mut self, required_signers: &Ed25519KeyHashes) {
        self.guards = Some(Guards::new_key_hashes(required_signers));
    }

    pub fn required_signers(&self) -> Option<Ed25519KeyHashes> {
        self.guards.as_ref().and_then(|guards| guards.key_hashes())
    }

    pub fn set_guards(&mut self, guards: &Guards) {
        self.guards = Some(guards.clone());
    }

    pub fn guards(&self) -> Option<Guards> {
        self.guards.clone()
    }
```

```rust
// rust/src/protocol_types/transaction_body.rs
// in new_tx_body, replace required_signers: None with
            guards: None,
```

```rust
// rust/src/serialization/transaction_body.rs
// replace every required_signers use with guards
// serialize length: opt64_non_empty(&self.guards)
// serialize key 14: self.guards
// deserialize local: let mut guards = None;
// deserialize key 14: Guards::deserialize(raw), annotate "guards"
// constructor field: guards,
```

Update `rust/src/utils.rs` and other `body.required_signers` field reads to `body.guards`. `TransactionBuilder::build_and_size` in `rust/src/builders/tx_builder.rs` writes the struct field `required_signers:`. That write must become `guards:` as well. Public `set_required_signers` stays.

```rust
// rust/src/builders/tx_builder.rs
// in build_and_size, replace
//     required_signers: self.required_signers.to_option(),
// with
            guards: self.required_signers.to_option().map(|hashes| Guards::new_key_hashes(&hashes)),
```

Land this before any later nested-tx body that stores `guards`.

---

## [ ] 2.2.2.3.1 pool_params

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.2.3.1 pool_params](../CHANGES.md#22231-pool_params). Parent cert: [2.2.2.3 pool_registration_cert](../CHANGES.md#2223-pool_registration_cert).

CHANGES.md kind: **EXPANDING**. Optional `bls_key` is inserted after `vrf_keyhash`. Parent cert kind: **EXPANDING** through `pool_params`. Cert tag 3 stays.

Conway CDDL:

```
pool_params =
  ( operator       : pool_keyhash
  , vrf_keyhash    : vrf_keyhash
  , pledge         : coin
  , cost           : coin
  , margin         : unit_interval
  , reward_account : reward_account
  , pool_owners    : set<addr_keyhash>
  , relays         : [* relay]
  , pool_metadata  : pool_metadata/ nil
  )
```

Dijkstra CDDL:

```
pool_params =
  (   operator       : pool_keyhash
  ,   vrf_keyhash    : vrf_keyhash
  , ? bls_key        : bls_key/ nil
  ,   pledge         : coin
  ,   cost           : coin
  ,   margin         : unit_interval
  ,   reward_account : reward_account
  ,   pool_owners    : set<addr_keyhash>
  ,   relays         : [* relay]
  ,   pool_metadata  : pool_metadata/ nil
  )
```

Keep this entry. A Conway 9-tuple omits `bls_key`. After `vrf_keyhash` the next item is `pledge`, a coin, so the proposed decoder takes the omit path and still parses the Conway tuple. Dijkstra encodings may omit the field, write `nil`, or write the BLS pair. All three parse. Registration length 10 stays valid for the Conway case. Length 11 covers a registration that carries the new field.

Folder: existing modules. Edit:

- `rust/src/protocol_types/certificates/pool_registration.rs`
- `rust/src/serialization/certificates/pool_registration.rs`

Represent omit as `None`, explicit `nil` as `Some(None)`, and the pair as `Some(Some(BlsKey))`. Keep `PoolParams::new` as the Conway constructor and set `bls_key: None`. Store that nested `Option` on the struct. Do not export `Option<Option<BlsKey>>` from WASM. Getter `has_bls_key` reports whether the field is present. Getter `bls_key` returns the pair or `None` when the field is omitted or `nil`. Add `set_bls_key` and `omit_bls_key`. Default serialize omits the field, so a Conway value round-trips as a 9-tuple. `BlsKey` must derive `Hash` and `Ord` because `PoolParams` derives those traits.

After `vrf_keyhash`, peek the next item. `nil` or a 2-array means the optional field is present. A coin means the field was omitted. That peek works for both standalone `PoolParams` and embedded decode inside `PoolRegistration`.

Imports: none beyond `crate::*`. Relies on 01 type `BlsKey`. Later user: none in this file.

```rust
// rust/src/protocol_types/certificates/pool_registration.rs
// add on PoolParams after vrf_keyhash
    pub(crate) bls_key: Option<Option<BlsKey>>,
```

Open JSON decision: derived serde writes both `None` and `Some(None)` as `null`, so JSON loses an explicit `nil`. Choose a wrapper like `MaxPledgeLeverage` or a custom serde form before release.

```rust
// rust/src/protocol_types/certificates/pool_registration.rs
// in PoolParams::new, add
            bls_key: None,
```

```rust
// rust/src/protocol_types/certificates/pool_registration.rs
    pub fn has_bls_key(&self) -> bool {
        self.bls_key.is_some()
    }

    pub fn bls_key(&self) -> Option<BlsKey> {
        self.bls_key.clone().flatten()
    }

    pub fn set_bls_key(&mut self, bls_key: Option<BlsKey>) {
        self.bls_key = Some(bls_key);
    }

    pub fn omit_bls_key(&mut self) {
        self.bls_key = None;
    }
```

```rust
// rust/src/serialization/certificates/pool_registration.rs
impl cbor_event::se::Serialize for PoolParams {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        let len = if self.bls_key.is_some() { 10 } else { 9 };
        serializer.write_array(cbor_event::Len::Len(len))?;
        self.serialize_as_embedded_group(serializer)
    }
}

impl SerializeEmbeddedGroup for PoolParams {
    fn serialize_as_embedded_group<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        self.operator.serialize(serializer)?;
        self.vrf_keyhash.serialize(serializer)?;
        match &self.bls_key {
            None => {}
            Some(None) => {
                serializer.write_special(CBORSpecial::Null)?;
            }
            Some(Some(key)) => {
                key.serialize(serializer)?;
            }
        }
        self.pledge.serialize(serializer)?;
        self.cost.serialize(serializer)?;
        self.margin.serialize(serializer)?;
        self.reward_account.serialize(serializer)?;
        self.pool_owners.serialize(serializer)?;
        self.relays.serialize(serializer)?;
        match &self.pool_metadata {
            Some(x) => x.serialize(serializer),
            None => serializer.write_special(CBORSpecial::Null),
        }?;
        Ok(serializer)
    }
}
```

```rust
// rust/src/serialization/certificates/pool_registration.rs
// in DeserializeEmbeddedGroup for PoolParams, after vrf_keyhash
        let bls_key = (|| -> Result<_, DeserializeError> {
            match raw.cbor_type()? {
                CBORType::Special => {
                    if raw.special()? != CBORSpecial::Null {
                        return Err(DeserializeFailure::ExpectedNull.into());
                    }
                    Ok(Some(None))
                }
                CBORType::Array => Ok(Some(Some(BlsKey::deserialize(raw)?))),
                _ => Ok(None),
            }
        })()
        .map_err(|e| e.annotate("bls_key"))?;
```

```rust
// rust/src/serialization/certificates/pool_registration.rs
// add bls_key to the Ok(PoolParams { ... }) constructor
```

```rust
// rust/src/serialization/certificates/pool_registration.rs
impl cbor_event::se::Serialize for PoolRegistration {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        let len = if self.pool_params.bls_key.is_some() { 11 } else { 10 };
        serializer.write_array(cbor_event::Len::Len(len))?;
        self.serialize_as_embedded_group(serializer)
    }
}
```

```rust
// rust/src/serialization/certificates/pool_registration.rs
// in DeserializeEmbeddedGroup for PoolRegistration, replace check_len(len, 10, ...)
        if let cbor_event::Len::Len(n) = len {
            if n != 10 && n != 11 {
                return Err(DeserializeFailure::CBOR(cbor_event::Error::WrongLen(
                    10,
                    len,
                    "(cert_index, pool_params (without array) )",
                ))
                .into());
            }
        }
```

`impl_deserialize_for_wrapped_tuple!(PoolParams)` stays. It reads the array header and then calls the embedded decoder, which peeks the optional field.

---

## [ ] 2.2.8.1 protocol_param_update

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update).

See previous decisions: [DIJK-0021](99_DECISIONS.md#dijk-0021).

CHANGES.md kind: **EXPANDING**. Keys 0–33 stay. Keys 34–56 are **ADDING**.

Conway CDDL: optional keys `0`–`11` and `16`–`33`. Highest Conway key is `? 33 : nonnegative_interval`.

Dijkstra CDDL keeps those keys and adds optional keys `34`–`56`, ending with `? 56 : coin`.

Keep this entry. The new keys are optional. A Conway map omits them, and the current decoder would reject them as unknown. After the decoder accepts keys 34–56, the Conway map still parses. A Dijkstra map that includes any of those keys also parses.

Folder: existing modules. Edit:

- `rust/src/protocol_types/protocol_param_update.rs`
- `rust/src/serialization/protocol_param_update.rs`

Add one `Option` field per new key. Key 53 is `nil / uint .size 4`, so omit, `nil`, and a number are distinct: store `Option<Option<u32>>`. Do not export that nested `Option` from WASM. Getter `has_peras_bootstrap_round` reports whether the key is present. Getter `peras_bootstrap_round` returns the number or `None` when the key is omitted or `nil`. Key 38 uses `Option<MaxPledgeLeverage>`, which already distinguishes omit from `nil`. `MaxPledgeLeverage` must derive `Hash` and `Ord` because `ProtocolParamUpdate` derives those traits.

Imports: none beyond `crate::*`. Relies on 01 type `MaxPledgeLeverage`, and on existing `Slot32`, `u32`, `u16`, `UnitInterval`, `ExUnits`, and `Coin`. Key 36 uses `u32` and rejects `0`, as in [00 2.2.8.1.2](00_NO_CHANGE.md#x-22812-positive_word32). Keys 37 and 50 use `UnitInterval` and reject a zero numerator or denominator, as in [00 2.2.8.1.4](00_NO_CHANGE.md#x-22814-positive_interval). Key 49 uses existing `Slot32`, as in [00 2.2.8.1.6](00_NO_CHANGE.md#x-22816-slot_interval). Later user: none in this file.

```rust
// rust/src/protocol_types/protocol_param_update.rs
// add after ref_script_coins_per_byte
    pub(crate) max_ref_script_size_per_block: Option<u32>,
    pub(crate) max_ref_script_size_per_tx: Option<u32>,
    #[serde(default, deserialize_with = "deserialize_positive_word32")]
    pub(crate) ref_script_cost_stride: Option<u32>,
    #[serde(default, deserialize_with = "deserialize_positive_interval")]
    pub(crate) ref_script_cost_multiplier: Option<UnitInterval>,
    pub(crate) max_pledge_leverage: Option<MaxPledgeLeverage>,
    pub(crate) min_pool_margin: Option<UnitInterval>,
    pub(crate) leios_announcement_period_ms: Option<u32>,
    pub(crate) leios_vote_period_ms: Option<u32>,
    pub(crate) leios_diffusion_period_ms: Option<u32>,
    pub(crate) leios_committee_size: Option<u16>,
    pub(crate) leios_quorum_stake_threshold: Option<UnitInterval>,
    pub(crate) max_endorser_block_references_size: Option<u32>,
    pub(crate) max_endorser_block_txs_size: Option<u32>,
    pub(crate) max_endorser_block_ex_units: Option<ExUnits>,
    pub(crate) max_ref_script_size_per_endorser_block: Option<u32>,
    pub(crate) peras_min_candidate_block_age: Option<Slot32>,
    #[serde(default, deserialize_with = "deserialize_positive_interval")]
    pub(crate) peras_healing_factor: Option<UnitInterval>,
    pub(crate) peras_certificate_boost: Option<u16>,
    pub(crate) peras_target_committee_size: Option<u16>,
    pub(crate) peras_bootstrap_round: Option<Option<u32>>,
    pub(crate) peras_quorum_threshold_safety_margin: Option<UnitInterval>,
    pub(crate) minfee_ref_inputs_multi_asset_byte_overhead: Option<Coin>,
    pub(crate) minfee_ref_inputs_datum_byte: Option<Coin>,
```

Open JSON decision: derived serde writes both `None` and `Some(None)` of `peras_bootstrap_round` as `null`, so JSON loses an explicit `nil`. Choose a wrapper like `MaxPledgeLeverage` or a custom serde form before release.

Keys 36, 37, and 50 share these checks across their setters, the CBOR decoder, and JSON decoding. `serde(default)` keeps an omitted JSON field loading as `None`.

```rust
// rust/src/protocol_types/protocol_param_update.rs
impl ProtocolParamUpdate {
    const MIN_POSITIVE: u32 = 1;

    pub(crate) fn check_positive_word32(value: u32) -> Result<(), DeserializeError> {
        if value < Self::MIN_POSITIVE {
            return Err(DeserializeFailure::OutOfRange {
                min: Self::MIN_POSITIVE as usize,
                max: u32::MAX as usize,
                found: value as usize,
            }
            .into());
        }
        Ok(())
    }

    pub(crate) fn check_positive_interval(value: &UnitInterval) -> Result<(), DeserializeError> {
        if value.numerator().is_zero() || value.denominator().is_zero() {
            return Err(DeserializeFailure::CustomError(String::from(
                "positive_interval needs a nonzero numerator and denominator",
            ))
            .into());
        }
        Ok(())
    }
}

fn deserialize_positive_word32<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<u32>, D::Error> {
    let value = <Option<u32> as serde::Deserialize>::deserialize(deserializer)?;
    if let Some(value) = value {
        ProtocolParamUpdate::check_positive_word32(value).map_err(serde::de::Error::custom)?;
    }
    Ok(value)
}

fn deserialize_positive_interval<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<UnitInterval>, D::Error> {
    let value = <Option<UnitInterval> as serde::Deserialize>::deserialize(deserializer)?;
    if let Some(value) = &value {
        ProtocolParamUpdate::check_positive_interval(value).map_err(serde::de::Error::custom)?;
    }
    Ok(value)
}
```

Add matching getters and setters on `impl ProtocolParamUpdate`, following `set_ref_script_coins_per_byte`. Existing setters take `&UnitInterval` or a scalar. The setters for keys 36, 37, and 50 return `Result<(), JsError>` and reject zero.

```rust
// rust/src/protocol_types/protocol_param_update.rs
    pub fn set_max_ref_script_size_per_block(&mut self, max_ref_script_size_per_block: u32) {
        self.max_ref_script_size_per_block = Some(max_ref_script_size_per_block);
    }
    pub fn max_ref_script_size_per_block(&self) -> Option<u32> {
        self.max_ref_script_size_per_block
    }

    pub fn set_max_ref_script_size_per_tx(&mut self, max_ref_script_size_per_tx: u32) {
        self.max_ref_script_size_per_tx = Some(max_ref_script_size_per_tx);
    }
    pub fn max_ref_script_size_per_tx(&self) -> Option<u32> {
        self.max_ref_script_size_per_tx
    }

    pub fn set_ref_script_cost_stride(&mut self, ref_script_cost_stride: u32) -> Result<(), JsError> {
        Self::check_positive_word32(ref_script_cost_stride)
            .map_err(|e| e.annotate("ProtocolParamUpdate.ref_script_cost_stride"))?;
        self.ref_script_cost_stride = Some(ref_script_cost_stride);
        Ok(())
    }
    pub fn ref_script_cost_stride(&self) -> Option<u32> {
        self.ref_script_cost_stride
    }

    pub fn set_ref_script_cost_multiplier(&mut self, ref_script_cost_multiplier: &UnitInterval) -> Result<(), JsError> {
        Self::check_positive_interval(ref_script_cost_multiplier)
            .map_err(|e| e.annotate("ProtocolParamUpdate.ref_script_cost_multiplier"))?;
        self.ref_script_cost_multiplier = Some(ref_script_cost_multiplier.clone());
        Ok(())
    }
    pub fn ref_script_cost_multiplier(&self) -> Option<UnitInterval> {
        self.ref_script_cost_multiplier.clone()
    }

    pub fn set_max_pledge_leverage(&mut self, max_pledge_leverage: &MaxPledgeLeverage) {
        self.max_pledge_leverage = Some(max_pledge_leverage.clone());
    }
    pub fn max_pledge_leverage(&self) -> Option<MaxPledgeLeverage> {
        self.max_pledge_leverage.clone()
    }

    pub fn set_min_pool_margin(&mut self, min_pool_margin: &UnitInterval) {
        self.min_pool_margin = Some(min_pool_margin.clone());
    }
    pub fn min_pool_margin(&self) -> Option<UnitInterval> {
        self.min_pool_margin.clone()
    }

    pub fn set_leios_announcement_period_ms(&mut self, leios_announcement_period_ms: u32) {
        self.leios_announcement_period_ms = Some(leios_announcement_period_ms);
    }
    pub fn leios_announcement_period_ms(&self) -> Option<u32> {
        self.leios_announcement_period_ms
    }

    pub fn set_leios_vote_period_ms(&mut self, leios_vote_period_ms: u32) {
        self.leios_vote_period_ms = Some(leios_vote_period_ms);
    }
    pub fn leios_vote_period_ms(&self) -> Option<u32> {
        self.leios_vote_period_ms
    }

    pub fn set_leios_diffusion_period_ms(&mut self, leios_diffusion_period_ms: u32) {
        self.leios_diffusion_period_ms = Some(leios_diffusion_period_ms);
    }
    pub fn leios_diffusion_period_ms(&self) -> Option<u32> {
        self.leios_diffusion_period_ms
    }

    pub fn set_leios_committee_size(&mut self, leios_committee_size: u16) {
        self.leios_committee_size = Some(leios_committee_size);
    }
    pub fn leios_committee_size(&self) -> Option<u16> {
        self.leios_committee_size
    }

    pub fn set_leios_quorum_stake_threshold(&mut self, leios_quorum_stake_threshold: &UnitInterval) {
        self.leios_quorum_stake_threshold = Some(leios_quorum_stake_threshold.clone());
    }
    pub fn leios_quorum_stake_threshold(&self) -> Option<UnitInterval> {
        self.leios_quorum_stake_threshold.clone()
    }

    pub fn set_max_endorser_block_references_size(&mut self, max_endorser_block_references_size: u32) {
        self.max_endorser_block_references_size = Some(max_endorser_block_references_size);
    }
    pub fn max_endorser_block_references_size(&self) -> Option<u32> {
        self.max_endorser_block_references_size
    }

    pub fn set_max_endorser_block_txs_size(&mut self, max_endorser_block_txs_size: u32) {
        self.max_endorser_block_txs_size = Some(max_endorser_block_txs_size);
    }
    pub fn max_endorser_block_txs_size(&self) -> Option<u32> {
        self.max_endorser_block_txs_size
    }

    pub fn set_max_endorser_block_ex_units(&mut self, max_endorser_block_ex_units: &ExUnits) {
        self.max_endorser_block_ex_units = Some(max_endorser_block_ex_units.clone());
    }
    pub fn max_endorser_block_ex_units(&self) -> Option<ExUnits> {
        self.max_endorser_block_ex_units.clone()
    }

    pub fn set_max_ref_script_size_per_endorser_block(&mut self, max_ref_script_size_per_endorser_block: u32) {
        self.max_ref_script_size_per_endorser_block = Some(max_ref_script_size_per_endorser_block);
    }
    pub fn max_ref_script_size_per_endorser_block(&self) -> Option<u32> {
        self.max_ref_script_size_per_endorser_block
    }

    pub fn set_peras_min_candidate_block_age(&mut self, peras_min_candidate_block_age: Slot32) {
        self.peras_min_candidate_block_age = Some(peras_min_candidate_block_age);
    }
    pub fn peras_min_candidate_block_age(&self) -> Option<Slot32> {
        self.peras_min_candidate_block_age
    }

    pub fn set_peras_healing_factor(&mut self, peras_healing_factor: &UnitInterval) -> Result<(), JsError> {
        Self::check_positive_interval(peras_healing_factor)
            .map_err(|e| e.annotate("ProtocolParamUpdate.peras_healing_factor"))?;
        self.peras_healing_factor = Some(peras_healing_factor.clone());
        Ok(())
    }
    pub fn peras_healing_factor(&self) -> Option<UnitInterval> {
        self.peras_healing_factor.clone()
    }

    pub fn set_peras_certificate_boost(&mut self, peras_certificate_boost: u16) {
        self.peras_certificate_boost = Some(peras_certificate_boost);
    }
    pub fn peras_certificate_boost(&self) -> Option<u16> {
        self.peras_certificate_boost
    }

    pub fn set_peras_target_committee_size(&mut self, peras_target_committee_size: u16) {
        self.peras_target_committee_size = Some(peras_target_committee_size);
    }
    pub fn peras_target_committee_size(&self) -> Option<u16> {
        self.peras_target_committee_size
    }

    pub fn set_peras_bootstrap_round(&mut self, peras_bootstrap_round: Option<u32>) {
        self.peras_bootstrap_round = Some(peras_bootstrap_round);
    }
    pub fn omit_peras_bootstrap_round(&mut self) {
        self.peras_bootstrap_round = None;
    }
    pub fn has_peras_bootstrap_round(&self) -> bool {
        self.peras_bootstrap_round.is_some()
    }
    pub fn peras_bootstrap_round(&self) -> Option<u32> {
        self.peras_bootstrap_round.clone().flatten()
    }

    pub fn set_peras_quorum_threshold_safety_margin(
        &mut self,
        peras_quorum_threshold_safety_margin: &UnitInterval,
    ) {
        self.peras_quorum_threshold_safety_margin = Some(peras_quorum_threshold_safety_margin.clone());
    }
    pub fn peras_quorum_threshold_safety_margin(&self) -> Option<UnitInterval> {
        self.peras_quorum_threshold_safety_margin.clone()
    }

    pub fn set_minfee_ref_inputs_multi_asset_byte_overhead(
        &mut self,
        minfee_ref_inputs_multi_asset_byte_overhead: &Coin,
    ) {
        self.minfee_ref_inputs_multi_asset_byte_overhead =
            Some(minfee_ref_inputs_multi_asset_byte_overhead.clone());
    }
    pub fn minfee_ref_inputs_multi_asset_byte_overhead(&self) -> Option<Coin> {
        self.minfee_ref_inputs_multi_asset_byte_overhead.clone()
    }

    pub fn set_minfee_ref_inputs_datum_byte(&mut self, minfee_ref_inputs_datum_byte: &Coin) {
        self.minfee_ref_inputs_datum_byte = Some(minfee_ref_inputs_datum_byte.clone());
    }
    pub fn minfee_ref_inputs_datum_byte(&self) -> Option<Coin> {
        self.minfee_ref_inputs_datum_byte.clone()
    }
```

Initialize every new field to `None` in `ProtocolParamUpdate::new`.

```rust
// rust/src/serialization/protocol_param_update.rs
// add each new Option to the serialize map-length sum with the same Some/None count already used
```

```rust
// rust/src/serialization/protocol_param_update.rs
// after key 33 serialize arm
        if let Some(field) = &self.max_ref_script_size_per_block {
            serializer.write_unsigned_integer(34)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.max_ref_script_size_per_tx {
            serializer.write_unsigned_integer(35)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.ref_script_cost_stride {
            serializer.write_unsigned_integer(36)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.ref_script_cost_multiplier {
            serializer.write_unsigned_integer(37)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.max_pledge_leverage {
            serializer.write_unsigned_integer(38)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.min_pool_margin {
            serializer.write_unsigned_integer(39)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.leios_announcement_period_ms {
            serializer.write_unsigned_integer(40)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.leios_vote_period_ms {
            serializer.write_unsigned_integer(41)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.leios_diffusion_period_ms {
            serializer.write_unsigned_integer(42)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.leios_committee_size {
            serializer.write_unsigned_integer(43)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.leios_quorum_stake_threshold {
            serializer.write_unsigned_integer(44)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.max_endorser_block_references_size {
            serializer.write_unsigned_integer(45)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.max_endorser_block_txs_size {
            serializer.write_unsigned_integer(46)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.max_endorser_block_ex_units {
            serializer.write_unsigned_integer(47)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.max_ref_script_size_per_endorser_block {
            serializer.write_unsigned_integer(48)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.peras_min_candidate_block_age {
            serializer.write_unsigned_integer(49)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.peras_healing_factor {
            serializer.write_unsigned_integer(50)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.peras_certificate_boost {
            serializer.write_unsigned_integer(51)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.peras_target_committee_size {
            serializer.write_unsigned_integer(52)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.peras_bootstrap_round {
            serializer.write_unsigned_integer(53)?;
            match field {
                Some(round) => round.serialize(serializer)?,
                None => serializer.write_special(CBORSpecial::Null)?,
            };
        }
        if let Some(field) = &self.peras_quorum_threshold_safety_margin {
            serializer.write_unsigned_integer(54)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.minfee_ref_inputs_multi_asset_byte_overhead {
            serializer.write_unsigned_integer(55)?;
            field.serialize(serializer)?;
        }
        if let Some(field) = &self.minfee_ref_inputs_datum_byte {
            serializer.write_unsigned_integer(56)?;
            field.serialize(serializer)?;
        }
```

Add deserialize locals and arms 34–56 in the same duplicate-key pattern as keys 0–33. Decode:

| Key | Decoder |
|---|---|
| 34, 35, 40–42, 45, 46, 48 | `u32` |
| 36 | `u32`, then `ProtocolParamUpdate::check_positive_word32` |
| 37, 50 | `UnitInterval`, then `ProtocolParamUpdate::check_positive_interval`. Current `UnitInterval` decode does not check that. |
| 38 | `MaxPledgeLeverage` |
| 39, 44, 54 | `UnitInterval` |
| 43, 51, 52 | `u16` via `unsigned_integer` then cast, or existing `u16` helpers if present |
| 47 | `ExUnits` |
| 49 | `Slot32` (`u32`) |
| 53 | `nil` → store `Some(None)`, else store `Some(Some(u32))`. WASM getters stay `has_peras_bootstrap_round` and `peras_bootstrap_round() -> Option<u32>`. |
| 55, 56 | `Coin` |

Copy the new fields into the `Ok(Self { ... })` constructor.

The current `u16` CDDL fields on this map, such as `n_opt`, are stored as `u32`. Keys 43, 51, and 52 may use `u32` the same way. Either storage is fine if the codec writes an unsigned integer.

---

## [ ] 2.6 language

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.6 language](../CHANGES.md#26-language).

CHANGES.md kind: **EXPANDING**. `0 .. 3` (Conway: `0 .. 2`).

Conway CDDL:

```
language = 0 .. 2
```

Dijkstra CDDL:

```
language = 0 .. 3
```

Keep this entry. Ids 0–2 stay valid. Id 3 is new. After `LanguageKind::from_u64` accepts 3, Conway language ids still parse and Dijkstra id 3 also parses. `Costmdls` keys by `Language`, so this expand also lets a cost model at key 3 parse. Conway cost-model encodings that use only keys 0–2 still parse.

This expand also lets `Costmdls` store and decode a cost model at key 3. CHANGES.md [2.2.8.1.1 cost_models](../CHANGES.md#22811-cost_models) names that key. `Costmdls` already uses `Language` as the map key, so it needs no struct change after this entry. `language_views_encoding` already treats every non-v1 language like v2 and v3.

Folder: existing modules. Edit `rust/src/protocol_types/plutus/language.rs`. In the same change, edit `rust/src/lib.rs` and `rust/src/protocol_types/plutus/plutus_script.rs` for the hash namespace. The codec in `rust/src/serialization/plutus/language.rs` already calls `LanguageKind::from_u64` and `kind() as u64`.

Imports: none. Relies on no new type. Later users: [2.3](#--23-transaction_witness_set), [2.4.1](#--241-auxiliary_data_map), [2.5](#--25-script), and `Costmdls`.

```rust
// rust/src/protocol_types/plutus/language.rs
pub enum LanguageKind {
    PlutusV1 = 0,
    PlutusV2 = 1,
    PlutusV3 = 2,
    PlutusV4 = 3,
}

impl LanguageKind {
    pub(crate) fn from_u64(x: u64) -> Option<LanguageKind> {
        match x {
            0 => Some(LanguageKind::PlutusV1),
            1 => Some(LanguageKind::PlutusV2),
            2 => Some(LanguageKind::PlutusV3),
            3 => Some(LanguageKind::PlutusV4),
            _ => None,
        }
    }
}
```

```rust
// rust/src/protocol_types/plutus/language.rs
    pub fn new_plutus_v4() -> Self {
        Self(LanguageKind::PlutusV4)
    }
```

Land `ScriptHashNamespace::PlutusScriptV4` and the `LanguageKind::PlutusV4` arm of `PlutusScript::script_namespace` together with this entry. Both are proposed in [2.5 script](#--25-script). `script_namespace` matches every `LanguageKind` variant, so `PlutusV4` alone does not compile.

`PlutusScript::hash` prefixes the script bytes with that namespace value. The v4 namespace is `4`, so a v4 script hashes with the `"\x04"` tag, and `ScriptRef` writes tag 4 for it. `ScriptHashNamespace` has no exhaustive match, so the new variant needs no other arm.

`Languages::list` currently returns v1 and v2 only. Leave that helper unchanged. Cost-model encode and decode follow `Language`.

---

## [ ] 2.3 transaction_witness_set

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.3 transaction_witness_set](../CHANGES.md#23-transaction_witness_set).

See previous decisions: [DIJK-0012](99_DECISIONS.md#dijk-0012).

CHANGES.md kind: **CHANGING** and **EXPANDING**. This entry keeps only key 8.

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
```

Keep the key-8 expansion. A Conway witness set omits key 8. After the decoder accepts key 8, that Conway map still parses. A Dijkstra witness set that adds key 8 also parses.

Leave the `nonempty_list` to `nonempty_set` rename out. Conway `nonempty_list` and Dijkstra `nonempty_set` share the wire shape `#6.258([+ a0])/ [+ a0]`, and CHANGES.md says old Conway bytes for keys 0, 1, and 4 still decode. Conway `nonempty_list` still allows duplicate entries. Dijkstra set decoding rejects duplicates. A Conway encoding that repeats a witness would fail a duplicate-rejecting decoder, so that rename is not a compatible expansion of the current decoder. Leave the redeemers array drop and the bootstrap chain-code tighten out as well.

Folder: existing modules. Edit:

- `rust/src/protocol_types/witnesses/transaction_witnesses_set.rs`
- `rust/src/serialization/witnesses/transaction_witnesses_set.rs`

`TransactionWitnessSet` already stores every Plutus version in one `PlutusScripts` list. No new public field is required. Add raw-bytes slot `plutus_scripts_v4` on `TransactionWitnessSetRaw`. Decode key 8 with `Language::new_plutus_v4()`. Merge it like v3. Serialize key 8 when any script has that language.

Also add `Language::new_plutus_v4()` to `PlutusScripts::from_vec` in `rust/src/protocol_types/plutus/plutus_scripts.rs`, beside the v3 insert. Current `from_vec` inserts set-type keys only for v1, v2, and v3. After the v4 insert, v4 set-type tracking matches v3.

```rust
// rust/src/protocol_types/plutus/plutus_scripts.rs
// in PlutusScripts::from_vec, after the v3 insert
                m.insert(Language::new_plutus_v4(), t.clone());
```

Also check the v4 set type in `has_transaction_witnesses_set_tag` in `rust/src/utils.rs`, beside the v3 check. Without this check, a v4 set with a different tag state than the other sets goes unreported.

```rust
// rust/src/utils.rs
// in has_transaction_witnesses_set_tag, after the v3 check
        match plutus_scripts.get_set_type(&Language::new_plutus_v4()) {
            Some(CborSetType::Tagged) => has_tag = true,
            Some(CborSetType::Untagged) => has_no_tag = true,
            None => has_tag = true,
        }
```

Imports: none beyond `crate::*`. Relies on [2.6 language](#--26-language) and on existing `PlutusScripts`. This library stores v4 scripts as `PlutusScript` with language v4, matching v1–v3, as in [00 2.5.2](00_NO_CHANGE.md#x-252-plutus_v4_script). Later user: none in this file.

```rust
// rust/src/protocol_types/witnesses/transaction_witnesses_set.rs
    pub(crate) plutus_scripts_v4: Option<Vec<u8>>,
```

```rust
// rust/src/protocol_types/witnesses/transaction_witnesses_set.rs
// in TransactionWitnessSetRaw::new
            plutus_scripts_v4: None,
```

```rust
// rust/src/serialization/witnesses/transaction_witnesses_set.rs
        let mut plutus_scripts_v4 = None;
```

```rust
// rust/src/serialization/witnesses/transaction_witnesses_set.rs
// add deserialize arm 8 after arm 7
                    8 => {
                        if plutus_scripts_v4.is_some() {
                            return Err(DeserializeFailure::DuplicateKey(Key::Uint(8)).into());
                        }
                        read_len.read_elems(1)?;
                        let (plutus_scripts_v4_deser, raw) = deserilized_with_orig_bytes(raw, |raw|
                            PlutusScripts::deserialize_with_version(raw, &Language::new_plutus_v4())
                        ).map_err(|e| e.annotate("plutus_scripts_v4"))?;
                        plutus_scripts_v4 = Some(plutus_scripts_v4_deser);
                        if with_raw_parts {
                            raw_part.plutus_scripts_v4 = Some(raw);
                        }
                    }
```

```rust
// rust/src/serialization/witnesses/transaction_witnesses_set.rs
        plutus_scripts = merge_option_plutus_list(plutus_scripts, plutus_scripts_v4, &Language::new_plutus_v4());
```

```rust
// rust/src/serialization/witnesses/transaction_witnesses_set.rs
    let mut has_plutus_v4 = false;
    // inside the plutus_scripts length match, after v3:
            has_plutus_v4 = scripts.has_version(&Language::new_plutus_v4());
            (has_plutus_v1 as u64) + (has_plutus_v2 as u64) + (has_plutus_v3 as u64) + (has_plutus_v4 as u64)
```

```rust
// rust/src/serialization/witnesses/transaction_witnesses_set.rs
        if has_plutus_v4 {
            if let Some(raw) = raw_parts.as_ref().map(|x| x.plutus_scripts_v4.as_ref()).flatten() {
                serializer.write_unsigned_integer(8)?;
                serializer.write_raw_bytes(raw)?;
            } else {
                serializer.write_unsigned_integer(8)?;
                plutus_scripts.serialize_as_set_by_version(false, &Language::new_plutus_v4(), serializer)?;
            }
        }
```

Land [2.6 language](#--26-language) first.

---

## [ ] 2.3.2.2 redeemer_tag

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.3.2.2 redeemer_tag](../CHANGES.md#2322-redeemer_tag).

CHANGES.md kind: **EXPANDING**. Adds `6 ; guarding`.

Conway CDDL:

```
redeemer_tag = 0 .. 5
```

Dijkstra CDDL:

```
redeemer_tag =
  0 ; spend
  / 1 ; mint
  / 2 ; cert
  / 3 ; reward
  / 4 ; voting
  / 5 ; proposing
  / 6 ; guarding
```

Keep this entry. Tags 0–5 stay valid. Tag 6 is new. Both parse after `RedeemerTagKind` accepts 6.

Folder: existing modules. Edit:

- `rust/src/protocol_types/plutus/redeemer_tag.rs`
- `rust/src/serialization/plutus/redeemer_tag.rs`

Imports: none beyond `crate::*`. Relies on no new type. Later users: redeemers on transactions that run Plutus guards.

```rust
// rust/src/protocol_types/plutus/redeemer_tag.rs
pub enum RedeemerTagKind {
    Spend,
    Mint,
    Cert,
    Reward,
    Vote,
    VotingProposal,
    Guarding,
}
```

```rust
// rust/src/protocol_types/plutus/redeemer_tag.rs
    pub fn new_guarding() -> Self {
        Self(RedeemerTagKind::Guarding)
    }
```

```rust
// rust/src/serialization/plutus/redeemer_tag.rs
            RedeemerTagKind::Guarding => serializer.write_unsigned_integer(6u64),
```

```rust
// rust/src/serialization/plutus/redeemer_tag.rs
                Ok(6) => Ok(RedeemerTagKind::Guarding),
```

Leave the redeemers map and array codecs unchanged. Array-form redeemers stay a later, incompatible change.

---

## [ ] 2.4.1 auxiliary_data_map

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.4.1 auxiliary_data_map](../CHANGES.md#241-auxiliary_data_map).

CHANGES.md kind: **EXPANDING**. Adds `? 5 : [* plutus_v4_script]`.

Conway CDDL:

```
auxiliary_data_map =
  #6.259(
    { ? 0 : metadata
    , ? 1 : [* native_script]
    , ? 2 : [* plutus_v1_script]
    , ? 3 : [* plutus_v2_script]
    , ? 4 : [* plutus_v3_script]
    }
  )
```

Dijkstra CDDL:

```
auxiliary_data_map =
  #6.259(
    { ? 0 : metadata
    , ? 1 : [* native_script]
    , ? 2 : [* plutus_v1_script]
    , ? 3 : [* plutus_v2_script]
    , ? 4 : [* plutus_v3_script]
    , ? 5 : [* plutus_v4_script]
    }
  )
```

Keep this entry. The three outer `auxiliary_data` formats stay. A Conway map omits key 5 and still parses after the decoder accepts key 5. A Dijkstra map that adds key 5 also parses.

Folder: existing modules. Edit `rust/src/serialization/metadata.rs`. `AuxiliaryData` already holds one `PlutusScripts` list.

Imports: none beyond `crate::*`. Relies on [2.6 language](#--26-language). Later user: none in this file.

```rust
// rust/src/serialization/metadata.rs
            let mut has_plutus_v2 = false;
            let mut has_plutus_v3 = false;
            let mut has_plutus_v4 = false;
            let plutus_added_length = match &self.plutus_scripts {
                Some(scripts) => {
                    has_plutus_v2 = scripts.has_version(&Language::new_plutus_v2());
                    has_plutus_v3 = scripts.has_version(&Language::new_plutus_v3());
                    has_plutus_v4 = scripts.has_version(&Language::new_plutus_v4());
                    1 + (has_plutus_v2 as u64) + (has_plutus_v3 as u64) + (has_plutus_v4 as u64)
                },
                _ => 0,
            };
```

The current count starts at 1 because key 2 is always written when `plutus_scripts` is `Some`. Keep that rule. Write key 5 only when a v4 script is present.

```rust
// rust/src/serialization/metadata.rs
                if has_plutus_v4 {
                    serializer.write_unsigned_integer(5)?;
                    plutus_scripts.serialize_by_version(&Language::new_plutus_v4(), serializer)?;
                }
```

```rust
// rust/src/serialization/metadata.rs
                    let mut plutus_scripts_v4 = None;
```

```rust
// rust/src/serialization/metadata.rs
                                5 => {
                                    if plutus_scripts_v4.is_some() {
                                        return Err(
                                            DeserializeFailure::DuplicateKey(Key::Uint(5)).into()
                                        );
                                    }
                                    plutus_scripts_v4 = Some(
                                        (|| -> Result<_, DeserializeError> {
                                            read_len.read_elems(1)?;
                                            Ok(PlutusScripts::deserialize_with_version(raw, &Language::new_plutus_v4())?)
                                        })()
                                            .map_err(|e| e.annotate("plutus_scripts_v4"))?,
                                    );
                                }
```

```rust
// rust/src/serialization/metadata.rs
                    plutus_scripts = merge_option_plutus_list(plutus_scripts, plutus_scripts_v4, &Language::new_plutus_v4());
```

Also fix the existing key-4 duplicate check, which currently reports `Key::Uint(3)`. That is a local bug, not part of the expansion. Leave it unless the same edit is already open.

Land [2.6 language](#--26-language) first.

---

## [ ] 2.5 script

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.5 script](../CHANGES.md#25-script).

See previous decisions: [DIJK-0012](99_DECISIONS.md#dijk-0012).

CHANGES.md kind: **EXPANDING**. Adds `(4, plutus_v4_script)`.

Conway CDDL:

```
script =
  [  0, native_script
  // 1, plutus_v1_script
  // 2, plutus_v2_script
  // 3, plutus_v3_script
  ]
```

Dijkstra CDDL:

```
script =
  [  0, native_script
  // 1, plutus_v1_script
  // 2, plutus_v2_script
  // 3, plutus_v3_script
  // 4, plutus_v4_script
  ]
```

Keep this entry. Arms 0–3 stay. Arm 4 is new. This library stores CDDL `script` in `ScriptRef`. After `ScriptRef` accepts tag 4, Conway refs still parse and Dijkstra v4 refs also parse. Native-script expansion is [2.5.1](#--251-native_script-and-2511-script_require_guard).

Folder: existing modules. Edit:

- `rust/src/lib.rs` (`ScriptHashNamespace`)
- `rust/src/protocol_types/plutus/plutus_script.rs`
- `rust/src/serialization/script_ref.rs`

Imports: none beyond `crate::*`. Relies on [2.6 language](#--26-language). `plutus_v4_script` is a `PlutusScript` with language v4, as in [00 2.5.2](00_NO_CHANGE.md#x-252-plutus_v4_script). `ScriptRef` keeps wrapping `PlutusScript`. Later users: reference scripts on outputs.

```rust
// rust/src/lib.rs
pub enum ScriptHashNamespace {
    NativeScript = 0,
    PlutusScript = 1,
    PlutusScriptV2 = 2,
    PlutusScriptV3 = 3,
    PlutusScriptV4 = 4,
}
```

```rust
// rust/src/protocol_types/plutus/plutus_script.rs
    pub fn new_v4(bytes: Vec<u8>) -> PlutusScript {
        Self::new_with_version(bytes, &Language::new_plutus_v4())
    }

    pub fn from_bytes_v4(bytes: Vec<u8>) -> Result<PlutusScript, JsError> {
        Self::from_bytes_with_version(bytes, &Language::new_plutus_v4())
    }
```

```rust
// rust/src/protocol_types/plutus/plutus_script.rs
            LanguageKind::PlutusV4 => ScriptHashNamespace::PlutusScriptV4,
```

```rust
// rust/src/serialization/script_ref.rs
                4 => ScriptRefEnum::PlutusScript(
                    PlutusScript::deserialize(raw)?.clone_as_version(&Language::new_plutus_v4()),
                ),
```

Serialize already writes `plutus_script.script_namespace()`. After the hash-namespace arm exists, v4 refs encode as tag 4, and `PlutusScript::hash` uses the `"\x04"` tag for v4 scripts. The `PlutusScript` CBOR codec and JSON form need no change.

Land `ScriptHashNamespace::PlutusScriptV4` and the `script_namespace` arm together with [2.6 language](#--26-language), because that match must stay exhaustive. The constructors and the `ScriptRef` arm can follow once [2.6 language](#--26-language) has landed.

---

## [ ] 2.5.1 native_script and 2.5.1.1 script_require_guard

Status: UNVERIFIED PROPOSAL

CHANGES.md: [2.5.1 native_script](../CHANGES.md#251-native_script), [2.5.1.1 script_require_guard](../CHANGES.md#2511-script_require_guard).

See previous decisions: [DIJK-0011](99_DECISIONS.md#dijk-0011).

CHANGES.md kind: **EXPANDING** for `native_script`, **ADDING** for `script_require_guard`. Adds `script_require_guard`. Variants 0–5 stay.

Conway CDDL:

```
native_script =
  [  script_pubkey
  // script_all
  // script_any
  // script_n_of_k
  // script_invalid_before
  // script_invalid_hereafter
  ]
```

Dijkstra CDDL:

```
native_script =
  [  script_pubkey
  // script_all
  // script_any
  // script_n_of_k
  // script_invalid_before
  // script_invalid_hereafter
  // script_require_guard
  ]

script_require_guard = (6, credential)
```

Keep this entry. Constructors 0–5 stay. Constructor 6 is new. After `NativeScriptEnum` accepts constructor 6, Conway native scripts still parse and Dijkstra guard scripts also parse.

Folder: existing modules. Edit:

- `rust/src/protocol_types/native_script.rs`
- `rust/src/serialization/native_script.rs`

Append `ScriptRequireGuard` and its codec to these modules, along with the other native script types. Follow `ScriptPubkey`.

Add the variant to `NativeScriptKind` and `NativeScriptEnum`. Add `new_script_require_guard`, `kind`, and `as_script_require_guard`. Add serialize and deserialize arms that call the `ScriptRequireGuard` codec.

`From<&NativeScript> for Ed25519KeyHashes` in `rust/src/lib.rs` already ends with `_ => Ed25519KeyHashes::new()`, so a guard script adds no key hash. That matches a script credential. A key-hash guard credential is not collected today by that helper; leave that helper unchanged in this entry.

Imports: none beyond `crate::*`. Relies on existing `Credential`. Later users: witness-set native scripts, auxiliary native scripts, and `ScriptRef` arm 0.

```rust
// rust/src/protocol_types/native_script.rs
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
// rust/src/serialization/native_script.rs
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
            let mut read_len = CBORReadLen::new(len);
            read_len.read_elems(2)?;
            let ret = Self::deserialize_as_embedded_group(raw, len);
            match len {
                cbor_event::Len::Len(_) => read_len.finish()?,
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

```rust
// rust/src/protocol_types/native_script.rs
pub enum NativeScriptKind {
    ScriptPubkey,
    ScriptAll,
    ScriptAny,
    ScriptNOfK,
    TimelockStart,
    TimelockExpiry,
    ScriptRequireGuard,
}

pub enum NativeScriptEnum {
    ScriptPubkey(ScriptPubkey),
    ScriptAll(ScriptAll),
    ScriptAny(ScriptAny),
    ScriptNOfK(ScriptNOfK),
    TimelockStart(TimelockStart),
    TimelockExpiry(TimelockExpiry),
    ScriptRequireGuard(ScriptRequireGuard),
}
```

```rust
// rust/src/protocol_types/native_script.rs
    pub fn new_script_require_guard(script_require_guard: &ScriptRequireGuard) -> Self {
        Self(NativeScriptEnum::ScriptRequireGuard(script_require_guard.clone()))
    }
```

```rust
// rust/src/protocol_types/native_script.rs
            NativeScriptEnum::ScriptRequireGuard(_) => NativeScriptKind::ScriptRequireGuard,
```

```rust
// rust/src/protocol_types/native_script.rs
    pub fn as_script_require_guard(&self) -> Option<ScriptRequireGuard> {
        match &self.0 {
            NativeScriptEnum::ScriptRequireGuard(x) => Some(x.clone()),
            _ => None,
        }
    }
```

```rust
// rust/src/serialization/native_script.rs
            NativeScriptEnum::ScriptRequireGuard(x) => x.serialize(serializer),
```

```rust
// rust/src/serialization/native_script.rs
// in NativeScriptEnum::deserialize, after the TimelockExpiry attempt and before the break handling
            match (|raw: &mut Deserializer<_>| -> Result<_, DeserializeError> {
                Ok(ScriptRequireGuard::deserialize_as_embedded_group(
                    raw, len,
                )?)
            })(raw)
            {
                Ok(variant) => return Ok(NativeScriptEnum::ScriptRequireGuard(variant)),
                Err(_) => raw
                    .as_mut_ref()
                    .seek(SeekFrom::Start(initial_position))
                    .unwrap(),
            };
```

Auxiliary-data array format and witness-set native scripts pick up constructor 6 through this `NativeScript` decoder. No separate array-shape change.
