use crate::*;

fn key_cred(i: u8) -> Credential {
    Credential::from_keyhash(&Ed25519KeyHash::from([i; 28]))
}

fn script_cred(i: u8) -> Credential {
    Credential::from_scripthash(&ScriptHash::from([i; 28]))
}

fn key_hex(i: u8) -> String {
    format!("8200581c{}", hex::encode([i; 28]))
}

fn script_hex(i: u8) -> String {
    format!("8201581c{}", hex::encode([i; 28]))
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

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    RequiredTopLevelGuards::deserialize(&mut raw).unwrap_err()
}

#[test]
fn required_top_level_guards_cbor_round_trip() {
    let value = guards(&[(script_cred(2), Some(data(7))), (key_cred(1), None)]);
    let hex = format!("a2{}07{}f6", script_hex(2), key_hex(1));
    assert_eq!(value.to_hex(), hex);
    assert_eq!(
        RequiredTopLevelGuards::from_bytes(value.to_bytes()).unwrap(),
        value
    );
    assert_eq!(RequiredTopLevelGuards::from_hex(&hex).unwrap(), value);
    assert_eq!(
        RequiredTopLevelGuards::from_hex(&hex).unwrap().keys(),
        Credentials::from_vec(vec![script_cred(2), key_cred(1)])
    );
}

#[test]
fn required_top_level_guards_plutus_data_kinds() {
    let key = script_hex(1);
    // Negative integer, bytes, list, map, constructor, and bignum.
    for datum in [
        "20",
        "4101",
        "8101",
        "a10102",
        "d87980",
        "c249010000000000000000",
    ] {
        let hex = format!("a1{key}{datum}");
        let value = RequiredTopLevelGuards::from_hex(&hex).unwrap();
        assert_eq!(
            value.get(&script_cred(1)),
            Some(PlutusData::from_hex(datum).unwrap())
        );
        assert_eq!(value.to_hex(), hex);
    }
}

#[test]
fn required_top_level_guards_keeps_plutus_data_bytes() {
    // Non-minimal integer encoding inside the datum.
    let hex = format!("a1{}1801", script_hex(1));
    assert_eq!(
        RequiredTopLevelGuards::from_hex(&hex).unwrap().to_hex(),
        hex
    );
}

#[test]
fn required_top_level_guards_empty_cbor_serialization() {
    let empty = RequiredTopLevelGuards::new();
    assert_eq!(empty.to_hex(), "a0");
    assert!(RequiredTopLevelGuards::from_bytes(empty.to_bytes()).is_err());
}

#[test]
fn required_top_level_guards_indefinite_map() {
    let value = guards(&[(script_cred(2), Some(data(7))), (key_cred(1), None)]);
    let entries = format!("{}07{}f6", script_hex(2), key_hex(1));
    assert_eq!(
        RequiredTopLevelGuards::from_hex(&format!("bf{entries}ff")).unwrap(),
        value
    );
    // Missing break.
    assert!(RequiredTopLevelGuards::from_hex(&format!("bf{entries}")).is_err());
    // Special value other than break.
    assert!(RequiredTopLevelGuards::from_hex(&format!("bf{entries}f6")).is_err());
}

#[test]
fn required_top_level_guards_length_bounds() {
    for empty in ["a0", "bfff"] {
        assert!(decode_err(empty).to_string().contains("Out of range: 0"));
    }

    let single = guards(&[(key_cred(1), None)]);
    let entry = format!("{}f6", key_hex(1));
    assert_eq!(single.to_hex(), format!("a1{entry}"));
    assert_eq!(
        RequiredTopLevelGuards::from_hex(&format!("a1{entry}")).unwrap(),
        single
    );
    assert_eq!(
        RequiredTopLevelGuards::from_hex(&format!("bf{entry}ff")).unwrap(),
        single
    );
}

#[test]
fn required_top_level_guards_rejects_duplicate_keys() {
    let key = key_hex(1);
    for hex in [
        format!("a2{key}01{key}02"),
        format!("a2{key}f6{key}f6"),
        format!("bf{key}f6{key}02ff"),
    ] {
        let err = decode_err(&hex).to_string();
        assert!(err.contains("Duplicate key"));
        assert!(err.contains(&key));
    }
}

#[test]
fn required_top_level_guards_key_and_script_credentials_are_distinct() {
    let hex = format!("a2{}f6{}01", key_hex(1), script_hex(1));
    let value = RequiredTopLevelGuards::from_hex(&hex).unwrap();
    assert_eq!(value.len(), 2);
    assert_eq!(value.to_hex(), hex);
}

#[test]
fn required_top_level_guards_rejects_invalid_cbor() {
    let key = key_hex(1);
    // Not a map.
    assert!(RequiredTopLevelGuards::from_hex(&format!("82{key}01")).is_err());
    // Fewer entries than declared.
    assert!(RequiredTopLevelGuards::from_hex(&format!("a2{key}01")).is_err());
    // Break inside a definite map.
    assert!(RequiredTopLevelGuards::from_hex(&format!("a2{key}01ff")).is_err());
    assert!(RequiredTopLevelGuards::from_hex("a1ff").is_err());
    // Key is not a credential.
    assert!(RequiredTopLevelGuards::from_hex("a10101").is_err());
    assert!(
        RequiredTopLevelGuards::from_hex(&format!("a1581c{}01", hex::encode([1; 28]))).is_err()
    );
    assert!(
        RequiredTopLevelGuards::from_hex(&format!("a18202581c{}01", hex::encode([1; 28]))).is_err()
    );
    // Value is missing.
    assert!(RequiredTopLevelGuards::from_hex(&format!("a1{key}")).is_err());
    // Special value other than null.
    for special in ["f4", "f5", "f7", "ff"] {
        let err = decode_err(&format!("a1{key}{special}")).to_string();
        assert!(err.contains("Expected null"));
    }
    // Value is not plutus data.
    assert!(RequiredTopLevelGuards::from_hex(&format!("a1{key}6161")).is_err());
}
