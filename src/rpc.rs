use anyhow::{anyhow, Context, Result};
use solana_client::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;
use std::time::Duration;

/// Represents different Solana cluster networks
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterType {
    MainnetBeta,
    Devnet,
    Testnet,
    Custom,
}

impl ClusterType {
    /// Returns the default RPC URL for each cluster type
    pub fn default_url(&self) -> &'static str {
        match self {
            ClusterType::MainnetBeta => "https://api.mainnet-beta.solana.com",
            ClusterType::Devnet => "https://api.devnet.solana.com",
            ClusterType::Testnet => "https://api.testnet.solana.com",
            ClusterType::Custom => "",
        }
    }

    /// Returns the cluster name as a string
    pub fn name(&self) -> &'static str {
        match self {
            ClusterType::MainnetBeta => "mainnet-beta",
            ClusterType::Devnet => "devnet",
            ClusterType::Testnet => "testnet",
            ClusterType::Custom => "custom",
        }
    }

    /// Parse cluster type from string
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "mainnet-beta" | "mainnet" => Ok(ClusterType::MainnetBeta),
            "devnet" => Ok(ClusterType::Devnet),
            "testnet" => Ok(ClusterType::Testnet),
            _ => Err(anyhow!("Invalid cluster type: {}. Use mainnet-beta, devnet, or testnet", s)),
        }
    }
}

/// Configuration for RPC client connection
#[derive(Debug, Clone)]
pub struct RpcConfig {
    pub cluster: ClusterType,
    pub url: String,
    pub timeout: Duration,
    pub commitment: CommitmentConfig,
    pub max_retries: u32,
    pub retry_delay: Duration,
}

impl Default for RpcConfig {
    fn default() -> Self {
        Self {
            cluster: ClusterType::Devnet,
            url: ClusterType::Devnet.default_url().to_string(),
            timeout: Duration::from_secs(30),
            commitment: CommitmentConfig::confirmed(),
            max_retries: 3,
            retry_delay: Duration::from_millis(500),
        }
    }
}

impl RpcConfig {
    /// Create a new RPC config for a specific cluster
    pub fn new(cluster: ClusterType) -> Self {
        Self {
            cluster,
            url: cluster.default_url().to_string(),
            ..Default::default()
        }
    }

    /// Create a new RPC config with a custom URL
    pub fn custom(url: String) -> Self {
        Self {
            cluster: ClusterType::Custom,
            url,
            ..Default::default()
        }
    }

    /// Set the connection timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Set the commitment level
    pub fn with_commitment(mut self, commitment: CommitmentConfig) -> Self {
        self.commitment = commitment;
        self
    }

    /// Set the maximum number of retries
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Set the retry delay
    pub fn with_retry_delay(mut self, retry_delay: Duration) -> Self {
        self.retry_delay = retry_delay;
        self
    }
}

/// Wrapper around Solana RPC client with enhanced features
pub struct HelioRpcClient {
    client: RpcClient,
    config: RpcConfig,
}

impl HelioRpcClient {
    /// Create a new RPC client with the given configuration
    pub fn new(config: RpcConfig) -> Self {
        let client = RpcClient::new_with_timeout_and_commitment(
            config.url.clone(),
            config.timeout,
            config.commitment,
        );

        Self { client, config }
    }

    /// Create a new RPC client with default devnet configuration
    pub fn new_devnet() -> Self {
        Self::new(RpcConfig::new(ClusterType::Devnet))
    }

    /// Create a new RPC client with mainnet-beta configuration
    pub fn new_mainnet() -> Self {
        Self::new(RpcConfig::new(ClusterType::MainnetBeta))
    }

    /// Create a new RPC client with testnet configuration
    pub fn new_testnet() -> Self {
        Self::new(RpcConfig::new(ClusterType::Testnet))
    }

    /// Create a new RPC client with custom URL
    pub fn new_custom(url: String) -> Self {
        Self::new(RpcConfig::custom(url))
    }

    /// Get a reference to the underlying RPC client
    pub fn client(&self) -> &RpcClient {
        &self.client
    }

    /// Get the current cluster type
    pub fn cluster(&self) -> ClusterType {
        self.config.cluster
    }

    /// Get the current RPC URL
    pub fn url(&self) -> &str {
        &self.config.url
    }

    /// Check if the RPC connection is healthy
    pub fn health_check(&self) -> Result<()> {
        self.retry_with_backoff(|| {
            self.client
                .get_health()
                .context("Failed to check RPC health")
        })
    }

    /// Get the current cluster version
    pub fn get_version(&self) -> Result<solana_client::rpc_response::RpcVersionInfo> {
        self.retry_with_backoff(|| {
            self.client
                .get_version()
                .context("Failed to get cluster version")
        })
    }

