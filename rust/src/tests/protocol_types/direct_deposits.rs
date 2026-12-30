use crate::*;

fn key_addr(i: u8) -> RewardAddress {
    RewardAddress::new(1, &Credential::from_keyhash(&Ed25519KeyHash::from([i; 28])))
}

fn script_addr(i: u8) -> RewardAddress {
    RewardAddress::new(1, &Credential::from_scripthash(&ScriptHash::from([i; 28])))
}

fn coin(i: u64) -> Coin {
    Coin::from(i)
}

fn deposits(entries: &[(RewardAddress, u64)]) -> DirectDeposits {
    let mut deposits = DirectDeposits::new();
    for (key, value) in entries {
        deposits.insert(key, &coin(*value));
    }
    deposits
}

fn bech32(addr: &RewardAddress) -> String {
    addr.to_address().to_bech32(None).unwrap()
}

#[test]
fn direct_deposits_new_insert_get_len_keys() {
    let mut deposits = DirectDeposits::new();
    assert_eq!(deposits.len(), 0);
    assert_eq!(deposits.keys().len(), 0);
    assert_eq!(deposits.get(&key_addr(1)), None);

    assert_eq!(deposits.insert(&script_addr(2), &coin(20)), None);
    assert_eq!(deposits.insert(&key_addr(1), &coin(10)), None);
    assert_eq!(deposits.len(), 2);
    assert_eq!(deposits.get(&script_addr(2)), Some(coin(20)));
    assert_eq!(deposits.get(&key_addr(1)), Some(coin(10)));
    assert_eq!(
        deposits.keys(),
        RewardAddresses::from(vec![script_addr(2), key_addr(1)])
    );

    assert_eq!(deposits.insert(&script_addr(2), &coin(30)), Some(coin(20)));
    assert_eq!(deposits.len(), 2);
    assert_eq!(deposits.get(&script_addr(2)), Some(coin(30)));
    assert_eq!(
        deposits.keys(),
        RewardAddresses::from(vec![key_addr(1), script_addr(2)])
    );
}

#[test]
fn direct_deposits_key_and_script_addresses_are_distinct() {
    let deposits = deposits(&[(key_addr(1), 1), (script_addr(1), 2)]);
    assert_eq!(deposits.len(), 2);
    assert_eq!(deposits.get(&key_addr(1)), Some(coin(1)));
    assert_eq!(deposits.get(&script_addr(1)), Some(coin(2)));
}

#[test]
fn direct_deposits_none_or_empty() {
    let mut deposits = DirectDeposits::default();
    assert!(deposits.is_none_or_empty());
    deposits.insert(&key_addr(1), &coin(0));
    assert!(!deposits.is_none_or_empty());
}

#[test]
fn direct_deposits_clone_and_eq() {
    let value = deposits(&[(key_addr(1), 10), (script_addr(2), 20)]);
    assert_eq!(value.clone(), value);
    assert_eq!(value, deposits(&[(key_addr(1), 10), (script_addr(2), 20)]));
    assert_ne!(value, deposits(&[(key_addr(1), 10), (script_addr(2), 21)]));
    assert_ne!(value, deposits(&[(key_addr(1), 10), (script_addr(3), 20)]));
    assert_ne!(value, deposits(&[(script_addr(2), 20), (key_addr(1), 10)]));
}

#[test]
fn direct_deposits_json_round_trip() {
    let value = deposits(&[(key_addr(2), 20), (key_addr(1), u64::MAX)]);
    let json = value.to_json().unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        parsed,
        serde_json::json!({
            bech32(&key_addr(1)): u64::MAX.to_string(),
            bech32(&key_addr(2)): "20",
        })
    );
    // JSON uses sorted key order, as Withdrawals does.
    assert_eq!(
        DirectDeposits::from_json(&json).unwrap(),
        deposits(&[(key_addr(1), u64::MAX), (key_addr(2), 20)])
    );

    let script = deposits(&[(script_addr(3), 5)]);
    assert_eq!(
        DirectDeposits::from_json(&script.to_json().unwrap()).unwrap(),
        script
    );
}

