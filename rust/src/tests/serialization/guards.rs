use crate::*;

fn key_hash(i: u8) -> Ed25519KeyHash {
    Ed25519KeyHash::from([i; 28])
}

fn key_cred(i: u8) -> Credential {
    Credential::from_keyhash(&key_hash(i))
}

fn script_cred(i: u8) -> Credential {
    Credential::from_scripthash(&ScriptHash::from([i; 28]))
}

fn key_hex(i: u8) -> String {
    format!("581c{}", hex::encode([i; 28]))
}

fn cred_key_hex(i: u8) -> String {
    format!("8200{}", key_hex(i))
}

fn cred_script_hex(i: u8) -> String {
    format!("8201581c{}", hex::encode([i; 28]))
}

fn key_hashes(ids: &[u8]) -> Ed25519KeyHashes {
    Ed25519KeyHashes::from_vec(ids.iter().copied().map(key_hash).collect())
}

fn credentials(creds: Vec<Credential>) -> Credentials {
    Credentials::from_vec(creds)
}

fn empty_body() -> TransactionBody {
    TransactionBody::new_tx_body(
        &TransactionInputs::new(),
        &TransactionOutputs::new(),
        &Coin::from(1u64),
    )
}

fn append_body_key(body_hex: &str, key: u8, value_hex: &str) -> String {
    let mut bytes = hex::decode(body_hex).unwrap();
    let header = bytes[0];
    assert!(
        (0xa0..=0xb7).contains(&header),
        "test helper needs a short CBOR map"
    );
    bytes[0] = header + 1;
    bytes.push(key);
    bytes.extend(hex::decode(value_hex).unwrap());
    hex::encode(bytes)
}

#[test]
fn guards_key_hashes_cbor_round_trip() {
    let hashes = key_hashes(&[1]);
    let guards = Guards::new_key_hashes(&hashes);
    let hex = format!("d9010281{}", key_hex(1));
    assert_eq!(guards.to_hex(), hex);
    assert_eq!(Guards::from_hex(&hex).unwrap(), guards);
    assert_eq!(Guards::from_bytes(guards.to_bytes()).unwrap(), guards);
}

#[test]
fn guards_credentials_cbor_round_trip() {
    let guards = Guards::new_credentials(&credentials(vec![key_cred(2), script_cred(3)]));
    let hex = format!("d9010282{}{}", cred_key_hex(2), cred_script_hex(3));
    assert_eq!(guards.to_hex(), hex);
    assert_eq!(Guards::from_hex(&hex).unwrap(), guards);
}

#[test]
fn guards_decode_conway_untagged_key_hashes() {
    let hex = format!("81{}", key_hex(4));
    let guards = Guards::from_hex(&hex).unwrap();
    assert_eq!(guards.key_hashes(), Some(key_hashes(&[4])));
    assert_eq!(guards.credentials(), None);
}

#[test]
fn guards_decode_untagged_credentials() {
    let hex = format!("81{}", cred_script_hex(5));
    let guards = Guards::from_hex(&hex).unwrap();
    assert_eq!(
        guards.credentials(),
        Some(credentials(vec![script_cred(5)]))
    );
    assert_eq!(guards.key_hashes(), None);
}

#[test]
fn guards_empty_cbor_and_json_decode() {
    let empty_keys = Guards::from_hex("d9010280").unwrap();
    assert!(empty_keys.is_none_or_empty());
    assert_eq!(empty_keys.key_hashes(), Some(Ed25519KeyHashes::new()));

    let empty_untagged = Guards::from_hex("80").unwrap();
    assert!(empty_untagged.is_none_or_empty());

    assert_eq!(
        Guards::from_json(r#"{"KeyHashes":[]}"#).unwrap(),
        Guards::new_key_hashes(&Ed25519KeyHashes::new())
    );
    assert_eq!(
        Guards::from_json(r#"{"Credentials":[]}"#).unwrap(),
        Guards::new_credentials(&Credentials::new())
    );
}

#[test]
fn transaction_body_conway_required_signers_decode_as_guards() {
    let mut body = empty_body();
    let hashes = key_hashes(&[6]);
    body.set_required_signers(&hashes);
    let hex = body.to_hex();
    let decoded = TransactionBody::from_hex(&hex).unwrap();
    assert_eq!(decoded.required_signers(), Some(hashes));
    assert_eq!(decoded.guards().unwrap().credentials(), None);
    assert_eq!(decoded.to_hex(), hex);
}

#[test]
fn transaction_body_credential_guards_cbor_and_json_round_trip() {
    let mut body = empty_body();
    let guards = Guards::new_credentials(&credentials(vec![key_cred(7), script_cred(8)]));
    body.set_guards(&guards);
    let hex = body.to_hex();
    let decoded = TransactionBody::from_hex(&hex).unwrap();
    assert_eq!(decoded.guards(), Some(guards.clone()));
    assert_eq!(decoded.required_signers(), None);
    assert_eq!(decoded, body);

    let json = body.to_json().unwrap();
    assert!(json.contains("\"guards\""));
    assert!(!json.contains("\"required_signers\""));
    assert_eq!(TransactionBody::from_json(&json).unwrap(), body);
}

#[test]
fn transaction_body_omits_empty_guards_on_encode() {
    let conway_hex = empty_body().to_hex();
    let mut body = empty_body();
    body.set_guards(&Guards::new_key_hashes(&Ed25519KeyHashes::new()));
    assert_eq!(body.to_hex(), conway_hex);

    let mut cred_body = empty_body();
    cred_body.set_guards(&Guards::new_credentials(&Credentials::new()));
    assert_eq!(cred_body.to_hex(), conway_hex);
}

#[test]
fn transaction_body_decodes_empty_guards_and_omits_on_reencode() {
    let base = empty_body().to_hex();
    let hex = append_body_key(&base, 14, "d9010280");
    let decoded = TransactionBody::from_hex(&hex).unwrap();
    assert_eq!(
        decoded.guards(),
        Some(Guards::new_key_hashes(&Ed25519KeyHashes::new()))
    );
    assert_eq!(decoded.to_hex(), base);
}

#[test]
fn transaction_body_json_uses_guards_field() {
    let mut body = empty_body();
    body.set_required_signers(&key_hashes(&[9]));
    let json = body.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(value.get("guards").is_some());
    assert!(value.get("required_signers").is_none());
    assert_eq!(TransactionBody::from_json(&json).unwrap(), body);
}
