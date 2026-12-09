use crate::secret_value::ManagedSecretValue;

// winrust-terminal: the Tink/HPKE envelope encryption is cut. It only encrypted secrets to the
// public key of Warp's server, and this build never talks to that server. The API stays so the
// callers (and the wasm crate) are unchanged; every operation that would encrypt now fails.

/// Kept for callers; there is nothing to initialize without the Tink registry.
pub fn init() {}

#[derive(thiserror::Error, Debug)]
pub enum EnvelopeError {
    #[error("invalid public key")]
    InvalidPublicKey(#[source] anyhow::Error),
    #[error("secret envelope encryption is not available in WinRust Terminal")]
    Unsupported,
    #[error("failed to marshal secret value")]
    MarshalSecretValue(#[source] serde_json::Error),
}

/// The client-side (public) key secrets were encrypted with before uploading to the server.
pub struct UploadKey {
    _private: (),
}

impl UploadKey {
    pub fn import_public_keyset(_public_key: &str) -> Result<Self, EnvelopeError> {
        Err(EnvelopeError::Unsupported)
    }

    /// Encrypt a secret value for uploading to the server.
    pub fn encrypt_secret(
        &self,
        _actor_uid: &str,
        _secret_name: &str,
        _secret: &ManagedSecretValue,
    ) -> Result<String, EnvelopeError> {
        Err(EnvelopeError::Unsupported)
    }

    /// Seal an arbitrary `plaintext` under caller-provided `context_info` bytes.
    pub fn seal_with_context(
        &self,
        _context_info: &[u8],
        _plaintext: &[u8],
    ) -> Result<String, EnvelopeError> {
        Err(EnvelopeError::Unsupported)
    }
}
