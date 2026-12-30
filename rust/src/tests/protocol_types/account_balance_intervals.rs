use crate::*;

fn key_addr(i: u8) -> RewardAddress {
    RewardAddress::new(1, &Credential::from_keyhash(&Ed25519KeyHash::from([i; 28])))
}

fn script_addr(i: u8) -> RewardAddress {
    RewardAddress::new(1, &Credential::from_scripthash(&ScriptHash::from([i; 28])))
}

fn exact(i: u64) -> AccountBalanceInterval {
    AccountBalanceInterval::new_exact(&Coin::from(i))
}

fn range(lower: u64, upper: u64) -> AccountBalanceInterval {
    AccountBalanceInterval::new_range(Some(Coin::from(lower)), Some(Coin::from(upper))).unwrap()
}

fn intervals(entries: &[(RewardAddress, AccountBalanceInterval)]) -> AccountBalanceIntervals {
    let mut intervals = AccountBalanceIntervals::new();
    for (key, value) in entries {
        intervals.insert(key, value);
    }
    intervals
}

fn bech32(addr: &RewardAddress) -> String {
    addr.to_address().to_bech32(None).unwrap()
}

#[test]
fn account_balance_intervals_new_insert_get_len_keys() {
    let mut intervals = AccountBalanceIntervals::new();
    assert_eq!(intervals.len(), 0);
    assert_eq!(intervals.keys().len(), 0);
    assert_eq!(intervals.get(&key_addr(1)), None);

    assert_eq!(intervals.insert(&script_addr(2), &range(10, 20)), None);
    assert_eq!(intervals.insert(&key_addr(1), &exact(10)), None);
    assert_eq!(intervals.len(), 2);
    assert_eq!(intervals.get(&script_addr(2)), Some(range(10, 20)));
    assert_eq!(intervals.get(&key_addr(1)), Some(exact(10)));
    assert_eq!(
        intervals.keys(),
        RewardAddresses::from(vec![script_addr(2), key_addr(1)])
    );

    assert_eq!(
        intervals.insert(&script_addr(2), &exact(30)),
        Some(range(10, 20))
    );
    assert_eq!(intervals.len(), 2);
    assert_eq!(intervals.get(&script_addr(2)), Some(exact(30)));
    assert_eq!(
        intervals.keys(),
        RewardAddresses::from(vec![key_addr(1), script_addr(2)])
    );
}

#[test]
fn account_balance_intervals_key_and_script_addresses_are_distinct() {
    let value = intervals(&[(key_addr(1), exact(1)), (script_addr(1), exact(2))]);
    assert_eq!(value.len(), 2);
    assert_eq!(value.get(&key_addr(1)), Some(exact(1)));
    assert_eq!(value.get(&script_addr(1)), Some(exact(2)));
}

#[test]
fn account_balance_intervals_none_or_empty() {
    let mut intervals = AccountBalanceIntervals::default();
    assert!(intervals.is_none_or_empty());
    intervals.insert(&key_addr(1), &exact(0));
    assert!(!intervals.is_none_or_empty());
}

#[test]
fn account_balance_intervals_clone_and_eq() {
    let value = intervals(&[(key_addr(1), exact(10)), (script_addr(2), range(1, 5))]);
    assert_eq!(value.clone(), value);
    assert_eq!(
        value,
        intervals(&[(key_addr(1), exact(10)), (script_addr(2), range(1, 5))])
    );
    assert_ne!(
        value,
        intervals(&[(key_addr(1), range(10, 11)), (script_addr(2), range(1, 5))])
    );
    assert_ne!(
        value,
        intervals(&[(key_addr(1), exact(10)), (script_addr(3), range(1, 5))])
    );
    assert_ne!(
        value,
        intervals(&[(script_addr(2), range(1, 5)), (key_addr(1), exact(10))])
    );
}

#[test]
fn account_balance_intervals_json_round_trip() {
    let value = intervals(&[(key_addr(2), range(1, 5)), (key_addr(1), exact(10))]);
    let json = value.to_json().unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        parsed,
        serde_json::json!({
            bech32(&key_addr(1)): { "Exact": "10" },
            bech32(&key_addr(2)): {
                "Range": { "inclusive_lower_bound": "1", "exclusive_upper_bound": "5" }
            },
        })
    );
    // JSON uses sorted key order, as DirectDeposits does.
    assert_eq!(
        AccountBalanceIntervals::from_json(&json).unwrap(),
        intervals(&[(key_addr(1), exact(10)), (key_addr(2), range(1, 5))])
    );

    let script = intervals(&[(script_addr(3), exact(5))]);
    assert_eq!(
        AccountBalanceIntervals::from_json(&script.to_json().unwrap()).unwrap(),
        script
    );
}

