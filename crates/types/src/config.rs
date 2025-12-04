use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main configuration for Zev Toolkit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZevConfig {
    /// Network configuration
    pub network: NetworkConfig,

    /// RPC configuration
    pub rpc: RpcConfig,

    /// Data directory for storing blockchain data
    pub data_dir: PathBuf,

    /// Web UI configuration
    pub web_ui: WebUIConfig,
}

impl Default for ZevConfig {
    fn default() -> Self {
        Self {
            network: NetworkConfig::default(),
            rpc: RpcConfig::default(),
            data_dir: dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".zev"),
            web_ui: WebUIConfig::default(),
        }
    }
}

/// Network configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    /// Which consensus node to use
    pub node_type: NodeType,

    /// Network (regtest, testnet, mainnet)
    pub chain: ChainType,

    /// Mining interval in seconds (for regtest)
    pub mining_interval: u64,

    /// Pre-funded test accounts
    pub prefunded_accounts: usize,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            node_type: NodeType::Zebra,
            chain: ChainType::Regtest,
            mining_interval: 2,
            prefunded_accounts: 5,
        }
    }
}

/// Type of consensus node
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum NodeType {
    Zebra,
    Zcashd,
}

/// Chain type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ChainType {
    Mainnet,
    Testnet,
    Regtest,
}

/// RPC configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcConfig {
    pub host: String,
    pub port: u16,
    pub lightwalletd_port: u16,
}

impl Default for RpcConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 18232, // Default regtest RPC port
            lightwalletd_port: 9067,
        }
    }
}

/// Web UI configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebUIConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
}

impl Default for WebUIConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            host: "127.0.0.1".to_string(),
            port: 3000,
        }
    }
}

impl ZevConfig {
    /// Load configuration from file
    pub fn load(path: &PathBuf) -> Result<Self, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read config file: {}", e))?;
        let config = toml::from_str(&contents)
            .map_err(|e| format!("Failed to parse config: {}", e))?;
        Ok(config)
    }

    /// Save configuration to file
    pub fn save(&self, path: &PathBuf) -> Result<(), String> {
        let contents = toml::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;
        std::fs::write(path, contents)
            .map_err(|e| format!("Failed to write config file: {}", e))?;
        Ok(())
    }

    /// Get RPC URL
    pub fn rpc_url(&self) -> String {
        format!("http://{}:{}", self.rpc.host, self.rpc.port)
    }

    /// Get LightwalletD URL
    pub fn lightwalletd_url(&self) -> String {
        format!("http://{}:{}", self.rpc.host, self.rpc.lightwalletd_port)
    }
}
