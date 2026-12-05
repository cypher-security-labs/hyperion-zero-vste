#![forbid(unsafe_code)]
use crate::crypto_integrity::CryptoIntegrityEngine;

pub struct EnclaveManifest<const N: usize> {
    secure_signature: [u8; 32],
    is_sealed: bool,
}

impl<const N: usize> EnclaveManifest<N> {
    /// Generates an empty, zero-allocation enclave manifest.
    pub const fn empty() -> Self {
        Self {
            secure_signature: [0u8; 32],
            is_sealed: false,
        }
    }

    /// Seals the enclave state by computing a cryptographic digest of the matrix and vector.
    pub fn seal(&mut self, base_matrix: &[[f32; N]; N], entropy_vector: &[f32; N]) {
        self.secure_signature = CryptoIntegrityEngine::compute_digest(base_matrix, entropy_vector);
        self.is_sealed = true;
    }

    /// Verifies the provided enclave state against the sealed signature.
    /// Returns true if the state is valid and matches the signature.
    /// Implements a simple constant-time comparison to prevent timing side-channels.
    pub fn verify(&self, base_matrix: &[[f32; N]; N], entropy_vector: &[f32; N]) -> bool {
        if !self.is_sealed {
            return false;
        }

        let current_digest = CryptoIntegrityEngine::compute_digest(base_matrix, entropy_vector);

        // Constant-time byte comparison
        let mut accumulation = 0u8;
        for (a, b) in self.secure_signature.iter().zip(current_digest.iter()) {
            accumulation |= a ^ b;
        }

        accumulation == 0
    }

    /// Returns the sealing status of the manifest.
    pub fn is_sealed(&self) -> bool {
        self.is_sealed
    }
}
