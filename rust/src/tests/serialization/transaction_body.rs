use crate::*;
use crate::tests::fakes::{fake_anchor, fake_asset_name, fake_auxiliary_data_hash, fake_base_address, fake_key_hash, fake_policy_id, fake_reward_address, fake_script_data_hash, fake_tx_hash, fake_tx_input};

#[test]
fn transaction_round_trip_test() {
    let input = fake_tx_input(1);
    let output = TransactionOutput::new(&fake_base_address(2), &Value::new(&BigNum(1_000_001)));
    let inputs = TransactionInputs::from_vec(vec![input]);
    let outputs = TransactionOutputs(vec![output]);
    let fee = Coin::from(1_000_002u64);
    let mut body = TransactionBody::new_tx_body(&inputs, &outputs, &fee);
    let mut mint = Mint::new();
    let mint_asset =
        MintAssets::new_from_entry(&fake_asset_name(4), &Int::new(&BigNum(1_000_003u64)))
            .unwrap();
    mint.insert(&fake_policy_id(3), &mint_asset);

    let mut req_signers = Ed25519KeyHashes::new();
    req_signers.add(&fake_key_hash(5));

    let mut collateral_inputs = TransactionInputs::new();
    collateral_inputs.add(&fake_tx_input(6));

    let mut ref_inputs = TransactionInputs::new();
    ref_inputs.add(&fake_tx_input(7));

    let mut certs = Certificates::new();
    let stake_registration = StakeRegistration::new(&Credential::from_keyhash(&fake_key_hash(8)));
    certs.add(&Certificate::new_stake_registration(&stake_registration));

    let mut withdrawals = Withdrawals::new();
    withdrawals.insert(
        &RewardAddress::new(
            NetworkInfo::testnet_preprod().network_id(),
            &Credential::from_keyhash(&fake_key_hash(9)),
        ),
        &Coin::from(1_000_010u64),
    );

    let mut voting_procedures = VotingProcedures::new();
    let voter = Voter::new_drep_credential(&Credential::from_keyhash(&fake_key_hash(1)));
    let gov_action_id = GovernanceActionId::new(&fake_tx_hash(2), 0);
    let procedure = VotingProcedure::new(VoteKind::Abstain);
    voting_procedures.insert(&voter, &gov_action_id, &procedure);

    let mut voting_proposals = VotingProposals::new();
    let info_action = InfoAction::new();
    let action = GovernanceAction::new_info_action(&info_action);
    let proposal = VotingProposal::new(
        &action,
        &fake_anchor(),
        &fake_reward_address(3),
        &Coin::from(1_000_011u64),
    );
    voting_proposals.add(&proposal);

    body.set_ttl(&BigNum(1_000_003u64));
    body.set_certs(&certs);
    body.set_withdrawals(&withdrawals);
    body.set_update(&Update::new(&ProposedProtocolParameterUpdates::new(), 1));
    body.set_auxiliary_data_hash(&fake_auxiliary_data_hash(2));
    body.set_validity_start_interval_bignum(&SlotBigNum::from(1_000_004u64));
    body.set_mint(&mint);
    body.set_reference_inputs(&ref_inputs);
    body.set_script_data_hash(&fake_script_data_hash(3));
    body.set_collateral(&collateral_inputs);
    body.set_required_signers(&req_signers);
    body.set_network_id(&NetworkId::testnet());
    body.set_collateral_return(&TransactionOutput::new(
        &fake_base_address(4),
        &Value::new(&BigNum(1_000_005u64)),
    ));
    body.set_total_collateral(&Coin::from(1_000_006u64));
    body.set_voting_procedures(&voting_procedures);
    body.set_voting_proposals(&voting_proposals);
    body.set_donation(&Coin::from(1_000_007u64));
    body.set_current_treasury_value(&Coin::from(1_000_008u64));

    let mut guards = RequiredTopLevelGuards::new();
    guards.insert(&Credential::from_keyhash(&fake_key_hash(10)), None);

    let mut deposits = DirectDeposits::new();
    deposits.insert(&fake_reward_address(11), &Coin::from(1_000_009u64));

    let mut intervals = AccountBalanceIntervals::new();
    intervals.insert(
        &fake_reward_address(12),
        &AccountBalanceInterval::new_exact(&Coin::from(1_000_012u64)),
    );

    let mut starting = AccountBalanceIntervals::new();
    starting.insert(
        &fake_reward_address(13),
        &AccountBalanceInterval::new_range(Some(Coin::from(1u64)), Some(Coin::from(2u64))).unwrap(),
    );

    body.set_required_top_level_guards(&guards);
    body.set_direct_deposits(&deposits);
    body.set_account_balance_intervals(&intervals);
    body.set_starting_account_balance_intervals(&starting);

    let body_cbor = body.to_bytes();
    let body_hex_cbor = body.to_hex();
    let body_json = body.to_json().unwrap();

    assert_eq!(TransactionBody::from_bytes(body_cbor).unwrap(), body);
    assert_eq!(TransactionBody::from_hex(&body_hex_cbor).unwrap(), body);
    assert_eq!(TransactionBody::from_json(&body_json).unwrap(), body);
}

