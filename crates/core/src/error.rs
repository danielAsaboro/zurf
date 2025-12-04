use thiserror::Error;

#[derive(Error, Debug)]
pub enum ZevError {
    #[error("Network error: {0}")]
    Network(String),

    #[error("RPC error: {0}")]
    Rpc(String),

    #[error("Transaction error: {0}")]
    Transaction(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Docker error: {0}")]
    Docker(String),

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Build error: {0}")]
    Build(String),

    #[error("Signing error: {0}")]
    Signing(String),

    #[error("Not implemented: {0}")]
    NotImplemented(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Hex decode error: {0}")]
    HexDecode(#[from] hex::FromHexError),

    #[error("{0}")]
    Other(String),
}

impl From<String> for ZevError {
    fn from(s: String) -> Self {
        ZevError::Other(s)
    }
}

impl From<&str> for ZevError {
    fn from(s: &str) -> Self {
        ZevError::Other(s.to_string())
    }
}
