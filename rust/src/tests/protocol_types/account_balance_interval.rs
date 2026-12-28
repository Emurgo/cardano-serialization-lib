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

fn json_range(lower: Option<&str>, upper: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "Range": {
            "inclusive_lower_bound": lower,
            "exclusive_upper_bound": upper,
        }
    })
}

#[test]
fn account_balance_interval_exact_getters() {
    let value = exact(10);
    assert!(value.is_exact());
    assert!(!value.is_range());
    assert_eq!(value.get_exact(), Some(coin(10)));
    assert_eq!(value.get_inclusive_lower_bound(), None);
    assert_eq!(value.get_exclusive_upper_bound(), None);
}

#[test]
fn account_balance_interval_range_getters() {
    for (lower, upper) in [(Some(1), Some(5)), (Some(0), None), (None, Some(u64::MAX))] {
        let value = range(lower, upper);
        assert!(!value.is_exact());
        assert!(value.is_range());
        assert_eq!(value.get_exact(), None);
        assert_eq!(value.get_inclusive_lower_bound(), lower.map(coin));
        assert_eq!(value.get_exclusive_upper_bound(), upper.map(coin));
    }
}

#[test]
fn account_balance_interval_rejects_range_without_bounds() {
    let err = AccountBalanceInterval::new_range(None, None).unwrap_err();
    assert_eq!(
        err.as_string().unwrap(),
        "Deserialization failed in AccountBalanceInterval because: Out of range: 0 - must be in range 1 - 2"
    );
}

#[test]
fn account_balance_interval_clone_and_eq() {
    let value = range(Some(1), Some(5));
    assert_eq!(value.clone(), value);
    assert_eq!(value, range(Some(1), Some(5)));
    assert_ne!(value, range(Some(2), Some(5)));
    assert_ne!(value, range(Some(1), Some(6)));
    assert_ne!(value, range(Some(1), None));
    assert_ne!(value, range(None, Some(5)));
    assert_eq!(exact(3).clone(), exact(3));
    assert_ne!(exact(3), exact(4));
    // An exact value stays distinct from the range that accepts the same balance.
    assert_ne!(exact(3), range(Some(3), Some(4)));
}

#[test]
fn account_balance_interval_json_round_trip() {
    for (value, expected) in [
        (exact(0), serde_json::json!({ "Exact": "0" })),
        (
            exact(u64::MAX),
            serde_json::json!({ "Exact": u64::MAX.to_string() }),
        ),
        (range(Some(1), Some(5)), json_range(Some("1"), Some("5"))),
        (range(Some(1), None), json_range(Some("1"), None)),
        (range(None, Some(5)), json_range(None, Some("5"))),
    ] {
        let json = value.to_json().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, expected);
        assert_eq!(AccountBalanceInterval::from_json(&json).unwrap(), value);
    }

    // An omitted bound reads as absent.
    assert_eq!(
        AccountBalanceInterval::from_json(r#"{"Range":{"inclusive_lower_bound":"1"}}"#).unwrap(),
        range(Some(1), None)
    );
}

#[test]
fn account_balance_interval_json_rejects_range_without_bounds() {
    for json in [
        json_range(None, None).to_string(),
        r#"{"Range":{}}"#.to_string(),
    ] {
        let err = AccountBalanceInterval::from_json(&json).unwrap_err();
        assert!(err.as_string().unwrap().contains(
            "Deserialization failed in AccountBalanceInterval because: Out of range: 0 - must be in range 1 - 2"
        ));
    }
}

#[test]
fn account_balance_interval_json_schema() {
    assert_eq!(
        AccountBalanceInterval::schema_name(),
        "AccountBalanceInterval"
    );
    let schema = serde_json::to_value(schemars::schema_for!(AccountBalanceInterval)).unwrap();
    assert_eq!(schema["title"], "AccountBalanceInterval");
    assert_eq!(
        schema["allOf"][0]["$ref"],
        "#/definitions/AccountBalanceIntervalEnum"
    );
    let variants = schema["definitions"]["AccountBalanceIntervalEnum"]["oneOf"]
        .as_array()
        .unwrap();
    assert_eq!(variants.len(), 2);
    assert_eq!(variants[0]["required"], serde_json::json!(["Exact"]));
    assert_eq!(
        variants[0]["properties"]["Exact"],
        serde_json::json!({ "type": "string" })
    );
    assert_eq!(variants[1]["required"], serde_json::json!(["Range"]));
    let bounds = &variants[1]["properties"]["Range"]["properties"];
    assert!(bounds["inclusive_lower_bound"].is_object());
    assert!(bounds["exclusive_upper_bound"].is_object());
}

#[test]
fn account_balance_interval_rejects_invalid_json() {
    let invalid = [
        // Bare coin without a variant.
        serde_json::json!("1"),
        // Unknown variant.
        serde_json::json!({ "Other": "1" }),
        // Invalid exact coin.
        serde_json::json!({ "Exact": 1 }),
        serde_json::json!({ "Exact": null }),
        serde_json::json!({ "Exact": "-1" }),
        serde_json::json!({ "Exact": "18446744073709551616" }),
        // Invalid bound.
        json_range(Some("abc"), Some("5")),
        json_range(Some("1"), Some("-1")),
        // Both variants.
        serde_json::json!({ "Exact": "1", "Range": { "inclusive_lower_bound": "1" } }),
    ];
    for value in invalid {
        assert!(AccountBalanceInterval::from_json(&value.to_string()).is_err());
    }
    assert!(AccountBalanceInterval::from_json("{").is_err());
}
