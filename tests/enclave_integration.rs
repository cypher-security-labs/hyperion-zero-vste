#![no_std]
#![forbid(unsafe_code)]

use core::hint::black_box;
use cypher_hyperion_vste::manifest::EnclaveManifest;

#[test]
fn test_hyperion_zero_enclave_pipeline() {
    const N: usize = 4;

    // 1. Initialize matrix and entropy vector strictly on the stack
    let base_matrix = black_box([[2.0f32; N]; N]);
    let entropy_vector = black_box([1.5f32; N]);

    // 2. Initialize an empty immutable Enclave Manifest on the stack
    let mut manifest = EnclaveManifest::<N>::empty();
    assert!(!manifest.is_sealed());

    // 3. Seal the enclave manifest using SHA-256 state sealing
    manifest.seal(&base_matrix, &entropy_vector);
    assert!(manifest.is_sealed());

    // 4. Perform live runtime integrity verification check
    let is_valid = manifest.verify(black_box(&base_matrix), black_box(&entropy_vector));
    assert!(is_valid);

    // 5. Verify that tampering is detected
    let mut tampered_matrix = base_matrix;
    tampered_matrix[0][0] += 0.0001;
    let is_tampered_valid =
        manifest.verify(black_box(&tampered_matrix), black_box(&entropy_vector));
    assert!(!is_tampered_valid);
}
