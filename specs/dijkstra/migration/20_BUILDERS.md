# Builder changes

This spec lists the builders in `rust/src/builders/` that use or create entities changed by Dijkstra, and the new builders those changes need.

These entries are optional follow-up work. They are outside migration progress tracking, so they carry no status, no checkbox, and no count.

Each subsection below:

- names the Dijkstra changes that touch the builder
- names the entities the builder uses or creates
- names the folder, module, and file
- gives the proposed adaptation and the code to add or edit
- states imports and type dependencies in both directions

Land the protocol entries in [01](01_ZERO_CONFLICT.md), [02](02_COMPATIBLE_EXPAND.md), [03](03_SERIALIZATION_VARIANCE.md), and [04](04_INCOMPATIBLE_CHANGE.md) first. Land order inside this file follows dependencies: config and child builders first, then `TransactionBuilder`, then the builders that reuse it.

The 02 and 03 entries already make the minimal edits that keep `tx_builder.rs` compiling. This file builds on those edits and exposes the new features.

See previous decisions: [DIJK-0002](99_DECISIONS.md#dijk-0002), [DIJK-0003](99_DECISIONS.md#dijk-0003).

---

## TransactionBuilderConfigBuilder

Dijkstra changes:

- [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update), keys 35–37, in [02](02_COMPATIBLE_EXPAND.md#--2281-protocol_param_update)
- [2.1 mempool_transaction](../CHANGES.md#21-mempool_transaction) in [03](03_SERIALIZATION_VARIANCE.md#--121-block_transaction-and-21-mempool_transaction)

See previous decisions: [DIJK-0003](99_DECISIONS.md#dijk-0003), [DIJK-0008](99_DECISIONS.md#dijk-0008), [DIJK-0009](99_DECISIONS.md#dijk-0009), [DIJK-0021](99_DECISIONS.md#dijk-0021).

Entities: creates `TransactionBuilderConfig`. Uses `UnitInterval`, `Coin`, `ExUnitPrices`, and `LinearFee`. Gains `TransactionSerdeFormat`.

Folder: existing modules. Edit:

- `rust/src/builders/tx_builder.rs`
- `rust/src/fees.rs`

Current config holds `ref_script_coins_per_byte`. `min_ref_script_fee` in `rust/src/fees.rs` hardcodes the Conway stride of 25600 and the multiplier 1.2. No builder checks a per-transaction ref-script size limit. Dijkstra makes all three protocol parameters.

Add three optional fields to `TransactionBuilderConfig` and `TransactionBuilderConfigBuilder`, named after the 02 `ProtocolParamUpdate` fields. `None` keeps the current behavior: stride 25600, multiplier 1.2, and no size check.

Add `transaction_format` so `TransactionBuilder` and `TxBatchBuilder` emit and size the same encoding. Default it to `LegacyTx`, as 03 requires. When Dijkstra is on mainnet, change this default to `MempoolTx`.

```rust
// rust/src/builders/tx_builder.rs
// add to TransactionBuilderConfig; add the same fields, without pub(crate), to TransactionBuilderConfigBuilder
    pub(crate) max_ref_script_size_per_tx: Option<u32>,       // protocol parameter
    pub(crate) ref_script_cost_stride: Option<u32>,           // protocol parameter
    pub(crate) ref_script_cost_multiplier: Option<UnitInterval>, // protocol parameter
    pub(crate) transaction_format: TransactionSerdeFormat,
```

```rust
// rust/src/builders/tx_builder.rs
// add on impl TransactionBuilderConfigBuilder
    pub fn max_ref_script_size_per_tx(&self, max_ref_script_size_per_tx: u32) -> Self {
        let mut cfg = self.clone();
        cfg.max_ref_script_size_per_tx = Some(max_ref_script_size_per_tx);
        cfg
    }

    pub fn ref_script_cost_stride(&self, ref_script_cost_stride: u32) -> Self {
        let mut cfg = self.clone();
        cfg.ref_script_cost_stride = Some(ref_script_cost_stride);
        cfg
    }

    pub fn ref_script_cost_multiplier(&self, ref_script_cost_multiplier: &UnitInterval) -> Self {
        let mut cfg = self.clone();
        cfg.ref_script_cost_multiplier = Some(ref_script_cost_multiplier.clone());
        cfg
    }

    pub fn transaction_format(&self, transaction_format: TransactionSerdeFormat) -> Self {
        let mut cfg = self.clone();
        cfg.transaction_format = transaction_format;
        cfg
    }
```

`build` already returns `Result`, so check the new values there. Reuse `ProtocolParamUpdate::check_positive_word32` and `ProtocolParamUpdate::check_positive_interval` from 02. Reject `TransactionSerdeFormat::BlockTx`, because a builder produces a transaction for submission.

```rust
// rust/src/builders/tx_builder.rs
// in TransactionBuilderConfigBuilder::build, before Ok(TransactionBuilderConfig { ... })
        if let Some(stride) = cfg.ref_script_cost_stride {
            ProtocolParamUpdate::check_positive_word32(stride)?;
        }
        if let Some(multiplier) = &cfg.ref_script_cost_multiplier {
            ProtocolParamUpdate::check_positive_interval(multiplier)?;
        }
        if cfg.transaction_format == TransactionSerdeFormat::BlockTx {
            return Err(JsError::from_str("transaction_format must be LegacyTx or MempoolTx"));
        }
```

Add a fee function that takes the stride and the multiplier. Keep `min_ref_script_fee` as a wrapper with the Conway values.

```rust
// rust/src/fees.rs
#[wasm_bindgen]
pub fn min_ref_script_fee_with_params(
    total_ref_scripts_size: usize,
    ref_script_coins_per_byte: &UnitInterval,
    ref_script_cost_stride: u32,
    ref_script_cost_multiplier: &UnitInterval,
) -> Result<Coin, JsError> {
    tier_ref_script_fee(
        ref_script_cost_multiplier.into(),
        ref_script_cost_stride as usize,
        ref_script_coins_per_byte.into(),
        total_ref_scripts_size,
    )
}

#[wasm_bindgen]
pub fn min_ref_script_fee(
    total_ref_scripts_size: usize,
    ref_script_coins_per_byte: &UnitInterval,
) -> Result<Coin, JsError> {
    let multiplier = UnitInterval::new(&BigNum::from(12u32), &BigNum::from(10u32)); // 1.2
    min_ref_script_fee_with_params(total_ref_scripts_size, ref_script_coins_per_byte, 25_600, &multiplier)
}
```

`tier_ref_script_fee` divides by `1 - multiplier`. A multiplier of 1 breaks that division when the size covers a full tier. Handle a multiplier of 1 as a flat price before that division.

Leave keys 55 and 56 out. Dijkstra genesis sets both to 0, and the ledger has no pricing logic for them until a later intra-era hard fork. Leave key 39 out for the same reason: the `minPoolMargin` rule may stay off until a later hard fork. The other new keys tune blocks, Leios, Peras, or pledge leverage, and no builder uses them.

Imports: none beyond `crate::*`. Relies on 02 `protocol_param_update` checks and 03 `TransactionSerdeFormat`. Later users: [TransactionBuilder](#transactionbuilder), [SubTransactionBuilder](#subtransactionbuilder), and [TxBatchBuilder](#txbatchbuilder).

---

## CertificatesBuilder

Dijkstra changes:

- [2.2.2.1 account_registration_cert](../CHANGES.md#2221-account_registration_cert) in [04](04_INCOMPATIBLE_CHANGE.md#--2221-account_registration_cert)
- [2.2.2.2 account_unregistration_cert](../CHANGES.md#2222-account_unregistration_cert) in [04](04_INCOMPATIBLE_CHANGE.md#--2222-account_unregistration_cert)
- [2.2.2 certificates](../CHANGES.md#222-certificates) in [04](04_INCOMPATIBLE_CHANGE.md#--222-certificates)
- [2.2.2.3.1 pool_params](../CHANGES.md#22231-pool_params) in [02](02_COMPATIBLE_EXPAND.md#--22231-pool_params)

Entities: uses `Certificate`, `StakeRegistration`, `StakeDeregistration`, `PoolParams`, `NativeScript`, `PlutusScript`, `Language`, and `Redeemer`. Creates `Certificates`, `NativeScripts`, and `PlutusWitnesses`.

Folder: existing module. Edit `rust/src/builders/certificates_builder.rs`.

Current builder accepts a `StakeRegistration` or `StakeDeregistration` whose `coin` is `None`. `get_certificates_deposit` and `get_certificates_refund` then fall back to `key_deposit`. `witness_keys_for_cert` skips the key witness for a registration without `coin`.

04 drops tags 0 and 1 and serializes through `serialize_as_conway`. That function writes array length 3 and omits a missing `coin`, so a deposit-less certificate would produce invalid bytes.

Reject deposit-less certificates in `add`, `add_with_plutus_witness`, and `add_with_native_script`. `TransactionBuilder::set_certs` goes through `add`, so it gets the same check.

```rust
// rust/src/builders/certificates_builder.rs
fn check_explicit_coin(cert: &Certificate) -> Result<(), JsError> {
    match &cert.0 {
        CertificateEnum::StakeRegistration(c) if c.coin.is_none() => Err(JsError::from_str(
            "Stake registration needs an explicit deposit. Use StakeRegistration::new_with_explicit_deposit.",
        )),
        CertificateEnum::StakeDeregistration(c) if c.coin.is_none() => Err(JsError::from_str(
            "Stake deregistration needs an explicit refund. Use StakeDeregistration::new_with_explicit_refund.",
        )),
        _ => Ok(()),
    }
}
```

```rust
// rust/src/builders/certificates_builder.rs
// call first in add, add_with_plutus_witness, and add_with_native_script
        check_explicit_coin(cert)?;
```

In `get_certificates_deposit` and `get_certificates_refund`, return an error when `coin` is `None` instead of adding `key_deposit`. Keep the `key_deposit` parameter so existing callers still compile. In `witness_keys_for_cert`, collect the registration key without checking `coin`.

If 04 changes `coin` from `Option<Coin>` to `Coin`, drop the check and the fallbacks and read `cert.coin` directly.

`PoolParams` gains optional `bls_key`. The builder stores the whole `Certificate` and reads only `pool_owners` and `operator`. The BLS proof of possession sits inside `BlsKey`, so no extra witness is needed. `fake_full_tx` sizes the built body, so the fee already covers the larger certificate. No pool edit.

Imports: none beyond `crate::*`. Relies on 04 certificate removal. Later users: [TransactionBuilder](#transactionbuilder) and [SubTransactionBuilder](#subtransactionbuilder).

---

## MintBuilder

Dijkstra changes:

- [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update), keys 35–37, in [02](02_COMPATIBLE_EXPAND.md#--2281-protocol_param_update)
- [2.3.2.1 redeemer](../CHANGES.md#2321-redeemer) and [2.3.2 redeemers](../CHANGES.md#232-redeemers) in [04](04_INCOMPATIBLE_CHANGE.md#--232-redeemers)

Entities: uses `NativeScript`, `PlutusScript`, `Language`, and `Redeemer`. Creates `Mint`, `NativeScripts`, `Redeemers`, and `PlutusWitnesses`.

Folder: existing module. Edit `rust/src/builders/mint_builder.rs`.

`get_script_ref_inputs_with_size` returns only Plutus ref-input scripts. A native mint policy supplied through `NativeScriptSource::new_ref_input` is left out of the ref-script total. This gap predates Dijkstra. Once `TransactionBuilder` enforces `max_ref_script_size_per_tx`, that total must include native policies too.

```rust
// rust/src/builders/mint_builder.rs
    pub(crate) fn get_script_ref_inputs_with_size(
        &self,
    ) -> impl Iterator<Item = (&TransactionInput, usize)> {
        self.mints.values().filter_map(|script_mint| match script_mint {
            ScriptMint::Plutus(PlutusMints {
                script: PlutusScriptSourceEnum::RefInput(script_ref, _),
                ..
            }) => Some((&script_ref.input_ref, script_ref.script_size)),
            ScriptMint::Native(NativeMints {
                script: NativeScriptSourceEnum::RefInput(input, _, _, size),
                ..
            }) => Some((input, *size)),
            _ => None,
        })
    }
```

`get_redeemers` builds `Redeemers` through `From<Vec<Redeemer>>`, which already encodes as a map. `validate_mint_witness` uses `Redeemer::to_json`. 04 keeps the `Redeemer` struct, so no redeemer edit.

Imports: none beyond `crate::*`. Relies on no new type. Later user: [TransactionBuilder](#transactionbuilder).

---

## GuardsBuilder

Dijkstra changes:

- [2.2.1 guards](../CHANGES.md#221-guards) in [02](02_COMPATIBLE_EXPAND.md#x-221-guards)
- [2.3.2.2 redeemer_tag](../CHANGES.md#2322-redeemer_tag) in [02](02_COMPATIBLE_EXPAND.md#--2322-redeemer_tag)
- [2.2.4 required_top_level_guards](../CHANGES.md#224-required_top_level_guards) in [01](01_ZERO_CONFLICT.md#x-224-required_top_level_guards)

See previous decisions: [DIJK-0020](99_DECISIONS.md#dijk-0020).

Entities: uses `Credential`, `Ed25519KeyHash`, `NativeScript`, `PlutusScript`, `Language`, `Redeemer`, and `RedeemerTag::new_guarding`. Creates `Guards`, `Credentials`, `NativeScripts`, and `PlutusWitnesses`.

Folder: `rust/src/builders/`. New module `guards_builder`. New file `rust/src/builders/guards_builder.rs`.

Register in `rust/src/builders/mod.rs`:

```rust
mod guards_builder;
pub use guards_builder::*;
```

Follow `CertificatesBuilder`. Store guards in a `LinkedHashMap<Credential, Option<ScriptWitnessType>>`, so insertion order is the order of the credential ordered set. The guarding redeemer index is that position.

`add` takes a key hash. `add_with_plutus_witness` and `add_with_native_script` take a `PlutusWitness` or a `NativeScriptSource` and derive the script credential from the witness script hash. Reject a duplicate credential.

```rust
// rust/src/builders/guards_builder.rs
use hashlink::LinkedHashMap;
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct GuardsBuilder {
    guards: LinkedHashMap<Credential, Option<ScriptWitnessType>>,
}

#[wasm_bindgen]
impl GuardsBuilder {
    pub fn new() -> Self {
        Self { guards: LinkedHashMap::new() }
    }

    pub fn add(&mut self, key: &Ed25519KeyHash) -> Result<(), JsError> {
        self.insert(Credential::from_keyhash(key), None)
    }

    pub fn add_with_plutus_witness(&mut self, witness: &PlutusWitness) -> Result<(), JsError> {
        self.insert(
            Credential::from_scripthash(&witness.script.script_hash()),
            Some(ScriptWitnessType::PlutusScriptWitness(witness.clone())),
        )
    }

    pub fn add_with_native_script(&mut self, native_script_source: &NativeScriptSource) -> Result<(), JsError> {
        self.insert(
            Credential::from_scripthash(&native_script_source.script_hash()),
            Some(ScriptWitnessType::NativeScriptWitness(native_script_source.0.clone())),
        )
    }

    fn insert(&mut self, credential: Credential, witness: Option<ScriptWitnessType>) -> Result<(), JsError> {
        if self.guards.contains_key(&credential) {
            return Err(JsError::from_str("Guard already exists"));
        }
        self.guards.insert(credential, witness);
        Ok(())
    }

    pub fn contains(&self, credential: &Credential) -> bool {
        self.guards.contains_key(credential)
    }

    pub fn get_plutus_witnesses(&self) -> PlutusWitnesses {
        let tag = RedeemerTag::new_guarding();
        let mut scripts = PlutusWitnesses::new();
        for (i, (_, script_wit)) in self.guards.iter().enumerate() {
            if let Some(ScriptWitnessType::PlutusScriptWitness(s)) = script_wit {
                scripts.add(&s.clone_with_redeemer_index_and_tag(&BigNum::from(i), &tag));
            }
        }
        scripts
    }

    pub fn build(&self) -> Option<Guards> {
        if self.guards.is_empty() {
            return None;
        }
        if self.guards.values().all(|w| w.is_none()) {
            let mut hashes = Ed25519KeyHashes::new();
            for credential in self.guards.keys() {
                if let Some(key) = credential.to_keyhash() {
                    hashes.add_move(key);
                }
            }
            return Some(Guards::new_key_hashes(&hashes));
        }
        let mut credentials = Credentials::new();
        for credential in self.guards.keys() {
            credentials.add(credential);
        }
        Some(Guards::new_credentials(&credentials))
    }
}
```

A guard list with only keys keeps the Conway key-hash encoding. Any script guard switches the whole list to the credential form.

Copy `get_required_signers`, `get_ref_inputs`, `get_native_scripts`, `get_used_plutus_lang_versions`, `has_plutus_scripts`, and `get_script_ref_inputs_with_size` from `CertificatesBuilder`. `get_required_signers` collects each key credential and the signers of each script witness.

Imports: `use crate::*;` and `hashlink::LinkedHashMap`. Relies on 02 `Guards` and `RedeemerTag::new_guarding`. Later users: [TransactionBuilder](#transactionbuilder) and [SubTransactionBuilder](#subtransactionbuilder).

---

## TransactionBuilder

Dijkstra changes:

- [2.2 transaction_body](../CHANGES.md#22-transaction_body), keys 24–27, in [02](02_COMPATIBLE_EXPAND.md#x-22-transaction_body)
- [2.2.1 guards](../CHANGES.md#221-guards) in [02](02_COMPATIBLE_EXPAND.md#x-221-guards)
- [2.2.3 sub_transactions](../CHANGES.md#223-sub_transactions) in [04](04_INCOMPATIBLE_CHANGE.md#--223-sub_transactions)
- [2.2.4 required_top_level_guards](../CHANGES.md#224-required_top_level_guards), [2.2.5 direct_deposits](../CHANGES.md#225-direct_deposits), and [2.2.6 account_balance_intervals](../CHANGES.md#226-account_balance_intervals) in [01](01_ZERO_CONFLICT.md)
- [2.2.7 starting_account_balance_intervals](../CHANGES.md#227-starting_account_balance_intervals) in [00](00_NO_CHANGE.md#x-227-starting_account_balance_intervals)
- [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update) and [2.2.8.1.1 cost_models](../CHANGES.md#22811-cost_models) in [02](02_COMPATIBLE_EXPAND.md)
- [2.3 transaction_witness_set](../CHANGES.md#23-transaction_witness_set) in [02](02_COMPATIBLE_EXPAND.md#--23-transaction_witness_set) and [04](04_INCOMPATIBLE_CHANGE.md#--23-transaction_witness_set)
- [2.3.1 bootstrap_witness](../CHANGES.md#231-bootstrap_witness) in [04](04_INCOMPATIBLE_CHANGE.md#--231-bootstrap_witness)
- [2.3.2 redeemers](../CHANGES.md#232-redeemers) in [04](04_INCOMPATIBLE_CHANGE.md#--232-redeemers)
- [2.5 script](../CHANGES.md#25-script), [2.5.1 native_script](../CHANGES.md#251-native_script), and [2.6 language](../CHANGES.md#26-language) in [02](02_COMPATIBLE_EXPAND.md)
- [2.1 mempool_transaction](../CHANGES.md#21-mempool_transaction) in [03](03_SERIALIZATION_VARIANCE.md#--121-block_transaction-and-21-mempool_transaction)

See previous decisions: [DIJK-0003](99_DECISIONS.md#dijk-0003), [DIJK-0012](99_DECISIONS.md#dijk-0012), [DIJK-0020](99_DECISIONS.md#dijk-0020), [DIJK-0025](99_DECISIONS.md#dijk-0025).

Entities: creates `Transaction`, `TransactionBody`, `TransactionWitnessSet`, `TransactionOutput`, `NativeScripts`, `PlutusList`, `Redeemers`, `ScriptDataHash`, and fake `BootstrapWitness` values. Uses `AuxiliaryData`, `Costmdls`, `Language`, `Value`, `MultiAsset`, `ScriptRef`, `Certificates`, and `VotingProposals`. Gains `Guards`, `SubTransactions`, `RequiredTopLevelGuards`, `DirectDeposits`, `AccountBalanceIntervals`, and `TransactionSerdeFormat`.

Folder: existing modules. Edit:

- `rust/src/builders/tx_builder.rs`
- `rust/src/builders/fakes.rs`
- `rust/src/builders/script_structs/native_script_source.rs`
- `rust/src/builders/tx_builder_constants.rs`

### New body fields

Replace `required_signers` with a `GuardsBuilder` and add the new optional fields. Initialize them in `new`.

```rust
// rust/src/builders/tx_builder.rs
// replace required_signers: Ed25519KeyHashes with
    pub(crate) guards: GuardsBuilder,
// add after donation
    pub(crate) sub_transactions: Vec<TxBuilderSubTransaction>,
    pub(crate) required_top_level_guards: Option<RequiredTopLevelGuards>,
    pub(crate) direct_deposits: Option<DirectDeposits>,
    pub(crate) account_balance_intervals: Option<AccountBalanceIntervals>,
    pub(crate) starting_account_balance_intervals: Option<AccountBalanceIntervals>,
```

```rust
// rust/src/builders/tx_builder.rs
// in build_and_size, replace the 02 placeholder values
            guards: self.guards.build(),
            sub_transactions: self.build_sub_transactions(),
            required_top_level_guards: self.required_top_level_guards.clone(),
            direct_deposits: self.direct_deposits.clone(),
            account_balance_intervals: self.account_balance_intervals.clone(),
            starting_account_balance_intervals: self.starting_account_balance_intervals.clone(),
```

04 adds `sub_transactions` to `TransactionBody` but does not update this struct literal. Initialize that field to `None` when 04 lands if this entry has not landed yet.

Keys 24–27 need no witness from the named account or credential, so plain setters are enough. Follow `set_donation` and `remove_ttl`: add `set_*`, `get_*`, and `remove_*` for each field. Reject an empty map in each setter, because each of these CDDL maps is nonempty.

```rust
// rust/src/builders/tx_builder.rs
    pub fn set_direct_deposits(&mut self, direct_deposits: &DirectDeposits) -> Result<(), JsError> {
        if direct_deposits.len() == 0 {
            return Err(JsError::from_str("Direct deposits cannot be empty"));
        }
        self.direct_deposits = Some(direct_deposits.clone());
        Ok(())
    }

    pub fn get_direct_deposits(&self) -> Option<DirectDeposits> {
        self.direct_deposits.clone()
    }

    pub fn remove_direct_deposits(&mut self) {
        self.direct_deposits = None;
    }
```

Write the same three methods for `required_top_level_guards`, `account_balance_intervals`, and `starting_account_balance_intervals`. `set_starting_account_balance_intervals` takes `&AccountBalanceIntervals`, and `get_starting_account_balance_intervals` returns `Option<AccountBalanceIntervals>`. Store `AccountBalanceInterval` values as given, so an exact `coin` stays distinct from a range.

Add direct deposits to `get_total_output`, beside `donation`. Coin selection, change calculation, and `validate_balance` all read that total. Balance intervals move no value and add no witness, so they only add size, which `fake_full_tx` already measures.

```rust
// rust/src/builders/tx_builder.rs
// in get_total_output, after the donation block
        if let Some(deposits) = &self.direct_deposits {
            for coin in deposits.0.values() {
                total = total.checked_add(&Value::new(coin))?;
            }
        }
```

### Guards

Add `set_guards_builder` and `remove_guards_builder`. Keep `add_required_signer` and forward it to the same `GuardsBuilder`.

```rust
// rust/src/builders/tx_builder.rs
    pub fn set_guards_builder(&mut self, guards: &GuardsBuilder) {
        self.guards = guards.clone();
    }

    pub fn remove_guards_builder(&mut self) {
        self.guards = GuardsBuilder::new();
    }

    pub fn add_required_signer(&mut self, key: &Ed25519KeyHash) {
        // a repeated key stays a no-op, as before
        let _ = self.guards.add(key);
    }
```

Wire `self.guards` into every place that reads the other child builders:

- `count_needed_vkeys`, in place of `tx_builder.required_signers`
- `get_reference_inputs`
- `get_total_ref_scripts_size`
- `calc_script_data_hash`
- `get_combined_native_scripts`
- `get_combined_plutus_scripts`
- `has_plutus_inputs`

`build_tx` then requires a script data hash and collateral for a Plutus guard.

### Native script guards

`ScriptRequireGuard` succeeds only if its credential is in `guards`. Add a collector on `NativeScriptSource` that walks `ScriptRequireGuard` and `ScriptAll`. Skip `ScriptAny` and `ScriptNOfK`, because another branch may satisfy those.

```rust
// rust/src/builders/script_structs/native_script_source.rs
pub(crate) fn collect_required_guards(script: &NativeScript, out: &mut Credentials) {
    match &script.0 {
        NativeScriptEnum::ScriptRequireGuard(guard) => {
            out.add(&guard.credential);
        }
        NativeScriptEnum::ScriptAll(all) => {
            for child in all.native_scripts.iter() {
                collect_required_guards(child, out);
            }
        }
        _ => {}
    }
}
```

In `build_tx`, run this over `get_combined_native_scripts` and fail when a collected credential is missing from `self.guards`. Do not add script guards automatically, because the builder does not have their witnesses. A native script on a ref input carries only its hash, so the caller supplies those guards.

Leave `From<&NativeScript> for Ed25519KeyHashes` unchanged, as 02 does. Once the guard is in `self.guards`, `count_needed_vkeys` counts its key.

### Sub-transactions

A `SubTransaction` does not carry the value of its inputs or the size of its ref scripts. Store both beside it.

```rust
// rust/src/builders/tx_builder.rs
#[derive(Clone, Debug)]
pub(crate) struct TxBuilderSubTransaction {
    pub(crate) tx: SubTransaction,
    pub(crate) inputs_value: Value,
    pub(crate) ref_scripts: HashMap<TransactionInput, usize>,
}
```

```rust
// rust/src/builders/tx_builder.rs
    pub fn add_sub_transaction(
        &mut self,
        sub_transaction: &SubTransaction,
        inputs_value: &Value,
    ) -> Result<(), JsError> {
        if self.sub_transactions.iter().any(|s| &s.tx == sub_transaction) {
            return Err(JsError::from_str("Sub-transaction already exists"));
        }
        self.sub_transactions.push(TxBuilderSubTransaction {
            tx: sub_transaction.clone(),
            inputs_value: inputs_value.clone(),
            ref_scripts: HashMap::new(),
        });
        Ok(())
    }

    pub fn add_sub_transaction_ref_script(
        &mut self,
        index: usize,
        input: &TransactionInput,
        script_size: usize,
    ) -> Result<(), JsError> {
        let sub = self.sub_transactions.get_mut(index)
            .ok_or(JsError::from_str("Sub-transaction index out of range"))?;
        sub.ref_scripts.insert(input.clone(), script_size);
        Ok(())
    }

    pub fn remove_sub_transactions(&mut self) {
        self.sub_transactions.clear();
    }

    fn build_sub_transactions(&self) -> Option<SubTransactions> {
        if self.sub_transactions.is_empty() {
            return None;
        }
        let mut txs = SubTransactions::new();
        for sub in &self.sub_transactions {
            txs.add(&sub.tx);
        }
        Some(txs)
    }
```

Also add `add_sub_transaction_builder`, which takes a [SubTransactionBuilder](#subtransactionbuilder) and fills `inputs_value` and `ref_scripts` from it.

Count each sub-transaction in the batch totals:

- `get_total_input`: add `inputs_value`, withdrawals, certificate refunds, and minted assets.
- `get_total_output`: add outputs, certificate and proposal deposits, burned assets, `donation`, and `direct_deposits`.
- `min_fee`: add the ex-unit cost of each sub-transaction's redeemers. `fees::min_script_fee` reads only the top-level witness set. The byte size is already covered, because sub-transactions sit in the body.
- `get_total_ref_scripts_size`: add each `ref_scripts` entry to `sizes_map`.

Reuse `internal_get_implicit_input` and `internal_get_deposit` from `rust/src/utils.rs` for the certificate and withdrawal sums.

In `build_tx`:

- Require top-level collateral when any sub-transaction has redeemers. The top-level `script_data_hash` covers only the top-level witnesses.
- Fail when a sub-transaction lacks `script_data_hash` but has redeemers.
- Fail when a credential in a sub-transaction's `required_top_level_guards` is missing from `self.guards`.
- Fail when a Plutus guard's required datum is `nil`, or when a key or native guard has a datum.
- Fail when the same input is spent twice across the batch.

Check the top-level `required_top_level_guards` against `self.guards` the same way.

### Fees and limits

In `min_fee`, call `min_ref_script_fee_with_params` with the config stride and multiplier, falling back to 25600 and 1.2.

In `build`, next to the `max_tx_size` check, reject a total ref-script size above `max_ref_script_size_per_tx` when that limit is set.

### Witnesses and script data hash

`get_witness_set` and `fake_full_tx` already deduplicate native scripts, Plutus scripts, and datums. `calc_script_data_hash` appends `extra_datums` without deduplicating, so a repeated datum makes the hash differ from the witness set. Deduplicate before hashing.

```rust
// rust/src/builders/tx_builder.rs
// in calc_script_data_hash, before the hash_script_data call
        let datums = datums.map(|d| d.deduplicated_clone());
```

`PlutusWitnesses::collect` already deduplicates and builds map-form `Redeemers`. Plutus v4 scripts reach key 8 through `PlutusScripts` after 02. No edit there.

`fake_bootstrap_witness` already uses a 32-byte chain code. Handle the `Result` that 04 adds to `BootstrapWitness::new`.

```rust
// rust/src/builders/fakes.rs
    BootstrapWitness::new(&vkey, &signature, chain_code, addr.attributes()).unwrap()
```

### Plutus v4

`calc_script_data_hash` already requires a cost model for each used language, so a missing v4 cost model fails there.

CHANGES.md [2.5 script](../CHANGES.md#25-script) says old scripts cannot run in a transaction that uses the new guard field, and that nested transactions need v4. In `build_tx`, when the builder has a script guard or a sub-transaction, reject a top-level Plutus witness whose language is below `PlutusV4`. Confirm this rule against the ledger before landing it.

`TxBuilderConstants` holds test cost models up to v3. Add `plutus_dijkstra_cost_models` with a `Language::new_plutus_v4()` entry once the v4 cost model is published. The CDDL still marks its length as TBD, so leave the constants unchanged until then.

### Transaction format

Read the format from the config in `build_tx_unsafe` and `fake_full_tx`, so the size estimate matches the emitted transaction. Keep `is_valid: true`.

```rust
// rust/src/builders/tx_builder.rs — build_tx_unsafe
            serialization_format: Some(self.config.transaction_format.clone()),
```

```rust
// rust/src/builders/tx_builder.rs — fake_full_tx
        serialization_format: Some(tx_builder.config.transaction_format.clone()),
```

Imports: none beyond `crate::*`. Relies on [TransactionBuilderConfigBuilder](#transactionbuilderconfigbuilder), [CertificatesBuilder](#certificatesbuilder), [GuardsBuilder](#guardsbuilder), and the 01, 02, 03, and 04 types named above. Later user: [SubTransactionBuilder](#subtransactionbuilder).

---

## SubTransactionBuilder

Dijkstra changes:

- [2.2.3.2 sub_transaction_body](../CHANGES.md#2232-sub_transaction_body) in [04](04_INCOMPATIBLE_CHANGE.md#--2232-sub_transaction_body)
- [2.2.3.1 sub_transaction](../CHANGES.md#2231-sub_transaction) in [04](04_INCOMPATIBLE_CHANGE.md#--2231-sub_transaction)
- [2.2.1 guards](../CHANGES.md#221-guards) in [02](02_COMPATIBLE_EXPAND.md#x-221-guards)
- [2.2.4 required_top_level_guards](../CHANGES.md#224-required_top_level_guards), [2.2.5 direct_deposits](../CHANGES.md#225-direct_deposits), and [2.2.6 account_balance_intervals](../CHANGES.md#226-account_balance_intervals) in [01](01_ZERO_CONFLICT.md)

Entities: creates `SubTransaction`, `SubTransactionBody`, `TransactionWitnessSet`, and `ScriptDataHash`. Uses `TransactionInputs`, `TransactionOutput`, `Guards`, `RequiredTopLevelGuards`, `DirectDeposits`, `AccountBalanceIntervals`, `AuxiliaryData`, and `Costmdls`.

Folder: `rust/src/builders/`. New module `sub_tx_builder`. New file `rust/src/builders/sub_tx_builder.rs`.

Register in `rust/src/builders/mod.rs`:

```rust
mod sub_tx_builder;
pub use sub_tx_builder::*;
```

04 leaves this builder for later. Wrap a private `TransactionBuilder` and reuse its witness, ref-input, and script-data-hash logic. Expose only the fields `sub_transaction_body` allows: inputs, outputs, ttl, certificates, withdrawals, auxiliary data, validity start, mint, script data hash, guards, reference inputs, votes, proposals, treasury value, donation, required top-level guards, direct deposits, and account balance intervals.

Leave out fee, collateral, coin selection, change, sub-transactions, and starting account balance intervals.

```rust
// rust/src/builders/sub_tx_builder.rs
use crate::*;

#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct SubTransactionBuilder {
    inner: TransactionBuilder,
}

#[wasm_bindgen]
impl SubTransactionBuilder {
    pub fn new(cfg: &TransactionBuilderConfig) -> Self {
        Self { inner: TransactionBuilder::new(cfg) }
    }

    pub fn set_inputs(&mut self, inputs: &TxInputsBuilder) {
        self.inner.set_inputs(inputs);
    }

    pub fn add_output(&mut self, output: &TransactionOutput) -> Result<(), JsError> {
        self.inner.add_output(output)
    }

    // forward the other allowed setters to self.inner

    pub fn calc_script_data_hash(&mut self, cost_models: &Costmdls) -> Result<(), JsError> {
        self.inner.calc_script_data_hash(cost_models)
    }

    pub fn build(&self) -> Result<SubTransactionBody, JsError> {
        let b = &self.inner;
        Ok(SubTransactionBody {
            inputs: b.inputs.inputs(),
            outputs: b.outputs.clone(),
            ttl: b.ttl,
            certs: b.certs.as_ref().map(|x| x.build()),
            withdrawals: b.withdrawals.as_ref().map(|x| x.build()),
            auxiliary_data_hash: b.auxiliary_data.as_ref().map(utils::hash_auxiliary_data),
            validity_start_interval: b.validity_start_interval,
            mint: b.mint.as_ref().map(|x| x.build()).transpose()?,
            script_data_hash: b.script_data_hash.clone(),
            guards: b.guards.build(),
            network_id: None,
            reference_inputs: b.get_reference_inputs().to_option(),
            voting_procedures: b.voting_procedures.as_ref().map(|x| x.build()),
            voting_proposals: b.voting_proposals.as_ref().map(|x| x.build()),
            donation: b.donation.clone(),
            current_treasury_value: b.current_treasury_value.clone(),
            required_top_level_guards: b.required_top_level_guards.clone(),
            direct_deposits: b.direct_deposits.clone(),
            account_balance_intervals: b.account_balance_intervals.clone(),
        })
    }

    pub fn build_sub_tx(&self) -> Result<SubTransaction, JsError> {
        if self.inner.has_plutus_inputs() && self.inner.script_data_hash.is_none() {
            return Err(JsError::from_str(
                "Plutus inputs are present, but script data hash is not specified",
            ));
        }
        self.inner.validate_inputs_intersection()?;
        Ok(SubTransaction::new(
            &self.build()?,
            &self.inner.get_witness_set(),
            self.inner.auxiliary_data.clone(),
        ))
    }
}
```

Make `has_plutus_inputs` and `validate_inputs_intersection` `pub(crate)` in `tx_builder.rs`. Do not call `validate_balance` or `validate_fee`, because a sub-transaction may be unbalanced and pays no fee. Allow an empty input set, which `set<transaction_input>` permits.

Expose `get_total_input` and `get_total_output` so a batcher can see the imbalance. Add a `pub(crate)` accessor on `TransactionBuilder` that returns the ref-script size map, so `add_sub_transaction_builder` can copy it.

Imports: `use crate::*;`. Relies on 04 `SubTransactionBody` and `SubTransaction`, and on [TransactionBuilder](#transactionbuilder). Later user: `TransactionBuilder::add_sub_transaction_builder`.

---

## TxBatchBuilder

Dijkstra changes:

- [2.1 mempool_transaction](../CHANGES.md#21-mempool_transaction) in [03](03_SERIALIZATION_VARIANCE.md#--121-block_transaction-and-21-mempool_transaction)
- [2.3.1 bootstrap_witness](../CHANGES.md#231-bootstrap_witness) in [04](04_INCOMPATIBLE_CHANGE.md#--231-bootstrap_witness)

See previous decisions: [DIJK-0003](99_DECISIONS.md#dijk-0003).

Entities: creates `Transaction`, `TransactionBody`, `TransactionOutput`, `Value`, `MultiAsset`, `TransactionWitnessSet`, and fake `BootstrapWitness` values through `batch_tools`. Uses `TransactionBuilderConfig`.

Folder: existing modules. Edit:

- `rust/src/builders/batch_tools/cbor_calculator.rs`
- `rust/src/builders/batch_tools/asset_categorizer.rs`
- `rust/src/builders/batch_tools/proposals.rs`

`tx_batch_builder.rs` itself needs no edit. Its helpers size and build each transaction.

03 already asks `CborCalculator::get_bare_tx_size` to follow the format. Pass the config format in.

```rust
// rust/src/builders/batch_tools/cbor_calculator.rs
    pub(super) fn get_bare_tx_size(has_auxiliary: bool, format: &TransactionSerdeFormat) -> usize {
        let mut size = match format {
            TransactionSerdeFormat::MempoolTx => CborCalculator::get_struct_size(3),
            TransactionSerdeFormat::LegacyTx | TransactionSerdeFormat::BlockTx => {
                CborCalculator::get_struct_size(4) + 1 // 1 byte for bool is_valid
            }
        };
        if !has_auxiliary {
            size += 1; // 1 byte for None auxiliary
        }
        size
    }
```

```rust
// rust/src/builders/batch_tools/asset_categorizer.rs
// in get_tx_proposal_size
        let mut size = CborCalculator::get_bare_tx_size(false, &self.config.transaction_format);
```

`TxProposal::create_tx` calls `Transaction::new`, which uses the 03 default. Set the config format on the result so the emitted bytes match the estimate.

```rust
// rust/src/builders/batch_tools/proposals.rs
// in create_tx
        let mut tx = Transaction::new(
            &body,
            &self.witnesses_calculator.create_mock_witnesses_set(),
            None,
        );
        tx.serialization_format = Some(asset_groups.transaction_format());
```

Add a `pub(super)` accessor `transaction_format` on `AssetCategorizer`.

`CborCalculator::get_boostrap_witness_size` calls `make_icarus_bootstrap_witness`. That helper needs its own update when `BootstrapWitness::new` returns `Result`. `WitnessesCalculator::create_mock_witnesses_set` uses the fixed `fake_bootstrap_witness` from [TransactionBuilder](#transactionbuilder).

`AssetCategorizer::build_value` creates a `MultiAsset` only when an output has assets. `WitnessesCalculator` counts each address once and rejects script inputs. Neither needs an edit.

Imports: none beyond `crate::*`. Relies on [TransactionBuilderConfigBuilder](#transactionbuilderconfigbuilder) and 03 `TransactionSerdeFormat`. Later user: `create_send_all`.

---

# Builders left unchanged

These builders were inspected and need no edit.

- `TransactionOutputBuilder` and `TransactionOutputAmountBuilder` in `rust/src/builders/output_builder.rs`. They pass `ScriptRef` through, so Plutus v4 and `ScriptRequireGuard` refs work after 02. `Value` serialization already drops an empty `MultiAsset`, and `Value` equality already treats it as absent.
- `TxInputsBuilder` in `rust/src/builders/tx_inputs_builder.rs`. It carries scripts and redeemers without matching on their variants. `add_required_signer` and `add_required_signers` only count key witnesses for the fee and do not write body key 14. Duplicate native scripts from `get_native_input_scripts` are removed by `TransactionWitnessSet`.
- `WithdrawalsBuilder` in `rust/src/builders/withdrawals_builder.rs`. [00 2.7](00_NO_CHANGE.md#x-27-withdrawals) keeps it unchanged.
- `VotingBuilder` in `rust/src/builders/voting_builder.rs`. Voting procedures do not change, and it carries scripts and redeemers without matching on their variants.
- `VotingProposalBuilder` in `rust/src/builders/voting_proposal_builder.rs`. [00 2.2.8](00_NO_CHANGE.md#x-228-proposal_procedures) keeps proposals unchanged. New `ProtocolParamUpdate` keys pass through inside `VotingProposal`.
- `ChangeConfig` in `rust/src/builders/tx_builder.rs`. It passes `ScriptRef` through.

The `RequiredSigners` alias stays `Ed25519KeyHashes` in 02. The child builders use it only to count key witnesses for the fee, so those uses stay.
