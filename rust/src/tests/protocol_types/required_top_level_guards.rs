use crate::*;

fn key_cred(i: u8) -> Credential {
    Credential::from_keyhash(&Ed25519KeyHash::from([i; 28]))
}

fn script_cred(i: u8) -> Credential {
    Credential::from_scripthash(&ScriptHash::from([i; 28]))
}

fn data(i: u64) -> PlutusData {
    PlutusData::from(i)
}

fn guards(entries: &[(Credential, Option<PlutusData>)]) -> RequiredTopLevelGuards {
    let mut guards = RequiredTopLevelGuards::new();
    for (key, value) in entries {
        guards.insert(key, value.clone());
    }
    guards
}

fn json_entry(key: &Credential, value: Option<PlutusData>) -> serde_json::Value {
    serde_json::json!({ "credential": key, "plutus_data": value })
}

#[test]
fn required_top_level_guards_new_insert_get_len_keys() {
    let mut guards = RequiredTopLevelGuards::new();
    assert_eq!(guards.len(), 0);
    assert_eq!(guards.keys().len(), 0);
    assert!(!guards.contains(&key_cred(1)));
    assert_eq!(guards.get(&key_cred(1)), None);

    assert!(!guards.insert(&script_cred(2), Some(data(20))));
    assert!(!guards.insert(&key_cred(1), None));
    assert_eq!(guards.len(), 2);
    assert!(guards.contains(&script_cred(2)));
    assert!(guards.contains(&key_cred(1)));
    assert_eq!(guards.get(&script_cred(2)), Some(data(20)));
    assert_eq!(guards.get(&key_cred(1)), None);
    assert_eq!(
        guards.keys(),
        Credentials::from_vec(vec![script_cred(2), key_cred(1)])
    );

    assert!(guards.insert(&script_cred(2), None));
    assert_eq!(guards.len(), 2);
    assert!(guards.contains(&script_cred(2)));
    assert_eq!(guards.get(&script_cred(2)), None);
    assert_eq!(
        guards.keys(),
        Credentials::from_vec(vec![key_cred(1), script_cred(2)])
    );

    assert!(guards.insert(&key_cred(1), Some(data(10))));
    assert_eq!(guards.get(&key_cred(1)), Some(data(10)));
}

#[test]
fn required_top_level_guards_key_and_script_credentials_are_distinct() {
    let guards = guards(&[(key_cred(1), None), (script_cred(1), Some(data(1)))]);
    assert_eq!(guards.len(), 2);
    assert_eq!(guards.get(&key_cred(1)), None);
    assert_eq!(guards.get(&script_cred(1)), Some(data(1)));
}

#[test]
fn required_top_level_guards_none_or_empty() {
    let mut guards = RequiredTopLevelGuards::default();
    assert!(guards.is_none_or_empty());
    guards.insert(&key_cred(1), None);
    assert!(!guards.is_none_or_empty());
}

#[test]
fn required_top_level_guards_clone_and_eq() {
    let value = guards(&[(key_cred(1), None), (script_cred(2), Some(data(20)))]);
    assert_eq!(value.clone(), value);
    assert_eq!(
        value,
        guards(&[(key_cred(1), None), (script_cred(2), Some(data(20)))])
    );
    assert_ne!(
        value,
        guards(&[(key_cred(1), None), (script_cred(2), Some(data(21)))])
    );
    assert_ne!(
        value,
        guards(&[
            (key_cred(1), Some(data(0))),
            (script_cred(2), Some(data(20)))
        ])
    );
    assert_ne!(
        value,
        guards(&[(key_cred(1), None), (script_cred(3), Some(data(20)))])
    );
}

#[test]
fn required_top_level_guards_json_round_trip() {
    let guards = guards(&[(script_cred(2), Some(data(20))), (key_cred(1), None)]);
    let json = guards.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        value,
        serde_json::json!([
            json_entry(&script_cred(2), Some(data(20))),
            json_entry(&key_cred(1), None),
        ])
    );
    assert!(value[1]["plutus_data"].is_null());
    assert_eq!(RequiredTopLevelGuards::from_json(&json).unwrap(), guards);
}

#[test]
fn required_top_level_guards_empty_json_serialization() {
    let json = RequiredTopLevelGuards::new().to_json().unwrap();
    assert_eq!(json, "[]");
    let err = RequiredTopLevelGuards::from_json(&json).unwrap_err();
    assert!(err.as_string().unwrap().contains("Out of range: 0"));
}

#[test]
fn required_top_level_guards_json_schema() {
    assert_eq!(
        RequiredTopLevelGuards::schema_name(),
        "RequiredTopLevelGuards"
    );
    assert!(!RequiredTopLevelGuards::is_referenceable());
    let schema = serde_json::to_value(schemars::schema_for!(RequiredTopLevelGuards)).unwrap();
    assert_eq!(schema["title"], "RequiredTopLevelGuards");
    assert_eq!(schema["type"], "array");
    assert_eq!(
        schema["items"]["$ref"],
        "#/definitions/RequiredTopLevelGuard"
    );
    let entry = &schema["definitions"]["RequiredTopLevelGuard"];
    assert_eq!(entry["type"], "object");
    assert!(entry["properties"]["credential"].is_object());
    assert!(entry["properties"]["plutus_data"].is_object());
    assert_eq!(entry["required"], serde_json::json!(["credential"]));
}

#[test]
fn required_top_level_guards_rejects_invalid_json() {
    let key = key_cred(1);
    // Duplicate key.
    let duplicate = serde_json::json!([json_entry(&key, None), json_entry(&key, Some(data(1)))]);
    let err = RequiredTopLevelGuards::from_json(&duplicate.to_string()).unwrap_err();
    let err = err.as_string().unwrap();
    assert!(err.contains("duplicate"));
    assert!(err.contains(&key.to_hex()));
    // Not an array.
    assert!(RequiredTopLevelGuards::from_json("{}").is_err());
    // Element is not an entry object.
    assert!(RequiredTopLevelGuards::from_json("[1]").is_err());
    // Missing credential.
    assert!(RequiredTopLevelGuards::from_json(r#"[{"plutus_data":null}]"#).is_err());
    // Invalid credential.
    assert!(RequiredTopLevelGuards::from_json(r#"[{"credential":1,"plutus_data":null}]"#).is_err());
    // Invalid plutus data.
    let invalid = serde_json::json!([{ "credential": key, "plutus_data": true }]);
    assert!(RequiredTopLevelGuards::from_json(&invalid.to_string()).is_err());
    assert!(RequiredTopLevelGuards::from_json("[").is_err());
}
