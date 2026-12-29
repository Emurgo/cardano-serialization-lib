use crate::*;

fn vrf_cert() -> VRFCert {
    VRFCert::new(vec![1; 64], vec![2; 80]).unwrap()
}

// CBOR byte string of `len` copies of `byte`.
fn bytes_hex(byte: u8, len: usize) -> String {
    let mut serializer = Serializer::new_vec();
    serializer.write_bytes(vec![byte; len]).unwrap();
    hex::encode(serializer.finalize())
}

fn output_hex() -> String {
    format!("5840{}", "01".repeat(64))
}

fn proof_hex() -> String {
    format!("5850{}", "02".repeat(80))
}

fn decode_err(hex_str: &str) -> String {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    VRFCert::deserialize(&mut raw).unwrap_err().to_string()
}

fn len_err(field: &'static str, found: usize, expected: u64) -> String {
    DeserializeError::new(
        "VRFCert",
        DeserializeFailure::CBOR(cbor_event::Error::WrongLen(
            expected,
            cbor_event::Len::Len(found as u64),
            field,
        )),
    )
    .to_string()
}

#[test]
fn vrf_cert_cbor_round_trip() {
    let cert = vrf_cert();
    let hex = format!("82{}{}", output_hex(), proof_hex());
    assert_eq!(cert.to_hex(), hex);
    assert_eq!(VRFCert::from_bytes(cert.to_bytes()).unwrap(), cert);
    assert_eq!(VRFCert::from_hex(&hex).unwrap(), cert);
}

#[test]
fn vrf_cert_rejects_wrong_output_length() {
    for len in [0, 32, 63, 65, 80] {
        let err = decode_err(&format!("82{}{}", bytes_hex(1, len), proof_hex()));
        assert_eq!(err, len_err("output length", len, 64));
    }
}

#[test]
fn vrf_cert_rejects_wrong_proof_length() {
    for len in [0, 64, 79, 81] {
        let err = decode_err(&format!("82{}{}", output_hex(), bytes_hex(2, len)));
        assert_eq!(err, len_err("proof length", len, 80));
    }
}

#[test]
fn vrf_cert_indefinite_encodings() {
    let chunk = bytes_hex(1, 32);
    let proof = proof_hex();
    assert_eq!(
        VRFCert::from_hex(&format!("9f{}{proof}ff", output_hex())).unwrap(),
        vrf_cert()
    );
    assert_eq!(
        VRFCert::from_hex(&format!("825f{chunk}{chunk}ff{proof}")).unwrap(),
        vrf_cert()
    );
    let expected = len_err("output length", 32, 64);
    assert_eq!(decode_err(&format!("9f{chunk}{proof}ff")), expected);
    assert_eq!(decode_err(&format!("825f{chunk}ff{proof}")), expected);
}
