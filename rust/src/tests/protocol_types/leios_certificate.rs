use crate::*;

fn signature(byte: u8) -> LeiosSignature {
    LeiosSignature::from_bytes(vec![byte; 48]).unwrap()
}

#[test]
fn leios_certificate_new_and_getters() {
    let certificate = LeiosCertificate::new(vec![0xff, 0x01], &signature(1)).unwrap();
    assert_eq!(certificate.signers(), vec![0xff, 0x01]);
    assert_eq!(certificate.signature(), signature(1));
}

#[test]
fn leios_certificate_signers_length_bounds() {
    let sig = signature(1);
    assert!(LeiosCertificate::new(vec![], &sig)
        .unwrap()
        .signers()
        .is_empty());
    assert_eq!(
        LeiosCertificate::new(vec![0; 8192], &sig)
            .unwrap()
            .signers()
            .len(),
        8192
    );
    let err = LeiosCertificate::new(vec![0; 8193], &sig).unwrap_err();
    assert!(err.as_string().unwrap().contains("8193"));
}

#[test]
fn leios_certificate_clone_and_eq() {
    let certificate = LeiosCertificate::new(vec![1], &signature(1)).unwrap();
    assert_eq!(certificate.clone(), certificate);
    assert_eq!(
        certificate,
        LeiosCertificate::new(vec![1], &signature(1)).unwrap()
    );
    assert_ne!(
        certificate,
        LeiosCertificate::new(vec![2], &signature(1)).unwrap()
    );
    assert_ne!(
        certificate,
        LeiosCertificate::new(vec![1], &signature(2)).unwrap()
    );
}

#[test]
fn leios_certificate_json_round_trip() {
    let certificate = LeiosCertificate::new(vec![1, 2], &signature(1)).unwrap();
    let json = certificate.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["signers"], serde_json::json!([1, 2]));
    assert_eq!(value["signature"], "01".repeat(48));
    assert_eq!(LeiosCertificate::from_json(&json).unwrap(), certificate);
}

#[test]
fn leios_certificate_json_signers_length_bounds() {
    let sig = "01".repeat(48);
    let json =
        |len: usize| serde_json::json!({ "signers": vec![2; len], "signature": sig }).to_string();

    assert_eq!(
        LeiosCertificate::from_json(&json(8192)).unwrap(),
        LeiosCertificate::new(vec![2; 8192], &signature(1)).unwrap()
    );
    let err = LeiosCertificate::from_json(&json(8193)).unwrap_err();
    assert!(err.as_string().unwrap().contains("8193"));
}

#[test]
fn leios_certificate_rejects_invalid_json() {
    let sig = "01".repeat(48);
    let invalid = [
        // Missing signers.
        serde_json::json!({ "signature": sig }),
        // Missing signature.
        serde_json::json!({ "signers": [1] }),
        // Signers is not an array.
        serde_json::json!({ "signers": "01", "signature": sig }),
        // Signers value is not a byte.
        serde_json::json!({ "signers": [256], "signature": sig }),
        // Signature shorter than 48 bytes.
        serde_json::json!({ "signers": [1], "signature": "01" }),
    ];
    for value in invalid {
        assert!(LeiosCertificate::from_json(&value.to_string()).is_err());
    }
    assert!(LeiosCertificate::from_json("{").is_err());
}
