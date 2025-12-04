pub mod error;
pub mod routes;

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use zev_core::RpcClient;

/// Application state shared across all routes
#[derive(Clone)]
pub struct AppState {
    /// RPC client for communicating with Zcash node
    pub rpc_client: Arc<RpcClient>,
    /// In-memory storage for addresses (id -> AddressRecord)
    pub address_store: Arc<RwLock<HashMap<String, AddressRecord>>>,
}

impl AppState {
    /// Create new AppState with RPC client from environment or default
    pub fn new() -> Self {
        let rpc_url = std::env::var("ZCASH_RPC_URL")
            .unwrap_or_else(|_| "http://localhost:18232".to_string());

        tracing::info!("Connecting to Zcash RPC at: {}", rpc_url);

        Self {
            rpc_client: Arc::new(RpcClient::from_url(rpc_url)),
            address_store: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// Address record stored in address book
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddressRecord {
    pub id: String,
    pub address: String,
    pub label: String,
    #[serde(rename = "type")]
    pub address_type: AddressType,
    pub balance: f64,
    pub created_at: DateTime<Utc>,
    pub tags: Vec<String>,
}

/// Address type enum
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AddressType {
    Transparent,
    Sapling,
    Orchard,
}

impl std::fmt::Display for AddressType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AddressType::Transparent => write!(f, "transparent"),
            AddressType::Sapling => write!(f, "sapling"),
            AddressType::Orchard => write!(f, "orchard"),
        }
    }
}

impl std::str::FromStr for AddressType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "transparent" => Ok(AddressType::Transparent),
            "sapling" => Ok(AddressType::Sapling),
            "orchard" => Ok(AddressType::Orchard),
            _ => Err(format!("Invalid address type: {}", s)),
        }
    }
}
