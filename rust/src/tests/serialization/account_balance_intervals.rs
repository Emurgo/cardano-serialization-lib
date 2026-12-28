use crate::*;

fn key_addr(i: u8) -> RewardAddress {
    RewardAddress::new(1, &Credential::from_keyhash(&Ed25519KeyHash::from([i; 28])))
}

fn script_addr(i: u8) -> RewardAddress {
    RewardAddress::new(1, &Credential::from_scripthash(&ScriptHash::from([i; 28])))
}

fn key_hex(i: u8) -> String {
    format!("581de1{}", hex::encode([i; 28]))
}

fn script_hex(i: u8) -> String {
    format!("581df1{}", hex::encode([i; 28]))
}

fn exact(i: u64) -> AccountBalanceInterval {
    AccountBalanceInterval::new_exact(&Coin::from(i))
}

fn range(lower: Option<u64>, upper: Option<u64>) -> AccountBalanceInterval {
    AccountBalanceInterval::new_range(lower.map(Coin::from), upper.map(Coin::from)).unwrap()
}

fn intervals(entries: &[(RewardAddress, AccountBalanceInterval)]) -> AccountBalanceIntervals {
    let mut intervals = AccountBalanceIntervals::new();
    for (key, value) in entries {
        intervals.insert(key, value);
    }
    intervals
}

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    AccountBalanceIntervals::deserialize(&mut raw).unwrap_err()
}

#[test]
fn account_balance_intervals_cbor_round_trip() {
    let value = intervals(&[
        (script_addr(2), range(Some(1), Some(5))),
        (key_addr(1), exact(1000)),
        (key_addr(3), range(Some(2), None)),
        (key_addr(4), range(None, Some(6))),
    ]);
    let hex = format!(
        "a4{}820105{}1903e8{}8202f6{}82f606",
        script_hex(2),
        key_hex(1),
        key_hex(3),
        key_hex(4)
    );
    assert_eq!(value.to_hex(), hex);
    assert_eq!(
        AccountBalanceIntervals::from_bytes(value.to_bytes()).unwrap(),
        value
    );
    assert_eq!(AccountBalanceIntervals::from_hex(&hex).unwrap(), value);
    assert_eq!(
        AccountBalanceIntervals::from_hex(&hex).unwrap().keys(),
        RewardAddresses::from(vec![script_addr(2), key_addr(1), key_addr(3), key_addr(4)])
    );
}

#[test]
fn account_balance_intervals_empty_cbor_round_trip() {
    let empty = AccountBalanceIntervals::new();
    assert_eq!(empty.to_hex(), "a0");
    assert_eq!(
        AccountBalanceIntervals::from_bytes(empty.to_bytes()).unwrap(),
        empty
    );
    let indefinite = AccountBalanceIntervals::from_hex("bfff").unwrap();
    assert_eq!(indefinite, empty);
    assert_eq!(indefinite.to_hex(), "a0");
}

#[test]
fn account_balance_intervals_indefinite_map() {
    let value = intervals(&[
        (script_addr(2), exact(7)),
        (key_addr(1), range(Some(1), None)),
    ]);
    let entries = format!("{}07{}8201f6", script_hex(2), key_hex(1));
    let decoded = AccountBalanceIntervals::from_hex(&format!("bf{entries}ff")).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(decoded.to_hex(), format!("a2{entries}"));
    // Indefinite range inside an indefinite map.
    let nested = format!("bf{}07{}9f01f6ffff", script_hex(2), key_hex(1));
    assert_eq!(AccountBalanceIntervals::from_hex(&nested).unwrap(), value);
    // Missing break.
    assert!(AccountBalanceIntervals::from_hex(&format!("bf{entries}")).is_err());
    // Special value other than break.
    assert!(AccountBalanceIntervals::from_hex(&format!("bf{entries}f6")).is_err());
}

#[test]
fn account_balance_intervals_single_entry() {
    let single = intervals(&[(key_addr(1), exact(1))]);
    let entry = format!("{}01", key_hex(1));
    assert_eq!(single.to_hex(), format!("a1{entry}"));
    assert_eq!(
        AccountBalanceIntervals::from_hex(&format!("a1{entry}")).unwrap(),
        single
    );
    assert_eq!(
        AccountBalanceIntervals::from_hex(&format!("bf{entry}ff")).unwrap(),
        single
    );
}

#[test]
fn account_balance_intervals_rejects_duplicate_keys() {
    let key = key_hex(1);
    for hex in [
        format!("a2{key}01{key}02"),
        format!("a2{key}01{key}01"),
        format!("a2{key}01{key}820102"),
        format!("bf{key}01{key}02ff"),
    ] {
        let err = decode_err(&hex).to_string();
        assert!(err.contains("Duplicate key"));
        assert!(err.contains(&key_addr(1).to_address().to_hex()));
    }
}

#[test]
fn account_balance_intervals_key_and_script_addresses_are_distinct() {
    let hex = format!("a2{}01{}02", key_hex(1), script_hex(1));
    let value = AccountBalanceIntervals::from_hex(&hex).unwrap();
    assert_eq!(value.len(), 2);
    assert_eq!(value.to_hex(), hex);
}

#[test]
fn account_balance_intervals_rejects_invalid_cbor() {
    let key = key_hex(1);
    // Not a map.
    assert!(AccountBalanceIntervals::from_hex(&format!("82{key}01")).is_err());
    // Fewer entries than declared.
    assert!(AccountBalanceIntervals::from_hex(&format!("a2{key}01")).is_err());
    // Break inside a definite map.
    assert!(AccountBalanceIntervals::from_hex(&format!("a2{key}01ff")).is_err());
    assert!(AccountBalanceIntervals::from_hex("a1ff").is_err());
    // Key is not a reward address.
    assert!(AccountBalanceIntervals::from_hex("a10101").is_err());
    assert!(
        AccountBalanceIntervals::from_hex(&format!("a1581c{}01", hex::encode([1; 28]))).is_err()
    );
    // Enterprise address.
    assert!(
        AccountBalanceIntervals::from_hex(&format!("a1581d61{}01", hex::encode([1; 28]))).is_err()
    );
    // Value is missing.
    assert!(AccountBalanceIntervals::from_hex(&format!("a1{key}")).is_err());
    // Invalid interval.
    for value in ["20", "f6", "ff", "8101", "82f6f6"] {
        let err = decode_err(&format!("a1{key}{value}")).to_string();
        assert!(err.contains("AccountBalanceIntervals.AccountBalanceInterval"));
    }
}
