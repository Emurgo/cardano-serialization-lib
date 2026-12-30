use crate::*;

fn interval(numerator: u64, denominator: u64) -> UnitInterval {
    UnitInterval::new(&BigNum::from(numerator), &BigNum::from(denominator))
}

fn capped(numerator: u64, denominator: u64) -> MaxPledgeLeverage {
    MaxPledgeLeverage::new_capped(&interval(numerator, denominator))
}

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    MaxPledgeLeverage::deserialize(&mut raw).unwrap_err()
}

#[test]
fn max_pledge_leverage_cbor_round_trip() {
    let cap = interval(2, 1);
    let capped_value = MaxPledgeLeverage::new_capped(&cap);
    assert_eq!(capped_value.to_hex(), cap.to_hex());
    assert_eq!(
        MaxPledgeLeverage::from_bytes(capped_value.to_bytes()).unwrap(),
        capped_value
    );
    assert_eq!(
        MaxPledgeLeverage::from_hex(&capped_value.to_hex()).unwrap(),
        capped_value
    );

    let uncapped = MaxPledgeLeverage::new_uncapped();
    assert_eq!(uncapped.to_hex(), "f6");
    assert_eq!(
        MaxPledgeLeverage::from_bytes(uncapped.to_bytes()).unwrap(),
        uncapped
    );
    assert_eq!(MaxPledgeLeverage::from_hex("f6").unwrap(), uncapped);
}

#[test]
fn max_pledge_leverage_matches_unit_interval_bytes() {
    for (numerator, denominator) in [(0, 1), (1, 2), (2, 1), (10_000, 1), (u64::MAX, 1)] {
        let cap = interval(numerator, denominator);
        let value = MaxPledgeLeverage::new_capped(&cap);
        assert_eq!(value.to_bytes(), cap.to_bytes());
        assert_eq!(
            MaxPledgeLeverage::from_bytes(cap.to_bytes()).unwrap(),
            value
        );
    }
}

#[test]
fn max_pledge_leverage_indefinite_unit_interval() {
    let value = capped(2, 1);
    let decoded = MaxPledgeLeverage::from_hex("d81e9f0201ff").unwrap();
    assert_eq!(decoded, value);
    assert_eq!(decoded.to_hex(), value.to_hex());
    assert!(decode_err("d81e9f0201")
        .to_string()
        .contains("MaxPledgeLeverage.UnitInterval"));
    assert!(decode_err("d81e9fff")
        .to_string()
        .contains("MaxPledgeLeverage.UnitInterval.numerator.BigNum"));
}

#[test]
fn max_pledge_leverage_non_minimal_unit_interval() {
    let decoded = MaxPledgeLeverage::from_hex("d81e82180201").unwrap();
    assert_eq!(decoded, capped(2, 1));
    assert_eq!(decoded.to_hex(), capped(2, 1).to_hex());
}

#[test]
fn max_pledge_leverage_rejects_invalid_cbor() {
    // Special value other than null.
    for hex in ["f4", "f5", "f7", "ff"] {
        let err = decode_err(hex).to_string();
        assert!(err.contains("MaxPledgeLeverage"));
        assert!(err.contains("Expected null"));
    }
    // Neither null nor a UnitInterval: decoder expects a tag-30 interval.
    for (hex, found) in [
        ("00", "UnsignedInteger"),
        ("20", "NegativeInteger"),
        ("80", "Array"),
        ("820201", "Array"),
        ("a0", "Map"),
        ("4101", "Bytes"),
        ("6161", "Text"),
    ] {
        let err = decode_err(hex).to_string();
        assert!(err.contains("MaxPledgeLeverage.UnitInterval"));
        assert!(err.contains("expected `Tag' byte"));
        assert!(err.contains(found));
    }
    // Tag other than 30.
    for hex in ["c24901", "d81d820201"] {
        let err = decode_err(hex).to_string();
        assert!(err.contains("MaxPledgeLeverage.UnitInterval.UnitInterval"));
        assert!(err.contains("Expected tag 30"));
    }
    // Truncated UnitInterval.
    assert!(decode_err("d81e")
        .to_string()
        .contains("MaxPledgeLeverage.UnitInterval"));
    assert!(decode_err("d81e82")
        .to_string()
        .contains("MaxPledgeLeverage.UnitInterval.numerator.BigNum"));
    assert!(decode_err("d81e8202")
        .to_string()
        .contains("MaxPledgeLeverage.UnitInterval.denominator.BigNum"));
    assert!(decode_err("")
        .to_string()
        .contains("Deserialization failed in MaxPledgeLeverage"));
}
