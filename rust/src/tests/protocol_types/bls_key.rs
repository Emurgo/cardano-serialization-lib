use crate::*;
use std::collections::HashSet;

fn bls_key(pubkey: u8, proof: u8) -> BlsKey {
    BlsKey::new(vec![pubkey; 192], vec![proof; 96]).unwrap()
}

fn json(pubkey_len: usize, proof_len: usize) -> String {
    serde_json::json!({
        "bls_pubkey": vec![1; pubkey_len],
        "bls_possession_proof": vec![2; proof_len],
    })
    .to_string()
}

#[test]
fn bls_key_new_and_getters() {
    assert_eq!(BlsKey::PUBKEY_LEN, 192);
    assert_eq!(BlsKey::PROOF_LEN, 96);
    let key = bls_key(1, 2);
    assert_eq!(key.bls_pubkey(), vec![1; 192]);
    assert_eq!(key.bls_possession_proof(), vec![2; 96]);
}

fn len_err(field: &str, found: usize, expected: usize) -> String {
    format!(
        "Deserialization failed in {field} because: Out of range: {found} - must be in range {expected} - {expected}"
    )
}

#[test]
fn bls_key_rejects_wrong_lengths() {
    for len in [0, 96, 191, 193] {
        let err = BlsKey::new(vec![1; len], vec![2; 96]).unwrap_err();
        assert_eq!(
            err.as_string().unwrap(),
            len_err("BlsKey.bls_pubkey", len, 192)
        );
    }
    for len in [0, 95, 97, 192] {
        let err = BlsKey::new(vec![1; 192], vec![2; len]).unwrap_err();
        assert_eq!(
            err.as_string().unwrap(),
            len_err("BlsKey.bls_possession_proof", len, 96)
        );
    }
}

#[test]
fn bls_key_clone_eq_ord_and_hash() {
    let key = bls_key(1, 2);
    assert_eq!(key.clone(), key);
    assert_eq!(key, bls_key(1, 2));
    assert_ne!(key, bls_key(2, 2));
    assert_ne!(key, bls_key(1, 3));
    assert!(key < bls_key(1, 3));
    assert!(key < bls_key(2, 0));

    let set: HashSet<BlsKey> = vec![key.clone(), bls_key(1, 2), bls_key(1, 3)]
        .into_iter()
        .collect();
    assert_eq!(set.len(), 2);
    assert!(set.contains(&key));
}

#[test]
fn bls_key_json_round_trip() {
    let key = bls_key(1, 2);
    let encoded = key.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(value["bls_pubkey"], serde_json::json!(vec![1; 192]));
    assert_eq!(
        value["bls_possession_proof"],
        serde_json::json!(vec![2; 96])
    );
    assert_eq!(BlsKey::from_json(&encoded).unwrap(), key);
    assert_eq!(BlsKey::from_json(&json(192, 96)).unwrap(), key);
}

#[test]
fn bls_key_json_rejects_wrong_lengths() {
    for len in [0, 191, 193] {
        let err = BlsKey::from_json(&json(len, 96)).unwrap_err();
        assert!(err
            .as_string()
            .unwrap()
            .contains(&len_err("bls_pubkey", len, 192)));
    }
    for len in [0, 95, 97] {
        let err = BlsKey::from_json(&json(192, len)).unwrap_err();
        assert!(err
            .as_string()
            .unwrap()
            .contains(&len_err("bls_possession_proof", len, 96)));
    }
}

#[test]
fn bls_key_rejects_invalid_json() {
    let pubkey = vec![1; 192];
    let proof = vec![2; 96];
    let invalid = [
        // Missing bls_pubkey.
        serde_json::json!({ "bls_possession_proof": proof }),
        // Missing bls_possession_proof.
        serde_json::json!({ "bls_pubkey": pubkey }),
        // bls_pubkey is not an array.
        serde_json::json!({ "bls_pubkey": "01", "bls_possession_proof": proof }),
        // bls_possession_proof value is not a byte.
        serde_json::json!({ "bls_pubkey": pubkey, "bls_possession_proof": vec![256; 96] }),
    ];
    for value in invalid {
        assert!(BlsKey::from_json(&value.to_string()).is_err());
    }
    assert!(BlsKey::from_json("{").is_err());
}
