use crate::*;

fn coin(i: u64) -> Coin {
    Coin::from(i)
}

fn exact(i: u64) -> AccountBalanceInterval {
    AccountBalanceInterval::new_exact(&coin(i))
}

fn range(lower: Option<u64>, upper: Option<u64>) -> AccountBalanceInterval {
    AccountBalanceInterval::new_range(lower.map(coin), upper.map(coin)).unwrap()
}

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    AccountBalanceInterval::deserialize(&mut raw).unwrap_err()
}

#[test]
fn account_balance_interval_cbor_round_trip() {
    for (value, hex) in [
        (exact(0), "00"),
        (exact(1000), "1903e8"),
        (exact(u64::MAX), "1bffffffffffffffff"),
        (range(Some(1), Some(5)), "820105"),
        (range(Some(1), None), "8201f6"),
        (range(None, Some(5)), "82f605"),
        (range(Some(0), Some(u64::MAX)), "82001bffffffffffffffff"),
    ] {
        assert_eq!(value.to_hex(), hex);
        assert_eq!(
            AccountBalanceInterval::from_bytes(value.to_bytes()).unwrap(),
            value
        );
        assert_eq!(AccountBalanceInterval::from_hex(hex).unwrap(), value);
    }
}

#[test]
fn account_balance_interval_exact_stays_distinct_from_range() {
    let exact_value = AccountBalanceInterval::from_hex("03").unwrap();
    let range_value = AccountBalanceInterval::from_hex("820304").unwrap();
    assert!(exact_value.is_exact());
    assert!(range_value.is_range());
    assert_ne!(exact_value, range_value);
    assert_eq!(exact_value.to_hex(), "03");
    assert_eq!(range_value.to_hex(), "820304");
}

#[test]
fn account_balance_interval_indefinite_array() {
    for (fields, value) in [
        ("0105", range(Some(1), Some(5))),
        ("01f6", range(Some(1), None)),
        ("f605", range(None, Some(5))),
    ] {
        let decoded = AccountBalanceInterval::from_hex(&format!("9f{fields}ff")).unwrap();
        assert_eq!(decoded, value);
        assert_eq!(decoded.to_hex(), format!("82{fields}"));
    }
    for invalid in ["9fff", "9f01ff", "9f0105f6", "9f010501ff", "9f0105"] {
        assert!(AccountBalanceInterval::from_hex(invalid).is_err());
    }
}

#[test]
fn account_balance_interval_non_minimal_coin() {
    let decoded = AccountBalanceInterval::from_hex("1801").unwrap();
    assert_eq!(decoded, exact(1));
    assert_eq!(decoded.to_hex(), "01");
}

#[test]
fn account_balance_interval_rejects_range_without_bounds() {
    for hex in ["82f6f6", "9ff6f6ff"] {
        assert!(decode_err(hex)
            .to_string()
            .contains("Out of range: 0 - must be in range 1 - 2"));
    }
}

#[test]
fn account_balance_interval_rejects_wrong_array_length() {
    for hex in ["80", "8101", "810105", "83010506"] {
        assert!(decode_err(hex)
            .to_string()
            .contains("(inclusive_lower_bound, exclusive_upper_bound)"));
    }
}

#[test]
fn account_balance_interval_rejects_invalid_cbor() {
    // Neither a coin nor an array.
    for hex in ["20", "4101", "6161", "a0", "f6", "c249010000000000000000"] {
        assert!(decode_err(hex)
            .to_string()
            .contains("expected coin or 2-array"));
    }
    // Special value other than null as a bound.
    for special in ["f4", "f5", "f7", "ff"] {
        for hex in [format!("82{special}05"), format!("8201{special}")] {
            assert!(decode_err(&hex).to_string().contains("Expected null"));
        }
    }
    // Bound is not a coin.
    for bound in ["20", "4101", "80", "c249010000000000000000"] {
        assert!(AccountBalanceInterval::from_hex(&format!("82{bound}05")).is_err());
        assert!(AccountBalanceInterval::from_hex(&format!("8201{bound}")).is_err());
    }
    // Missing bounds.
    assert!(AccountBalanceInterval::from_hex("82").is_err());
    assert!(AccountBalanceInterval::from_hex("8201").is_err());
    // Truncated coin.
    assert!(AccountBalanceInterval::from_hex("1903").is_err());
    assert!(AccountBalanceInterval::from_hex("").is_err());
}