    /// Get the current slot
    pub fn get_slot(&self) -> Result<u64> {
        self.retry_with_backoff(|| {
            self.client
                .get_slot()
                .context("Failed to get current slot")
        })
    }

    /// Execute an operation with retry logic and exponential backoff
    fn retry_with_backoff<F, T>(&self, mut operation: F) -> Result<T>
    where
        F: FnMut() -> Result<T>,
    {
        let mut last_error = None;

        for attempt in 0..=self.config.max_retries {
            match operation() {
                Ok(result) => return Ok(result),
                Err(e) => {
                    last_error = Some(e);

                    // Don't sleep after the last attempt
                    if attempt < self.config.max_retries {
                        // Exponential backoff: delay * 2^attempt
                        let delay = self.config.retry_delay * 2_u32.pow(attempt);
                        std::thread::sleep(delay);
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow!("Operation failed with no error details")))
    }

    /// Test the connection by performing multiple health checks
    pub fn test_connection(&self) -> Result<ConnectionStatus> {
        let start = std::time::Instant::now();

        // Check health
        match self.health_check() {
            Ok(_) => {},
            Err(e) => {
                return Ok(ConnectionStatus {
                    is_healthy: false,
                    latency: start.elapsed(),
                    error: Some(e.to_string()),
                    version: None,
                    slot: None,
                });
            }
        }

        // Get version info
        let version = self.get_version().ok();

        // Get current slot
        let slot = self.get_slot().ok();

        let latency = start.elapsed();

        Ok(ConnectionStatus {
            is_healthy: true,
            latency,
            error: None,
            version,
            slot,
        })
    }
}

/// Status information about the RPC connection
#[derive(Debug)]
pub struct ConnectionStatus {
    pub is_healthy: bool,
    pub latency: Duration,
    pub error: Option<String>,
    pub version: Option<solana_client::rpc_response::RpcVersionInfo>,
    pub slot: Option<u64>,
}

impl std::fmt::Display for ConnectionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_healthy {
            writeln!(f, "✓ Connection Status: Healthy")?;
            writeln!(f, "  Latency: {:?}", self.latency)?;

            if let Some(version) = &self.version {
                writeln!(f, "  Cluster Version: {}", version.solana_core)?;
            }

            if let Some(slot) = self.slot {
                writeln!(f, "  Current Slot: {}", slot)?;
            }
        } else {
            writeln!(f, "✗ Connection Status: Unhealthy")?;
            writeln!(f, "  Latency: {:?}", self.latency)?;

            if let Some(error) = &self.error {
                writeln!(f, "  Error: {}", error)?;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cluster_type_from_str() {
        assert_eq!(ClusterType::from_str("mainnet-beta").unwrap(), ClusterType::MainnetBeta);
        assert_eq!(ClusterType::from_str("mainnet").unwrap(), ClusterType::MainnetBeta);
        assert_eq!(ClusterType::from_str("devnet").unwrap(), ClusterType::Devnet);
        assert_eq!(ClusterType::from_str("testnet").unwrap(), ClusterType::Testnet);
        assert!(ClusterType::from_str("invalid").is_err());
    }

    #[test]
    fn test_cluster_type_urls() {
        assert_eq!(ClusterType::MainnetBeta.default_url(), "https://api.mainnet-beta.solana.com");
        assert_eq!(ClusterType::Devnet.default_url(), "https://api.devnet.solana.com");
        assert_eq!(ClusterType::Testnet.default_url(), "https://api.testnet.solana.com");
    }

    #[test]
    fn test_rpc_config_default() {
        let config = RpcConfig::default();
        assert_eq!(config.cluster, ClusterType::Devnet);
        assert_eq!(config.url, "https://api.devnet.solana.com");
        assert_eq!(config.max_retries, 3);
    }

    #[test]
    fn test_rpc_config_custom() {
        let custom_url = "https://my-custom-rpc.com";
        let config = RpcConfig::custom(custom_url.to_string());
        assert_eq!(config.cluster, ClusterType::Custom);
        assert_eq!(config.url, custom_url);
    }

    #[test]
    fn test_rpc_config_builder() {
        let config = RpcConfig::new(ClusterType::MainnetBeta)
            .with_timeout(Duration::from_secs(60))
            .with_max_retries(5)
            .with_retry_delay(Duration::from_secs(1));

        assert_eq!(config.timeout, Duration::from_secs(60));
        assert_eq!(config.max_retries, 5);
        assert_eq!(config.retry_delay, Duration::from_secs(1));
    }
}
