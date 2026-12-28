use crate::*;
use std::collections::HashSet;

fn interval(numerator: u64, denominator: u64) -> UnitInterval {
    UnitInterval::new(&BigNum::from(numerator), &BigNum::from(denominator))
}

fn capped(numerator: u64, denominator: u64) -> MaxPledgeLeverage {
    MaxPledgeLeverage::new_capped(&interval(numerator, denominator))
}

#[test]
fn max_pledge_leverage_new_and_getters() {
    let cap = interval(2, 1);
    let value = MaxPledgeLeverage::new_capped(&cap);
    assert_eq!(value.value(), Some(cap));

    let uncapped = MaxPledgeLeverage::new_uncapped();
    assert_eq!(uncapped.value(), None);
}

#[test]
fn max_pledge_leverage_accepts_zero_and_values_above_one() {
    // UnitInterval stores any BigNum pair. MaxPledgeLeverage does not add a range check.
    assert_eq!(capped(0, 1).value(), Some(interval(0, 1)));
    assert_eq!(capped(2, 1).value(), Some(interval(2, 1)));
    assert_eq!(capped(10_000, 1).value(), Some(interval(10_000, 1)));
}

#[test]
fn max_pledge_leverage_clone_eq_ord_and_hash() {
    let value = capped(2, 1);
    let uncapped = MaxPledgeLeverage::new_uncapped();
    assert_eq!(value.clone(), value);
    assert_eq!(value, capped(2, 1));
    assert_ne!(value, capped(3, 1));
    assert_ne!(value, uncapped);
    assert!(uncapped < value);
    assert!(value < capped(3, 1));
    assert!(capped(2, 1) < capped(2, 2));

    let set: HashSet<MaxPledgeLeverage> = vec![value.clone(), capped(2, 1), uncapped.clone()]
        .into_iter()
        .collect();
    assert_eq!(set.len(), 2);
    assert!(set.contains(&value));
    assert!(set.contains(&uncapped));
}

#[test]
fn max_pledge_leverage_json_round_trip() {
    for (value, expected) in [
        (
            capped(2, 1),
            serde_json::json!({
                "value": { "numerator": "2", "denominator": "1" }
            }),
        ),
        (
            capped(0, 1),
            serde_json::json!({
                "value": { "numerator": "0", "denominator": "1" }
            }),
        ),
        (
            MaxPledgeLeverage::new_uncapped(),
            serde_json::json!({ "value": null }),
        ),
    ] {
        let json = value.to_json().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, expected);
        assert_eq!(MaxPledgeLeverage::from_json(&json).unwrap(), value);
    }
}

#[test]
fn max_pledge_leverage_json_missing_value_is_uncapped() {
    let uncapped = MaxPledgeLeverage::new_uncapped();
    // Derived Option fields treat a missing `value` as None.
    for json in [
        serde_json::json!({}),
        serde_json::json!({ "numerator": "2", "denominator": "1" }),
    ] {
        assert_eq!(
            MaxPledgeLeverage::from_json(&json.to_string()).unwrap(),
            uncapped
        );
    }
    assert_eq!(
        MaxPledgeLeverage::from_json(&serde_json::json!({ "value": null }).to_string()).unwrap(),
        uncapped
    );
}

#[test]
fn max_pledge_leverage_json_schema() {
    assert_eq!(MaxPledgeLeverage::schema_name(), "MaxPledgeLeverage");
    let schema = serde_json::to_value(schemars::schema_for!(MaxPledgeLeverage)).unwrap();
    assert_eq!(schema["title"], "MaxPledgeLeverage");
    assert!(schema.get("required").is_none());
    let value = &schema["properties"]["value"]["anyOf"];
    assert_eq!(value[0]["$ref"], "#/definitions/UnitInterval");
    assert_eq!(value[1]["type"], "null");
    assert_eq!(
        schema["definitions"]["UnitInterval"]["required"],
        serde_json::json!(["denominator", "numerator"])
    );
}

#[test]
fn max_pledge_leverage_rejects_invalid_json() {
    let invalid = [
        // Bare null at the top level.
        serde_json::json!(null),
        // Value is not an interval or null.
        serde_json::json!({ "value": "2/1" }),
        serde_json::json!({ "value": 2 }),
        serde_json::json!({ "value": true }),
        // Interval fields are not decimal strings.
        serde_json::json!({ "value": { "numerator": 2, "denominator": "1" } }),
        serde_json::json!({ "value": { "numerator": "2", "denominator": 1 } }),
        // Missing interval field.
        serde_json::json!({ "value": { "numerator": "2" } }),
        serde_json::json!({ "value": { "denominator": "1" } }),
    ];
    for value in invalid {
        assert!(MaxPledgeLeverage::from_json(&value.to_string()).is_err());
    }
    assert!(MaxPledgeLeverage::from_json("{").is_err());
}
