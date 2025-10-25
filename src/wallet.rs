use anyhow::{Context, Result};
use bip39::{Language, Mnemonic};
use solana_sdk::signature::{Keypair, Signer, SeedDerivable};
use std::fmt;

/// Represents a wallet with keypair and optional mnemonic
pub struct Wallet {
    pub keypair: Keypair,
    pub mnemonic: Option<Mnemonic>,
}

impl Wallet {
    /// Generate a new wallet with a secure random seed using BIP39 mnemonic
    ///
    /// This function:
    /// 1. Uses cryptographically secure random number generation via bip39 crate
    /// 2. Generates a 12-word BIP39 mnemonic phrase
    /// 3. Derives a Solana Ed25519 keypair from the mnemonic seed
    ///
    /// # Security
    /// - Uses OsRng for secure entropy generation
    /// - Follows BIP39 standard for mnemonic generation
    /// - Generates Ed25519 keypair compatible with Solana
    pub fn generate() -> Result<Self> {
        // Generate a 12-word mnemonic (128 bits of entropy)
        // We use getrandom to generate cryptographically secure random entropy
        let mut entropy = [0u8; 16]; // 128 bits = 16 bytes for 12-word mnemonic
        getrandom::getrandom(&mut entropy)
            .context("Failed to generate secure random entropy")?;

        // Create mnemonic from entropy
        let mnemonic = Mnemonic::from_entropy_in(Language::English, &entropy)
            .context("Failed to generate BIP39 mnemonic")?;

        // Derive seed from mnemonic (no passphrase)
        let seed = mnemonic.to_seed("");

        // Generate keypair from the first 32 bytes of the seed
        // Solana uses Ed25519 which requires 32 bytes
        let keypair = Keypair::from_seed(&seed[..32])
            .map_err(|e| anyhow::anyhow!("Failed to generate keypair from seed: {}", e))?;

        Ok(Self {
            keypair,
            mnemonic: Some(mnemonic),
        })
    }

    /// Get the public key (address) as a base58 string
    pub fn address(&self) -> String {
        self.keypair.pubkey().to_string()
    }

    /// Get the mnemonic phrase as a string
    pub fn mnemonic_phrase(&self) -> Option<String> {
        self.mnemonic.as_ref().map(|m| m.to_string())
    }

    /// Get the private key as a base58 string
    /// WARNING: This should only be displayed in secure environments
    pub fn private_key(&self) -> String {
        bs58::encode(&self.keypair.to_bytes()).into_string()
    }
}

impl fmt::Display for Wallet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Public Key:  {}", self.address())?;
        writeln!(f, "Private Key: {}", self.private_key())?;
        if let Some(mnemonic) = self.mnemonic_phrase() {
            writeln!(f, "Mnemonic:    {}", mnemonic)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallet_generation() {
        let wallet = Wallet::generate().expect("Should generate wallet");

        // Verify we have a valid keypair
        assert!(!wallet.address().is_empty());

        // Verify mnemonic is present
        assert!(wallet.mnemonic.is_some());

        // Verify mnemonic has 12 words
        let phrase = wallet.mnemonic_phrase().unwrap();
        let word_count = phrase.split_whitespace().count();
        assert_eq!(word_count, 12, "Mnemonic should have 12 words");
    }

    #[test]
    fn test_multiple_wallets_are_unique() {
        let wallet1 = Wallet::generate().expect("Should generate wallet 1");
        let wallet2 = Wallet::generate().expect("Should generate wallet 2");

        // Each wallet should have unique keys
        assert_ne!(wallet1.address(), wallet2.address());

        // Each wallet should have unique mnemonics
        assert_ne!(wallet1.mnemonic_phrase(), wallet2.mnemonic_phrase());
    }

    #[test]
    fn test_keypair_derivation_is_deterministic() {
        // Generate wallet
        let wallet1 = Wallet::generate().expect("Should generate wallet");
        let mnemonic1 = wallet1.mnemonic.as_ref().unwrap();

        // Recreate keypair from same mnemonic
        let seed = mnemonic1.to_seed("");
        let keypair2 = Keypair::from_seed(&seed[..32]).expect("Should create keypair");

        // Should derive the same public key
        assert_eq!(wallet1.keypair.pubkey(), keypair2.pubkey());
    }
}
