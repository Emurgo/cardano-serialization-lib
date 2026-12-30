use crate::*;

#[test]
fn leios_signature_from_bytes_and_to_bytes() {
    let bytes = vec![1; 48];
    let signature = LeiosSignature::from_bytes(bytes.clone()).unwrap();
    assert_eq!(LeiosSignature::BYTE_COUNT, 48);
    assert_eq!(signature.to_bytes(), bytes);
}

#[test]
fn leios_signature_rejects_wrong_length() {
    for len in [0, 47, 49] {
        assert!(LeiosSignature::from_bytes(vec![1; len]).is_err());
    }
}

#[test]
fn leios_signature_clone_and_eq() {
    let signature = LeiosSignature::from_bytes(vec![1; 48]).unwrap();
    assert_eq!(signature.clone(), signature);
    assert_eq!(signature, LeiosSignature::from_bytes(vec![1; 48]).unwrap());
    assert_ne!(signature, LeiosSignature::from_bytes(vec![2; 48]).unwrap());
}

#[test]
fn leios_signature_json_round_trip() {
    let signature = LeiosSignature::from_bytes(vec![1; 48]).unwrap();
    let json = serde_json::to_string(&signature).unwrap();
    assert_eq!(json, format!("\"{}\"", "01".repeat(48)));
    assert_eq!(
        serde_json::from_str::<LeiosSignature>(&json).unwrap(),
        signature
    );
}

#[test]
fn leios_signature_rejects_invalid_json() {
    let short = format!("\"{}\"", "01".repeat(47));
    assert!(serde_json::from_str::<LeiosSignature>(&short).is_err());
    assert!(serde_json::from_str::<LeiosSignature>("\"zz\"").is_err());
    let long = format!("\"{}\"", "01".repeat(49));
    assert!(serde_json::from_str::<LeiosSignature>(&long).is_err());
    // Not a string.
    assert!(serde_json::from_str::<LeiosSignature>("1").is_err());
    assert!(serde_json::from_str::<LeiosSignature>("null").is_err());
    let array = serde_json::to_string(&vec![1u8; 48]).unwrap();
    assert!(serde_json::from_str::<LeiosSignature>(&array).is_err());
}
