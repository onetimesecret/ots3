//! Cryptography module for encryption and privacy
//!
//! This module provides encryption at rest using ChaCha20-Poly1305
//! and key derivation using Argon2.

use crate::{Error, Result};
use chacha20poly1305::{
    aead::{Aead, KeyInit, OsRng},
    ChaCha20Poly1305, Nonce,
};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

/// Size of encryption keys in bytes
const KEY_SIZE: usize = 32;

/// Size of nonces in bytes
const NONCE_SIZE: usize = 12;

/// Encrypted data with nonce
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedData {
    pub ciphertext: Vec<u8>,
    pub nonce: [u8; NONCE_SIZE],
}

/// Encryption key (automatically zeroized on drop)
#[derive(Zeroize)]
#[zeroize(drop)]
pub struct EncryptionKey([u8; KEY_SIZE]);

impl EncryptionKey {
    /// Generate a new random encryption key
    pub fn generate() -> Result<Self> {
        let mut key = [0u8; KEY_SIZE];
        OsRng.fill_bytes(&mut key);
        Ok(Self(key))
    }

    /// Derive a key from a password using Argon2
    pub fn from_password(password: &str, salt: &[u8]) -> Result<Self> {
        use argon2::{
            password_hash::{PasswordHasher, SaltString},
            Argon2,
        };

        let salt_string = SaltString::encode_b64(salt)
            .map_err(|e| anyhow::anyhow!("Failed to encode salt: {}", e))?;

        let argon2 = Argon2::default();
        let hash = argon2
            .hash_password(password.as_bytes(), &salt_string)
            .map_err(|e| anyhow::anyhow!("Password hashing failed: {}", e))?;

        let hash_bytes = hash.hash.ok_or_else(|| anyhow::anyhow!("No hash output"))?;

        let mut key = [0u8; KEY_SIZE];
        key.copy_from_slice(&hash_bytes.as_bytes()[..KEY_SIZE]);

        Ok(Self(key))
    }

    /// Get the key as a byte slice
    fn as_bytes(&self) -> &[u8; KEY_SIZE] {
        &self.0
    }
}

/// Cryptographic engine for encryption/decryption
pub struct CryptoEngine {
    key: EncryptionKey,
}

impl CryptoEngine {
    /// Create a new crypto engine with a generated key
    pub fn new() -> Result<Self> {
        Ok(Self {
            key: EncryptionKey::generate()?,
        })
    }

    /// Create a crypto engine from a password
    pub fn from_password(password: &str) -> Result<Self> {
        // Generate a random salt (in production, this should be stored)
        let mut salt = [0u8; 16];
        OsRng.fill_bytes(&mut salt);

        Ok(Self {
            key: EncryptionKey::from_password(password, &salt)?,
        })
    }

    /// Encrypt data
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<EncryptedData> {
        let cipher = ChaCha20Poly1305::new(self.key.as_bytes().into());

        // Generate random nonce
        let mut nonce_bytes = [0u8; NONCE_SIZE];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| anyhow::anyhow!("Encryption failed: {}", e))?;

        Ok(EncryptedData {
            ciphertext,
            nonce: nonce_bytes,
        })
    }

    /// Decrypt data
    pub fn decrypt(&self, encrypted: &EncryptedData) -> Result<Vec<u8>> {
        let cipher = ChaCha20Poly1305::new(self.key.as_bytes().into());
        let nonce = Nonce::from_slice(&encrypted.nonce);

        let plaintext = cipher
            .decrypt(nonce, encrypted.ciphertext.as_ref())
            .map_err(|e| anyhow::anyhow!("Decryption failed: {}", e))?;

        Ok(plaintext)
    }

    /// Encrypt a string
    pub fn encrypt_string(&self, plaintext: &str) -> Result<EncryptedData> {
        self.encrypt(plaintext.as_bytes())
    }

    /// Decrypt to a string
    pub fn decrypt_string(&self, encrypted: &EncryptedData) -> Result<String> {
        let plaintext = self.decrypt(encrypted)?;
        String::from_utf8(plaintext).map_err(|e| anyhow::anyhow!("Invalid UTF-8: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt() {
        let engine = CryptoEngine::new().unwrap();
        let plaintext = b"Hello, World!";

        let encrypted = engine.encrypt(plaintext).unwrap();
        let decrypted = engine.decrypt(&encrypted).unwrap();

        assert_eq!(plaintext, decrypted.as_slice());
    }

    #[test]
    fn test_encrypt_decrypt_string() {
        let engine = CryptoEngine::new().unwrap();
        let plaintext = "Sensitive information";

        let encrypted = engine.encrypt_string(plaintext).unwrap();
        let decrypted = engine.decrypt_string(&encrypted).unwrap();

        assert_eq!(plaintext, decrypted);
    }

    #[test]
    fn test_password_based_encryption() {
        let password = "super_secret_password";
        let engine = CryptoEngine::from_password(password).unwrap();

        let plaintext = "Top secret data";
        let encrypted = engine.encrypt_string(plaintext).unwrap();
        let decrypted = engine.decrypt_string(&encrypted).unwrap();

        assert_eq!(plaintext, decrypted);
    }
}
