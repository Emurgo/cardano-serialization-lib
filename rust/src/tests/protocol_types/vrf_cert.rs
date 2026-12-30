use crate::*;

#[test]
fn vrf_cert_new_and_getters() {
    assert_eq!(VRFCert::OUTPUT_LEN, 64);
    assert_eq!(VRFCert::PROOF_LEN, 80);
    let cert = VRFCert::new(vec![1; 64], vec![2; 80]).unwrap();
    assert_eq!(cert.output(), vec![1; 64]);
    assert_eq!(cert.proof(), vec![2; 80]);
}

#[test]
fn vrf_cert_rejects_wrong_output_length() {
    for len in [0, 32, 63, 65, 80] {
        let err = VRFCert::new(vec![1; len], vec![2; 80]).unwrap_err();
        assert_eq!(
            err.as_string().unwrap(),
            format!("output len must be 64 - found {len}")
        );
    }
}

#[test]
fn vrf_cert_rejects_wrong_proof_length() {
    for len in [0, 64, 79, 81] {
        let err = VRFCert::new(vec![1; 64], vec![2; len]).unwrap_err();
        assert_eq!(
            err.as_string().unwrap(),
            format!("proof len must be 80 - found {len}")
        );
    }
}
