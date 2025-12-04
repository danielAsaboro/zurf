use serde::{Deserialize, Serialize};

/// Status of the local Zcash network
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInfo {
    /// Is the network running
    pub running: bool,

    /// Current block height
    pub block_height: u64,

    /// Node type (Zebra or zcashd)
    pub node_type: String,

    /// Chain (mainnet, testnet, regtest)
    pub chain: String,

    /// Number of connections
    pub connections: u32,

    /// RPC endpoint
    pub rpc_url: String,

    /// LightwalletD endpoint
    pub lightwalletd_url: Option<String>,
}

/// Command to control the network
#[derive(Debug, Clone)]
pub enum NetworkCommand {
    Start,
    Stop,
    Restart,
    MineBlocks(u32),
    GetStatus,
}
