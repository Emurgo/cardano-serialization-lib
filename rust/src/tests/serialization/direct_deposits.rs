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

fn deposits(entries: &[(RewardAddress, u64)]) -> DirectDeposits {
    let mut deposits = DirectDeposits::new();
    for (key, value) in entries {
        deposits.insert(key, &Coin::from(*value));
    }
    deposits
}

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    DirectDeposits::deserialize(&mut raw).unwrap_err()
}

#[test]
fn direct_deposits_cbor_round_trip() {
    let value = deposits(&[(script_addr(2), 7), (key_addr(1), 1000)]);
    let hex = format!("a2{}07{}1903e8", script_hex(2), key_hex(1));
    assert_eq!(value.to_hex(), hex);
    assert_eq!(DirectDeposits::from_bytes(value.to_bytes()).unwrap(), value);
    assert_eq!(DirectDeposits::from_hex(&hex).unwrap(), value);
    assert_eq!(
        DirectDeposits::from_hex(&hex).unwrap().keys(),
        RewardAddresses::from(vec![script_addr(2), key_addr(1)])
    );
}

#[test]
fn direct_deposits_coin_bounds() {
    for (amount, encoded) in [(0, "00"), (u64::MAX, "1bffffffffffffffff")] {
        let value = deposits(&[(key_addr(1), amount)]);
        let hex = format!("a1{}{encoded}", key_hex(1));
        assert_eq!(value.to_hex(), hex);
        assert_eq!(DirectDeposits::from_hex(&hex).unwrap(), value);
    }
}

#[test]
fn direct_deposits_matches_withdrawals_encoding() {
    let mut withdrawals = Withdrawals::new();
    withdrawals.insert(&script_addr(2), &Coin::from(7u64));
    withdrawals.insert(&key_addr(1), &Coin::from(1000u64));
    let value = deposits(&[(script_addr(2), 7), (key_addr(1), 1000)]);
    assert_eq!(value.to_hex(), withdrawals.to_hex());
}

#[test]
fn direct_deposits_empty_cbor_round_trip() {
    let empty = DirectDeposits::new();
    assert_eq!(empty.to_hex(), "a0");
    assert_eq!(DirectDeposits::from_bytes(empty.to_bytes()).unwrap(), empty);
    let indefinite = DirectDeposits::from_hex("bfff").unwrap();
    assert_eq!(indefinite, empty);
    assert_eq!(indefinite.to_hex(), "a0");
}

#[test]
fn direct_deposits_indefinite_map() {
    let value = deposits(&[(script_addr(2), 7), (key_addr(1), 1)]);
    let entries = format!("{}07{}01", script_hex(2), key_hex(1));
    assert_eq!(
        DirectDeposits::from_hex(&format!("bf{entries}ff")).unwrap(),
        value
    );
    // Missing break.
    assert!(DirectDeposits::from_hex(&format!("bf{entries}")).is_err());
    // Special value other than break.
    assert!(DirectDeposits::from_hex(&format!("bf{entries}f6")).is_err());
}

#[test]
fn direct_deposits_single_entry() {
    let single = deposits(&[(key_addr(1), 1)]);
    let entry = format!("{}01", key_hex(1));
    assert_eq!(single.to_hex(), format!("a1{entry}"));
    assert_eq!(
        DirectDeposits::from_hex(&format!("a1{entry}")).unwrap(),
        single
    );
    assert_eq!(
        DirectDeposits::from_hex(&format!("bf{entry}ff")).unwrap(),
        single
    );
}

#[test]
fn direct_deposits_rejects_duplicate_keys() {
    let key = key_hex(1);
    for hex in [
        format!("a2{key}01{key}02"),
        format!("a2{key}01{key}01"),
        format!("bf{key}01{key}02ff"),
    ] {
        let err = decode_err(&hex).to_string();
        assert!(err.contains("Duplicate key"));
        assert!(err.contains(&key_addr(1).to_address().to_hex()));
    }
}

#[test]
fn direct_deposits_key_and_script_addresses_are_distinct() {
    let hex = format!("a2{}01{}02", key_hex(1), script_hex(1));
    let value = DirectDeposits::from_hex(&hex).unwrap();
    assert_eq!(value.len(), 2);
    assert_eq!(value.to_hex(), hex);
}

#[test]
fn direct_deposits_rejects_invalid_cbor() {
    let key = key_hex(1);
    // Not a map.
    assert!(DirectDeposits::from_hex(&format!("82{key}01")).is_err());
    // Fewer entries than declared.
    assert!(DirectDeposits::from_hex(&format!("a2{key}01")).is_err());
    // Break inside a definite map.
    assert!(DirectDeposits::from_hex(&format!("a2{key}01ff")).is_err());
    assert!(DirectDeposits::from_hex("a1ff").is_err());
    // Key is not a reward address.
    assert!(DirectDeposits::from_hex("a10101").is_err());
    assert!(DirectDeposits::from_hex(&format!("a1581c{}01", hex::encode([1; 28]))).is_err());
    // Enterprise address.
    assert!(DirectDeposits::from_hex(&format!("a1581d61{}01", hex::encode([1; 28]))).is_err());
    // Value is missing.
    assert!(DirectDeposits::from_hex(&format!("a1{key}")).is_err());
    // Value is not a coin.
    for value in ["20", "4101", "f6", "ff", "c249010000000000000000"] {
        assert!(DirectDeposits::from_hex(&format!("a1{key}{value}")).is_err());
    }
}