#[test]
fn account_balance_intervals_json_sorts_by_reward_address() {
    let testnet = RewardAddress::new(0, &key_addr(9).payment_cred());
    let value = intervals(&[
        (key_addr(2), exact(4)),
        (key_addr(1), exact(3)),
        (script_addr(5), exact(2)),
        (testnet.clone(), exact(1)),
    ]);
    let sorted = vec![testnet, script_addr(5), key_addr(1), key_addr(2)];

    let json = value.to_json().unwrap();
    let positions: Vec<_> = sorted
        .iter()
        .map(|addr| json.find(&bech32(addr)).unwrap())
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));

    // Decoding sorts even when the JSON object lists keys in another order.
    let reversed = sorted
        .iter()
        .rev()
        .map(|addr| format!("\"{}\":{{\"Exact\":\"1\"}}", bech32(addr)))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        AccountBalanceIntervals::from_json(&format!("{{{reversed}}}"))
            .unwrap()
            .keys(),
        RewardAddresses::from(sorted)
    );
}

#[test]
fn account_balance_intervals_json_duplicate_key_keeps_last_value() {
    let key = bech32(&key_addr(1));
    let json = format!("{{\"{key}\":{{\"Exact\":\"1\"}},\"{key}\":{{\"Exact\":\"2\"}}}}");
    assert_eq!(
        AccountBalanceIntervals::from_json(&json).unwrap(),
        intervals(&[(key_addr(1), exact(2))])
    );
}

#[test]
fn account_balance_intervals_empty_json_round_trip() {
    let empty = AccountBalanceIntervals::new();
    let json = empty.to_json().unwrap();
    assert_eq!(json, "{}");
    assert_eq!(AccountBalanceIntervals::from_json(&json).unwrap(), empty);
}

#[test]
fn account_balance_intervals_json_schema() {
    assert_eq!(
        AccountBalanceIntervals::schema_name(),
        "AccountBalanceIntervals"
    );
    assert!(!AccountBalanceIntervals::is_referenceable());
    let schema = serde_json::to_value(schemars::schema_for!(AccountBalanceIntervals)).unwrap();
    assert_eq!(schema["title"], "AccountBalanceIntervals");
    assert_eq!(schema["type"], "object");
    assert!(schema.get("minProperties").is_none());
    assert_eq!(
        schema["additionalProperties"]["$ref"],
        "#/definitions/AccountBalanceInterval"
    );
    assert!(schema["definitions"]["AccountBalanceInterval"].is_object());
}

#[test]
fn account_balance_intervals_rejects_invalid_json() {
    let key = bech32(&key_addr(1));
    // Not an object.
    assert!(AccountBalanceIntervals::from_json("[]").is_err());
    // Key is not a bech32 address.
    assert!(AccountBalanceIntervals::from_json(r#"{"stake1":{"Exact":"1"}}"#).is_err());
    // Key is an enterprise address.
    let enterprise = EnterpriseAddress::new(1, &key_addr(1).payment_cred())
        .to_address()
        .to_bech32(None)
        .unwrap();
    let invalid = serde_json::json!({ enterprise: { "Exact": "1" } });
    assert!(AccountBalanceIntervals::from_json(&invalid.to_string()).is_err());
    // Invalid interval.
    for value in [
        serde_json::json!("1"),
        serde_json::json!(null),
        serde_json::json!({ "Exact": "-1" }),
    ] {
        let invalid = serde_json::json!({ key.clone(): value });
        assert!(AccountBalanceIntervals::from_json(&invalid.to_string()).is_err());
    }
    // Range without bounds.
    let unbounded = serde_json::json!({ key: { "Range": {} } });
    let err = AccountBalanceIntervals::from_json(&unbounded.to_string()).unwrap_err();
    assert!(err
        .as_string()
        .unwrap()
        .contains("Out of range: 0 - must be in range 1 - 2"));
    assert!(AccountBalanceIntervals::from_json("{").is_err());
}
