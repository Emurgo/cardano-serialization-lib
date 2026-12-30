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

fn key_hashes(ids: &[u8]) -> Ed25519KeyHashes {
    Ed25519KeyHashes::from_vec(ids.iter().copied().map(key_hash).collect())
}

fn credentials(creds: Vec<Credential>) -> Credentials {
    Credentials::from_vec(creds)
}

#[test]
fn guards_new_key_hashes_and_credentials() {
    let hashes = key_hashes(&[1, 2]);
    let key_guards = Guards::new_key_hashes(&hashes);
    assert_eq!(key_guards.key_hashes(), Some(hashes.clone()));
    assert_eq!(key_guards.credentials(), None);

    let creds = credentials(vec![key_cred(3), script_cred(4)]);
    let cred_guards = Guards::new_credentials(&creds);
    assert_eq!(cred_guards.credentials(), Some(creds.clone()));
    assert_eq!(cred_guards.key_hashes(), None);
}

#[test]
fn guards_none_or_empty() {
    assert!(Guards::new_key_hashes(&Ed25519KeyHashes::new()).is_none_or_empty());
    assert!(Guards::new_credentials(&Credentials::new()).is_none_or_empty());
    assert!(!Guards::new_key_hashes(&key_hashes(&[1])).is_none_or_empty());
    assert!(!Guards::new_credentials(&credentials(vec![script_cred(1)])).is_none_or_empty());
}

#[test]
fn guards_clone_and_eq() {
    let value = Guards::new_key_hashes(&key_hashes(&[1]));
    assert_eq!(value.clone(), value);
    assert_ne!(
        value,
        Guards::new_credentials(&credentials(vec![key_cred(1)]))
    );
}

#[test]
fn guards_json_round_trip() {
    let key_guards = Guards::new_key_hashes(&key_hashes(&[5]));
    let key_json = key_guards.to_json().unwrap();
    assert!(key_json.contains("KeyHashes"));
    assert_eq!(Guards::from_json(&key_json).unwrap(), key_guards);

    let cred_guards = Guards::new_credentials(&credentials(vec![key_cred(6), script_cred(7)]));
    let cred_json = cred_guards.to_json().unwrap();
    assert!(cred_json.contains("Credentials"));
    assert_eq!(Guards::from_json(&cred_json).unwrap(), cred_guards);
}

#[test]
fn guards_json_empty_round_trip() {
    let empty_keys = Guards::new_key_hashes(&Ed25519KeyHashes::new());
    assert_eq!(
        Guards::from_json(&empty_keys.to_json().unwrap()).unwrap(),
        empty_keys
    );

    let empty_creds = Guards::new_credentials(&Credentials::new());
    assert_eq!(
        Guards::from_json(&empty_creds.to_json().unwrap()).unwrap(),
        empty_creds
    );
}

#[test]
fn transaction_body_required_signers_helpers_use_key_hash_arm() {
    let mut body = TransactionBody::new_tx_body(
        &TransactionInputs::new(),
        &TransactionOutputs::new(),
        &Coin::from(1u64),
    );
    assert_eq!(body.required_signers(), None);
    assert_eq!(body.guards(), None);

    let hashes = key_hashes(&[8]);
    body.set_required_signers(&hashes);
    assert_eq!(body.required_signers(), Some(hashes.clone()));
    assert_eq!(body.guards(), Some(Guards::new_key_hashes(&hashes)));

    let creds = credentials(vec![script_cred(9)]);
    let guards = Guards::new_credentials(&creds);
    body.set_guards(&guards);
    assert_eq!(body.guards(), Some(guards));
    assert_eq!(body.required_signers(), None);
}
