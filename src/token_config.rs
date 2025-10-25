use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

/// Configuration directory for token settings
const TOKEN_CONFIG_DIR: &str = ".heliovault/config";

/// Represents a token configuration for display
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TokenInfo {
    /// Token mint address
    pub mint: String,
    /// Token symbol (e.g., "USDC", "USDT")
    pub symbol: String,
    /// Token name (e.g., "USD Coin")
    pub name: String,
    /// Number of decimals for the token
    pub decimals: u8,
    /// Optional logo URI
    pub logo_uri: Option<String>,
}

/// Configuration for which tokens to display for each wallet
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TokenConfiguration {
    /// Map of wallet address -> set of token mint addresses to display
    pub wallet_tokens: HashMap<String, HashSet<String>>,
    /// Known token metadata (mint address -> token info)
    pub token_metadata: HashMap<String, TokenInfo>,
}

impl Default for TokenConfiguration {
    fn default() -> Self {
        Self {
            wallet_tokens: HashMap::new(),
            token_metadata: Self::default_token_metadata(),
        }
    }
}

impl TokenConfiguration {
    /// Create a new token configuration with default popular tokens
    pub fn new() -> Self {
        Self::default()
    }

    /// Get the configuration file path
    fn get_config_path() -> Result<PathBuf> {
        let home = dirs::home_dir().context("Failed to get home directory")?;
        let config_dir = home.join(TOKEN_CONFIG_DIR);

        // Create directory if it doesn't exist
        fs::create_dir_all(&config_dir)
            .context("Failed to create token config directory")?;

        Ok(config_dir.join("token_config.json"))
    }

    /// Load token configuration from disk
    pub fn load() -> Result<Self> {
        let config_path = Self::get_config_path()?;

        if !config_path.exists() {
            // Return default configuration if file doesn't exist
            return Ok(Self::default());
        }

        let json = fs::read_to_string(&config_path)
            .context("Failed to read token config file")?;

        let config: TokenConfiguration = serde_json::from_str(&json)
            .context("Failed to parse token config file")?;

        Ok(config)
    }

    /// Save token configuration to disk
    pub fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path()?;

        let json = serde_json::to_string_pretty(self)
            .context("Failed to serialize token config")?;

        fs::write(&config_path, json)
            .context("Failed to write token config file")?;

