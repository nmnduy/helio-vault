use aes_gcm::{
    aead::{Aead, NewAead},
    Aes256Gcm,
};
use rand::rngs::OsRng;
use aes_gcm::aead::generic_array::GenericArray;
use anyhow::{Context, Result};
use argon2::{
    password_hash::{rand_core::RngCore, PasswordHasher, SaltString},
    Argon2,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use solana_sdk::signature::{Keypair, Signer};
use std::fs;
use std::path::{Path, PathBuf};

/// Default directory for storing encrypted wallets
const KEYSTORE_DIR: &str = ".heliovault/wallets";

/// Keystore file format containing encrypted wallet data
#[derive(Serialize, Deserialize, Debug)]
pub struct KeystoreFile {
    /// Human-readable wallet name
    pub name: String,
    /// Public key (address) - stored in plaintext for easy identification
    pub public_key: String,
    /// Timestamp of wallet creation
    pub created_at: DateTime<Utc>,
    /// Encrypted private key data
    pub crypto: CryptoData,
}

/// Cryptographic parameters and encrypted data
#[derive(Serialize, Deserialize, Debug)]
pub struct CryptoData {
    /// Cipher algorithm used (always "aes-256-gcm")
    pub cipher: String,
    /// Key derivation function used (always "argon2")
    pub kdf: String,
    /// KDF parameters (salt, iterations, etc.)
    pub kdf_params: KdfParams,
    /// Cipher parameters (nonce)
    pub cipher_params: CipherParams,
    /// The encrypted private key data (base64 encoded)
    pub ciphertext: String,
}

/// Argon2 key derivation parameters
#[derive(Serialize, Deserialize, Debug)]
pub struct KdfParams {
    /// Salt used for key derivation (base64 encoded)
    pub salt: String,
}

/// AES-GCM cipher parameters
#[derive(Serialize, Deserialize, Debug)]
pub struct CipherParams {
    /// Nonce/IV for AES-GCM (base64 encoded)
    pub nonce: String,
}

/// Manages encrypted wallet storage
pub struct Keystore {
    base_path: PathBuf,
}

impl Keystore {
    /// Create a new keystore instance with the default directory
    pub fn new() -> Result<Self> {
        let home = dirs::home_dir().context("Failed to get home directory")?;
        let base_path = home.join(KEYSTORE_DIR);

        // Create directory if it doesn't exist
        fs::create_dir_all(&base_path)
            .context("Failed to create keystore directory")?;

        Ok(Self { base_path })
    }

    /// Create a keystore with a custom base path
    pub fn with_path(path: PathBuf) -> Result<Self> {
        fs::create_dir_all(&path)
            .context("Failed to create keystore directory")?;

        Ok(Self { base_path: path })
    }

    /// Encrypt and save a keypair to disk
    ///
    /// # Arguments
    /// * `name` - Human-readable name for the wallet
    /// * `keypair` - The keypair to encrypt and store
    /// * `password` - Password used to derive encryption key
    ///
    /// # Security
    /// - Uses Argon2 for password-based key derivation
    /// - Uses AES-256-GCM for authenticated encryption
    /// - Generates cryptographically secure random salt and nonce
    pub fn save_keypair(&self, name: &str, keypair: &Keypair, password: &str) -> Result<PathBuf> {
        // Generate salt for Argon2
        let mut salt_bytes = [0u8; 32];
        OsRng.fill_bytes(&mut salt_bytes);
        let salt = SaltString::encode_b64(&salt_bytes)
            .map_err(|e| anyhow::anyhow!("Failed to encode salt: {}", e))?;

        // Derive encryption key from password using Argon2
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| anyhow::anyhow!("Password hashing failed: {}", e))?;

        // Extract the 32-byte key from the hash
        let hash = password_hash
            .hash
            .context("Failed to get hash from password")?;
        let key_bytes = hash.as_bytes();

        // Ensure we have exactly 32 bytes for AES-256
        if key_bytes.len() < 32 {
            return Err(anyhow::anyhow!("Derived key too short"));
        }
        let key: [u8; 32] = key_bytes[..32]
            .try_into()
            .context("Failed to create key array")?;

        // Initialize AES-256-GCM cipher
        let cipher = Aes256Gcm::new(&key.into());

        // Generate random nonce (96 bits for GCM)
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = GenericArray::from_slice(&nonce_bytes);

        // Encrypt the keypair bytes
        let keypair_bytes = keypair.to_bytes();
        let ciphertext = cipher
            .encrypt(nonce, keypair_bytes.as_ref())
            .map_err(|e| anyhow::anyhow!("Encryption failed: {}", e))?;

        // Create keystore file structure
        let keystore_file = KeystoreFile {
            name: name.to_string(),
            public_key: keypair.pubkey().to_string(),
            created_at: Utc::now(),
            crypto: CryptoData {
                cipher: "aes-256-gcm".to_string(),
                kdf: "argon2".to_string(),
                kdf_params: KdfParams {
                    salt: base64::encode(&salt_bytes),
                },
                cipher_params: CipherParams {
                    nonce: base64::encode(&nonce_bytes),
                },
                ciphertext: base64::encode(&ciphertext),
            },
        };

        // Save to file
        let file_path = self.base_path.join(format!("{}.json", name));
        let json = serde_json::to_string_pretty(&keystore_file)
            .context("Failed to serialize keystore")?;

        fs::write(&file_path, json)
            .context("Failed to write keystore file")?;

        Ok(file_path)
    }

    /// Load and decrypt a keypair from disk
    ///
    /// # Arguments
    /// * `name` - Name of the wallet to load
    /// * `password` - Password to decrypt the wallet
    pub fn load_keypair(&self, name: &str, password: &str) -> Result<Keypair> {
        let file_path = self.base_path.join(format!("{}.json", name));

        // Read and parse keystore file
        let json = fs::read_to_string(&file_path)
            .context("Failed to read keystore file")?;
        let keystore_file: KeystoreFile = serde_json::from_str(&json)
            .context("Failed to parse keystore file")?;

        // Decode salt and derive key
        let salt_bytes = base64::decode(&keystore_file.crypto.kdf_params.salt)
            .context("Failed to decode salt")?;
        let salt = SaltString::encode_b64(&salt_bytes)
            .map_err(|e| anyhow::anyhow!("Failed to encode salt: {}", e))?;

        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| anyhow::anyhow!("Password hashing failed: {}", e))?;

        let hash = password_hash
            .hash
            .context("Failed to get hash from password")?;
        let key_bytes = hash.as_bytes();

        if key_bytes.len() < 32 {
            return Err(anyhow::anyhow!("Derived key too short"));
        }
        let key: [u8; 32] = key_bytes[..32]
            .try_into()
            .context("Failed to create key array")?;

        // Initialize cipher
        let cipher = Aes256Gcm::new(&key.into());

        // Decode nonce and ciphertext
        let nonce_bytes = base64::decode(&keystore_file.crypto.cipher_params.nonce)
            .context("Failed to decode nonce")?;
        let nonce = GenericArray::from_slice(&nonce_bytes);

        let ciphertext = base64::decode(&keystore_file.crypto.ciphertext)
            .context("Failed to decode ciphertext")?;

        // Decrypt
        let plaintext = cipher
            .decrypt(nonce, ciphertext.as_ref())
            .map_err(|_| anyhow::anyhow!("Decryption failed - wrong password?"))?;

        // Reconstruct keypair
        if plaintext.len() != 64 {
            return Err(anyhow::anyhow!("Invalid keypair data length"));
        }

        let keypair = Keypair::from_bytes(&plaintext)
            .map_err(|e| anyhow::anyhow!("Failed to reconstruct keypair: {}", e))?;

        Ok(keypair)
    }

    /// List all saved wallet names
    pub fn list_wallets(&self) -> Result<Vec<String>> {
        let mut wallets = Vec::new();

        if !self.base_path.exists() {
            return Ok(wallets);
        }

        for entry in fs::read_dir(&self.base_path)
            .context("Failed to read keystore directory")?
        {
            let entry = entry.context("Failed to read directory entry")?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                    wallets.push(name.to_string());
                }
            }
        }

        Ok(wallets)
    }

    /// Get metadata for a wallet without decrypting it
    pub fn get_wallet_info(&self, name: &str) -> Result<KeystoreFile> {
        let file_path = self.base_path.join(format!("{}.json", name));
        let json = fs::read_to_string(&file_path)
            .context("Failed to read keystore file")?;
        let keystore_file: KeystoreFile = serde_json::from_str(&json)
            .context("Failed to parse keystore file")?;
        Ok(keystore_file)
    }

    /// Delete a wallet from storage
    pub fn delete_wallet(&self, name: &str) -> Result<()> {
        let file_path = self.base_path.join(format!("{}.json", name));
        fs::remove_file(&file_path)
            .context("Failed to delete wallet file")?;
        Ok(())
    }

    /// Get the full path to the keystore directory
    pub fn get_path(&self) -> &Path {
        &self.base_path
    }
}

