use crate::*;

#[test]
fn peras_certificate_new_and_getter() {
    let certificate = PerasCertificate::new(vec![1, 2, 3]);
    assert_eq!(certificate.bytes(), vec![1, 2, 3]);
    assert!(PerasCertificate::new(vec![]).bytes().is_empty());
}

#[test]
fn peras_certificate_clone_and_eq() {
    let certificate = PerasCertificate::new(vec![1, 2, 3]);
    assert_eq!(certificate.clone(), certificate);
    assert_eq!(certificate, PerasCertificate::new(vec![1, 2, 3]));
    assert_ne!(certificate, PerasCertificate::new(vec![1, 2, 4]));
}

#[test]
fn peras_certificate_json_round_trip() {
    let certificate = PerasCertificate::new(vec![1, 2, 3]);
    let json = certificate.to_json().unwrap();
    assert_eq!(json, "\"010203\"");
    assert_eq!(PerasCertificate::from_json(&json).unwrap(), certificate);

    let empty = PerasCertificate::new(vec![]);
    let json = empty.to_json().unwrap();
    assert_eq!(json, "\"\"");
    assert_eq!(PerasCertificate::from_json(&json).unwrap(), empty);
}

#[test]
fn peras_certificate_rejects_invalid_json() {
    // Not hex.
    assert!(PerasCertificate::from_json("\"zz\"").is_err());
    // Odd number of hex digits.
    assert!(PerasCertificate::from_json("\"010\"").is_err());
    // Not a string.
    assert!(PerasCertificate::from_json("[1,2,3]").is_err());
    assert!(PerasCertificate::from_json("1").is_err());
}