#[test]
fn direct_deposits_json_sorts_by_reward_address() {
    let testnet = RewardAddress::new(0, &key_addr(9).payment_cred());
    let value = deposits(&[
        (key_addr(2), 4),
        (key_addr(1), 3),
        (script_addr(5), 2),
        (testnet.clone(), 1),
    ]);
    let expected = format!(
        "{{\n  \"{}\": \"1\",\n  \"{}\": \"2\",\n  \"{}\": \"3\",\n  \"{}\": \"4\"\n}}",
        bech32(&testnet),
        bech32(&script_addr(5)),
        bech32(&key_addr(1)),
        bech32(&key_addr(2)),
    );
    assert_eq!(value.to_json().unwrap(), expected);

    let mut withdrawals = Withdrawals::new();
    for (key, amount) in &value.0 {
        withdrawals.insert(key, amount);
    }
    assert_eq!(withdrawals.to_json().unwrap(), expected);

    // Decoding sorts even when the JSON object lists keys in another order.
    let reversed = format!(
        "{{\"{}\":\"4\",\"{}\":\"3\",\"{}\":\"2\",\"{}\":\"1\"}}",
        bech32(&key_addr(2)),
        bech32(&key_addr(1)),
        bech32(&script_addr(5)),
        bech32(&testnet),
    );
    assert_eq!(
        DirectDeposits::from_json(&reversed).unwrap().keys(),
        RewardAddresses::from(vec![testnet, script_addr(5), key_addr(1), key_addr(2)])
    );
}

#[test]
fn direct_deposits_json_duplicate_key_keeps_last_value() {
    let key = bech32(&key_addr(1));
    let json = format!("{{\"{key}\":\"1\",\"{key}\":\"2\"}}");
    let value = DirectDeposits::from_json(&json).unwrap();
    assert_eq!(value, deposits(&[(key_addr(1), 2)]));
    let withdrawals = Withdrawals::from_json(&json).unwrap();
    assert_eq!(withdrawals.len(), 1);
    assert_eq!(withdrawals.get(&key_addr(1)), Some(coin(2)));
}

#[test]
fn direct_deposits_empty_json_round_trip() {
    let empty = DirectDeposits::new();
    let json = empty.to_json().unwrap();
    assert_eq!(json, "{}");
    assert_eq!(DirectDeposits::from_json(&json).unwrap(), empty);
}

#[test]
fn direct_deposits_json_schema() {
    assert_eq!(DirectDeposits::schema_name(), "DirectDeposits");
    assert!(!DirectDeposits::is_referenceable());
    let schema = serde_json::to_value(schemars::schema_for!(DirectDeposits)).unwrap();
    assert_eq!(schema["title"], "DirectDeposits");
    assert_eq!(schema["type"], "object");
    assert!(schema.get("minProperties").is_none());
    assert_eq!(
        schema["additionalProperties"],
        serde_json::json!({ "type": "string" })
    );
}

#[test]
fn direct_deposits_rejects_invalid_json() {
    let key = bech32(&key_addr(1));
    // Not an object.
    assert!(DirectDeposits::from_json("[]").is_err());
    // Key is not a bech32 address.
    assert!(DirectDeposits::from_json(r#"{"stake1":"1"}"#).is_err());
    // Key is an enterprise address.
    let enterprise = EnterpriseAddress::new(1, &key_addr(1).payment_cred())
        .to_address()
        .to_bech32(None)
        .unwrap();
    let invalid = serde_json::json!({ enterprise: "1" });
    assert!(DirectDeposits::from_json(&invalid.to_string()).is_err());
    // Invalid coin.
    for value in [
        serde_json::json!(1),
        serde_json::json!(null),
        serde_json::json!("-1"),
        serde_json::json!("abc"),
        serde_json::json!("18446744073709551616"),
    ] {
        let invalid = serde_json::json!({ key.clone(): value });
        assert!(DirectDeposits::from_json(&invalid.to_string()).is_err());
    }
    assert!(DirectDeposits::from_json("{").is_err());
}