        Ok(())
    }

    /// Get tokens configured for a specific wallet
    pub fn get_wallet_tokens(&self, wallet_address: &str) -> Vec<TokenInfo> {
        if let Some(token_mints) = self.wallet_tokens.get(wallet_address) {
            token_mints
                .iter()
                .filter_map(|mint| self.token_metadata.get(mint).cloned())
                .collect()
        } else {
            // Return default popular tokens if no configuration exists
            self.get_default_tokens()
        }
    }

    /// Add a token to a wallet's configuration
    pub fn add_token_to_wallet(&mut self, wallet_address: &str, token_mint: &str) {
        self.wallet_tokens
            .entry(wallet_address.to_string())
            .or_insert_with(HashSet::new)
            .insert(token_mint.to_string());
    }

    /// Remove a token from a wallet's configuration
    pub fn remove_token_from_wallet(&mut self, wallet_address: &str, token_mint: &str) {
        if let Some(tokens) = self.wallet_tokens.get_mut(wallet_address) {
            tokens.remove(token_mint);
        }
    }

    /// Check if a token is configured for a wallet
    pub fn is_token_configured(&self, wallet_address: &str, token_mint: &str) -> bool {
        self.wallet_tokens
            .get(wallet_address)
            .map(|tokens| tokens.contains(token_mint))
            .unwrap_or(false)
    }

    /// Add or update token metadata
    pub fn add_token_metadata(&mut self, token_info: TokenInfo) {
        self.token_metadata.insert(token_info.mint.clone(), token_info);
    }

    /// Get token metadata by mint address
    pub fn get_token_metadata(&self, mint: &str) -> Option<&TokenInfo> {
        self.token_metadata.get(mint)
    }

    /// Get all available token metadata
    pub fn get_all_token_metadata(&self) -> Vec<TokenInfo> {
        self.token_metadata.values().cloned().collect()
    }

    /// Get default popular tokens (USDC, USDT, SOL wrapped, etc.)
    fn get_default_tokens(&self) -> Vec<TokenInfo> {
        vec![
            // Common tokens will be configured here
            // For now, return the most popular ones
            self.token_metadata.get("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v"),
            self.token_metadata.get("Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB"),
            self.token_metadata.get("So11111111111111111111111111111111111111112"),
        ]
        .into_iter()
        .flatten()
        .cloned()
        .collect()
    }

    /// Default token metadata for popular Solana tokens
    fn default_token_metadata() -> HashMap<String, TokenInfo> {
        let mut metadata = HashMap::new();

        // USDC (mainnet)
        metadata.insert(
            "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v".to_string(),
            TokenInfo {
                mint: "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v".to_string(),
                symbol: "USDC".to_string(),
                name: "USD Coin".to_string(),
                decimals: 6,
                logo_uri: Some("https://raw.githubusercontent.com/solana-labs/token-list/main/assets/mainnet/EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v/logo.png".to_string()),
            },
        );

        // USDT (mainnet)
        metadata.insert(
            "Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB".to_string(),
            TokenInfo {
                mint: "Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB".to_string(),
                symbol: "USDT".to_string(),
                name: "Tether USD".to_string(),
                decimals: 6,
                logo_uri: Some("https://raw.githubusercontent.com/solana-labs/token-list/main/assets/mainnet/Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB/logo.png".to_string()),
            },
        );

        // Wrapped SOL
        metadata.insert(
            "So11111111111111111111111111111111111111112".to_string(),
            TokenInfo {
                mint: "So11111111111111111111111111111111111111112".to_string(),
                symbol: "SOL".to_string(),
                name: "Wrapped SOL".to_string(),
                decimals: 9,
                logo_uri: Some("https://raw.githubusercontent.com/solana-labs/token-list/main/assets/mainnet/So11111111111111111111111111111111111111112/logo.png".to_string()),
            },
        );

        // RAY (Raydium)
        metadata.insert(
            "4k3Dyjzvzp8eMZWUXbBCjEvwSkkk59S5iCNLY3QrkX6R".to_string(),
            TokenInfo {
                mint: "4k3Dyjzvzp8eMZWUXbBCjEvwSkkk59S5iCNLY3QrkX6R".to_string(),
                symbol: "RAY".to_string(),
                name: "Raydium".to_string(),
                decimals: 6,
                logo_uri: Some("https://raw.githubusercontent.com/solana-labs/token-list/main/assets/mainnet/4k3Dyjzvzp8eMZWUXbBCjEvwSkkk59S5iCNLY3QrkX6R/logo.png".to_string()),
            },
        );

        // SRM (Serum)
        metadata.insert(
            "SRMuApVNdxXokk5GT7XD5cUUgXMBCoAz2LHeuAoKWRt".to_string(),
            TokenInfo {
                mint: "SRMuApVNdxXokk5GT7XD5cUUgXMBCoAz2LHeuAoKWRt".to_string(),
                symbol: "SRM".to_string(),
                name: "Serum".to_string(),
                decimals: 6,
                logo_uri: Some("https://raw.githubusercontent.com/solana-labs/token-list/main/assets/mainnet/SRMuApVNdxXokk5GT7XD5cUUgXMBCoAz2LHeuAoKWRt/logo.png".to_string()),
            },
        );

        metadata
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_configuration_creation() {
        let config = TokenConfiguration::new();
        assert!(config.wallet_tokens.is_empty());
        assert!(!config.token_metadata.is_empty());
    }

    #[test]
    fn test_add_remove_token() {
        let mut config = TokenConfiguration::new();
        let wallet_address = "TestWallet123";
        let token_mint = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";

        // Add token
        config.add_token_to_wallet(wallet_address, token_mint);
        assert!(config.is_token_configured(wallet_address, token_mint));

        // Remove token
        config.remove_token_from_wallet(wallet_address, token_mint);
        assert!(!config.is_token_configured(wallet_address, token_mint));
    }

    #[test]
    fn test_get_wallet_tokens() {
        let mut config = TokenConfiguration::new();
        let wallet_address = "TestWallet123";

        // Add USDC
        config.add_token_to_wallet(wallet_address, "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v");

        let tokens = config.get_wallet_tokens(wallet_address);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].symbol, "USDC");
    }

    #[test]
    fn test_default_tokens() {
        let config = TokenConfiguration::new();
        let default_tokens = config.get_default_tokens();
        assert!(!default_tokens.is_empty());
    }
}
