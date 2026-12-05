#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};

pub struct CryptoIntegrityEngine;

impl CryptoIntegrityEngine {
    /// Computes zero-allocation SHA-256 cryptographic integrity digest.
    /// Operates strictly on the stack and is #![no_std] compatible.
    pub fn compute_digest<const N: usize>(
        enclave_matrix: &[[f32; N]; N],
        state_vector: &[f32; N],
    ) -> [u8; 32] {
        let mut hasher = Sha256::new();

        // Feed matrix into hasher row by row (deterministic Little-Endian)
        for row in enclave_matrix.iter() {
            for val in row.iter() {
                hasher.update(val.to_le_bytes());
            }
        }

        // Feed state vector into hasher
        for val in state_vector.iter() {
            hasher.update(val.to_le_bytes());
        }

        let result = hasher.finalize();
        let mut digest = [0u8; 32];
        digest.copy_from_slice(&result);
        digest
    }
}