impl Default for Keystore {
    fn default() -> Self {
        Self::new().expect("Failed to create default keystore")
    }
}

// Helper function to encode bytes as base64
mod base64 {
    use base64::{engine::general_purpose::STANDARD, Engine};

    pub fn encode(bytes: &[u8]) -> String {
        STANDARD.encode(bytes)
    }

    pub fn decode(s: &str) -> Result<Vec<u8>, base64::DecodeError> {
        STANDARD.decode(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::signature::Signer;
    use std::env;

    fn create_test_keystore() -> Keystore {
        let test_dir = env::temp_dir().join(format!("heliovault_test_{}", OsRng.next_u64()));
        Keystore::with_path(test_dir).expect("Failed to create test keystore")
    }

    #[test]
    fn test_save_and_load_keypair() {
        let keystore = create_test_keystore();
        let keypair = Keypair::new();
        let original_pubkey = keypair.pubkey();
        let password = "test_password_123";

        // Save keypair
        let result = keystore.save_keypair("test_wallet", &keypair, password);
        assert!(result.is_ok(), "Failed to save keypair");

        // Load keypair
        let loaded_keypair = keystore.load_keypair("test_wallet", password);
        assert!(loaded_keypair.is_ok(), "Failed to load keypair");

        let loaded = loaded_keypair.unwrap();
        assert_eq!(loaded.pubkey(), original_pubkey, "Public keys don't match");

        // Cleanup
        fs::remove_dir_all(keystore.get_path()).ok();
    }

    #[test]
    fn test_wrong_password_fails() {
        let keystore = create_test_keystore();
        let keypair = Keypair::new();
        let password = "correct_password";

        keystore.save_keypair("test_wallet", &keypair, password).unwrap();

        // Try to load with wrong password
        let result = keystore.load_keypair("test_wallet", "wrong_password");
        assert!(result.is_err(), "Should fail with wrong password");

        // Cleanup
        fs::remove_dir_all(keystore.get_path()).ok();
    }

    #[test]
    fn test_list_wallets() {
        let keystore = create_test_keystore();
        let keypair1 = Keypair::new();
        let keypair2 = Keypair::new();

        keystore.save_keypair("wallet1", &keypair1, "pass1").unwrap();
        keystore.save_keypair("wallet2", &keypair2, "pass2").unwrap();

        let wallets = keystore.list_wallets().unwrap();
        assert_eq!(wallets.len(), 2);
        assert!(wallets.contains(&"wallet1".to_string()));
        assert!(wallets.contains(&"wallet2".to_string()));

        // Cleanup
        fs::remove_dir_all(keystore.get_path()).ok();
    }

    #[test]
    fn test_get_wallet_info() {
        let keystore = create_test_keystore();
        let keypair = Keypair::new();
        let pubkey = keypair.pubkey().to_string();

        keystore.save_keypair("info_test", &keypair, "password").unwrap();

        let info = keystore.get_wallet_info("info_test").unwrap();
        assert_eq!(info.name, "info_test");
        assert_eq!(info.public_key, pubkey);
        assert_eq!(info.crypto.cipher, "aes-256-gcm");
        assert_eq!(info.crypto.kdf, "argon2");

        // Cleanup
        fs::remove_dir_all(keystore.get_path()).ok();
    }

    #[test]
    fn test_delete_wallet() {
        let keystore = create_test_keystore();
        let keypair = Keypair::new();

        keystore.save_keypair("delete_test", &keypair, "password").unwrap();

        let wallets = keystore.list_wallets().unwrap();
        assert_eq!(wallets.len(), 1);

        keystore.delete_wallet("delete_test").unwrap();

        let wallets = keystore.list_wallets().unwrap();
        assert_eq!(wallets.len(), 0);

        // Cleanup
        fs::remove_dir_all(keystore.get_path()).ok();
    }
}