fn empty_body() -> TransactionBody {
    TransactionBody::new_tx_body(
        &TransactionInputs::new(),
        &TransactionOutputs::new(),
        &Coin::from(1u64),
    )
}

fn filled_guards() -> RequiredTopLevelGuards {
    let mut guards = RequiredTopLevelGuards::new();
    guards.insert(&Credential::from_keyhash(&fake_key_hash(1)), None);
    guards
}

fn filled_deposits() -> DirectDeposits {
    let mut deposits = DirectDeposits::new();
    deposits.insert(&fake_reward_address(2), &Coin::from(10u64));
    deposits
}

fn filled_intervals() -> AccountBalanceIntervals {
    let mut intervals = AccountBalanceIntervals::new();
    intervals.insert(
        &fake_reward_address(3),
        &AccountBalanceInterval::new_exact(&Coin::from(20u64)),
    );
    intervals
}

fn append_body_key(body_hex: &str, key: u8, value_hex: &str) -> String {
    let mut bytes = hex::decode(body_hex).unwrap();
    let header = bytes[0];
    assert!(
        (0xa0..=0xb7).contains(&header),
        "test helper needs a short CBOR map"
    );
    bytes[0] = header + 1;
    bytes.push(0x18);
    bytes.push(key);
    bytes.extend(hex::decode(value_hex).unwrap());
    hex::encode(bytes)
}

#[test]
fn transaction_body_dijkstra_fields_default_to_none() {
    let body = empty_body();
    assert_eq!(body.required_top_level_guards(), None);
    assert_eq!(body.direct_deposits(), None);
    assert_eq!(body.account_balance_intervals(), None);
    assert_eq!(body.starting_account_balance_intervals(), None);
}

#[test]
fn transaction_body_dijkstra_fields_getters_and_setters() {
    let mut body = empty_body();
    let guards = filled_guards();
    let deposits = filled_deposits();
    let intervals = filled_intervals();
    body.set_required_top_level_guards(&guards);
    body.set_direct_deposits(&deposits);
    body.set_account_balance_intervals(&intervals);
    body.set_starting_account_balance_intervals(&intervals);
    assert_eq!(body.required_top_level_guards(), Some(guards));
    assert_eq!(body.direct_deposits(), Some(deposits));
    assert_eq!(body.account_balance_intervals(), Some(intervals.clone()));
    assert_eq!(body.starting_account_balance_intervals(), Some(intervals));
}

#[test]
fn transaction_body_conway_omits_dijkstra_keys() {
    let body = empty_body();
    let hex = body.to_hex();
    let decoded = TransactionBody::from_hex(&hex).unwrap();
    assert_eq!(decoded, body);
    assert_eq!(decoded.required_top_level_guards(), None);
    assert_eq!(decoded.direct_deposits(), None);
    assert_eq!(decoded.account_balance_intervals(), None);
    assert_eq!(decoded.starting_account_balance_intervals(), None);
    assert!(!hex.contains("1818"));
    assert!(!hex.contains("1819"));
    assert!(!hex.contains("181a"));
    assert!(!hex.contains("181b"));
}

#[test]
fn transaction_body_dijkstra_keys_cbor_and_json_round_trip() {
    let mut body = empty_body();
    body.set_required_top_level_guards(&filled_guards());
    body.set_direct_deposits(&filled_deposits());
    body.set_account_balance_intervals(&filled_intervals());
    body.set_starting_account_balance_intervals(&filled_intervals());
    let hex = body.to_hex();
    assert!(hex.contains("1818"));
    assert!(hex.contains("1819"));
    assert!(hex.contains("181a"));
    assert!(hex.contains("181b"));
    assert_eq!(TransactionBody::from_hex(&hex).unwrap(), body);
    assert_eq!(
        TransactionBody::from_json(&body.to_json().unwrap()).unwrap(),
        body
    );
}

#[test]
fn transaction_body_omits_empty_dijkstra_maps_on_encode() {
    let conway_hex = empty_body().to_hex();
    let mut body = empty_body();
    body.set_required_top_level_guards(&RequiredTopLevelGuards::new());
    body.set_direct_deposits(&DirectDeposits::new());
    body.set_account_balance_intervals(&AccountBalanceIntervals::new());
    body.set_starting_account_balance_intervals(&AccountBalanceIntervals::new());
    assert_eq!(body.to_hex(), conway_hex);
}

