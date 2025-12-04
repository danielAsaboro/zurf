use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Events emitted by the local network
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NetworkEvent {
    /// Network is starting
    Starting,

    /// Network is ready
    Ready {
        rpc_url: String,
        lightwalletd_url: String,
    },

    /// Block mined
    BlockMined {
        height: u64,
        hash: String,
        timestamp: DateTime<Utc>,
    },

    /// Transaction received
    TransactionReceived {
        txid: String,
        timestamp: DateTime<Utc>,
    },

    /// Transaction confirmed
    TransactionConfirmed {
        txid: String,
        block_height: u64,
        confirmations: u32,
    },

    /// Info log
    Info(String),

    /// Warning log
    Warning(String),

    /// Error occurred
    Error(String),

    /// Network is shutting down
    Shutdown,
}

/// Events for the UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UIEvent {
    /// Log message
    Log {
        level: LogLevel,
        message: String,
        timestamp: DateTime<Utc>,
    },

    /// Network status update
    NetworkStatus(NetworkStatus),

    /// Transaction update
    TransactionUpdate(TransactionStatus),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStatus {
    pub running: bool,
    pub block_height: u64,
    pub peer_count: u32,
    pub shielded_pool_size: ShieldedPoolSize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShieldedPoolSize {
    pub sapling: u64,
    pub orchard: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionStatus {
    pub txid: String,
    pub confirmations: u32,
    pub status: TxStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TxStatus {
    Pending,
    Confirmed,
    Failed(String),
}