#[test]
fn transaction_body_decodes_empty_direct_deposits_and_intervals() {
    let base = empty_body().to_hex();

    let deposits_hex = append_body_key(&base, 25, "a0");
    let deposits_body = TransactionBody::from_hex(&deposits_hex).unwrap();
    assert_eq!(deposits_body.direct_deposits(), Some(DirectDeposits::new()));
    assert_eq!(deposits_body.to_hex(), base);

    let intervals_hex = append_body_key(&base, 26, "a0");
    let intervals_body = TransactionBody::from_hex(&intervals_hex).unwrap();
    assert_eq!(
        intervals_body.account_balance_intervals(),
        Some(AccountBalanceIntervals::new())
    );
    assert_eq!(intervals_body.to_hex(), base);

    let starting_hex = append_body_key(&base, 27, "a0");
    let starting_body = TransactionBody::from_hex(&starting_hex).unwrap();
    assert_eq!(
        starting_body.starting_account_balance_intervals(),
        Some(AccountBalanceIntervals::new())
    );
    assert_eq!(starting_body.to_hex(), base);
}

#[test]
fn transaction_body_rejects_empty_required_top_level_guards() {
    let hex = append_body_key(&empty_body().to_hex(), 24, "a0");
    assert!(TransactionBody::from_hex(&hex).is_err());
}

#[test]
fn transaction_body_rejects_duplicate_dijkstra_keys() {
    let mut guards_body = empty_body();
    guards_body.set_required_top_level_guards(&filled_guards());
    let guards_hex = guards_body.to_hex();
    let duplicated_guards = append_body_key(&guards_hex, 24, &filled_guards().to_hex());
    let err = TransactionBody::from_hex(&duplicated_guards)
        .unwrap_err()
        .to_string();
    assert!(err.contains("Duplicate key"));

    let mut body = empty_body();
    body.set_direct_deposits(&filled_deposits());
    let hex = body.to_hex();
    let duplicated = append_body_key(&hex, 25, &filled_deposits().to_hex());
    let err = TransactionBody::from_hex(&duplicated)
        .unwrap_err()
        .to_string();
    assert!(err.contains("Duplicate key"));

    let mut intervals_body = empty_body();
    intervals_body.set_account_balance_intervals(&filled_intervals());
    let intervals_hex = intervals_body.to_hex();
    let duplicated_intervals = append_body_key(&intervals_hex, 26, &filled_intervals().to_hex());
    let err = TransactionBody::from_hex(&duplicated_intervals)
        .unwrap_err()
        .to_string();
    assert!(err.contains("Duplicate key"));

    let mut starting_body = empty_body();
    starting_body.set_starting_account_balance_intervals(&filled_intervals());
    let starting_hex = starting_body.to_hex();
    let duplicated_starting = append_body_key(&starting_hex, 27, &filled_intervals().to_hex());
    let err = TransactionBody::from_hex(&duplicated_starting)
        .unwrap_err()
        .to_string();
    assert!(err.contains("Duplicate key"));
}

#[test]
fn transaction_body_json_missing_dijkstra_fields_decode_as_none() {
    let mut value: serde_json::Value =
        serde_json::from_str(&empty_body().to_json().unwrap()).unwrap();
    let obj = value.as_object_mut().unwrap();
    obj.remove("required_top_level_guards");
    obj.remove("direct_deposits");
    obj.remove("account_balance_intervals");
    obj.remove("starting_account_balance_intervals");
    let decoded = TransactionBody::from_json(&value.to_string()).unwrap();
    assert_eq!(decoded.required_top_level_guards(), None);
    assert_eq!(decoded.direct_deposits(), None);
    assert_eq!(decoded.account_balance_intervals(), None);
    assert_eq!(decoded.starting_account_balance_intervals(), None);
}

#[test]
fn transaction_body_json_empty_maps_round_trip() {
    let mut body = empty_body();
    body.set_direct_deposits(&DirectDeposits::new());
    body.set_account_balance_intervals(&AccountBalanceIntervals::new());
    body.set_starting_account_balance_intervals(&AccountBalanceIntervals::new());
    let json = body.to_json().unwrap();
    let decoded = TransactionBody::from_json(&json).unwrap();
    assert_eq!(decoded.direct_deposits(), Some(DirectDeposits::new()));
    assert_eq!(
        decoded.account_balance_intervals(),
        Some(AccountBalanceIntervals::new())
    );
    assert_eq!(
        decoded.starting_account_balance_intervals(),
        Some(AccountBalanceIntervals::new())
    );
}

#[test]
fn transaction_body_still_rejects_key_23() {
    let hex = append_body_key(&empty_body().to_hex(), 23, "a0");
    let err = TransactionBody::from_hex(&hex).unwrap_err().to_string();
    assert!(err.contains("Found unexpected key"));
}
