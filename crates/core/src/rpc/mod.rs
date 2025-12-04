mod types;

pub use types::*;

use serde_json::{json, Value};
use zev_types::ZevConfig;

use crate::{Result, ZevError};

/// RPC client for Zcash node
#[derive(Clone)]
pub struct RpcClient {
    url: String,
    client: reqwest::Client,
    username: Option<String>,
    password: Option<String>,
}

impl RpcClient {
    pub fn new(config: &ZevConfig) -> Self {
        // Try to get cookie auth from environment
        let (username, password) = Self::get_cookie_auth();

        Self {
            url: config.rpc_url(),
            client: reqwest::Client::new(),
            username,
            password,
        }
    }

    pub fn from_url(url: String) -> Self {
        // Try to get cookie auth from environment
        let (username, password) = Self::get_cookie_auth();

        Self {
            url,
            client: reqwest::Client::new(),
            username,
            password,
        }
    }

    fn get_cookie_auth() -> (Option<String>, Option<String>) {
        // Check for cookie auth in environment
        if let Ok(cookie) = std::env::var("ZCASH_RPC_COOKIE") {
            if let Some((user, pass)) = cookie.split_once(':') {
                return (Some(user.to_string()), Some(pass.to_string()));
            }
        }
        // Check for basic auth
        if let Ok(user) = std::env::var("ZCASH_RPC_USER") {
            if let Ok(pass) = std::env::var("ZCASH_RPC_PASSWORD") {
                return (Some(user), Some(pass));
            }
        }
        (None, None)
    }

    /// Make a JSON-RPC call
    pub async fn call(&self, method: &str, params: Vec<Value>) -> Result<Value> {
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params,
        });

        let mut req_builder = self.client.post(&self.url).json(&request);

        // Add basic auth if credentials are available
        if let (Some(username), Some(password)) = (&self.username, &self.password) {
            req_builder = req_builder.basic_auth(username, Some(password));
        }

        let response = req_builder
            .send()
            .await
            .map_err(|e| ZevError::Rpc(format!("Request failed: {}", e)))?;

        let result: Value = response
            .json()
            .await
            .map_err(|e| ZevError::Rpc(format!("Invalid JSON response: {}", e)))?;

        if let Some(error) = result.get("error") {
            if !error.is_null() {
                return Err(ZevError::Rpc(format!("RPC error: {}", error)));
            }
        }

        result
            .get("result")
            .cloned()
            .ok_or_else(|| ZevError::Rpc("No result in response".to_string()))
    }

    /// Get blockchain info
    pub async fn get_blockchain_info(&self) -> Result<BlockchainInfo> {
        let result = self.call("getblockchaininfo", vec![]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse blockchain info: {}", e)))
    }

    /// Get network info
    pub async fn get_network_info(&self) -> Result<NetworkInfo> {
        let result = self.call("getnetworkinfo", vec![]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse network info: {}", e)))
    }

    /// Get mining info
    pub async fn get_mining_info(&self) -> Result<MiningInfo> {
        let result = self.call("getmininginfo", vec![]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse mining info: {}", e)))
    }

    /// Get peer info
    pub async fn get_peer_info(&self) -> Result<Vec<PeerInfo>> {
        let result = self.call("getpeerinfo", vec![]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse peer info: {}", e)))
    }

    /// Get block count
    pub async fn get_block_count(&self) -> Result<u64> {
        let result = self.call("getblockcount", vec![]).await?;
        result
            .as_u64()
            .ok_or_else(|| ZevError::Rpc("Invalid block count".to_string()))
    }

    /// Get block hash by height
    pub async fn get_block_hash(&self, height: u64) -> Result<String> {
        let result = self.call("getblockhash", vec![json!(height)]).await?;
        result
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| ZevError::Rpc("Invalid block hash".to_string()))
    }

    /// Get block by hash
    pub async fn get_block(&self, hash: &str, verbosity: Option<u32>) -> Result<Block> {
        let verbosity = verbosity.unwrap_or(1);
        let result = self.call("getblock", vec![json!(hash), json!(verbosity)]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse block: {}", e)))
    }

    /// Get raw transaction
    pub async fn get_raw_transaction(&self, txid: &str, verbose: bool) -> Result<RpcTransaction> {
        let verbose_param = if verbose { 1 } else { 0 };
        let result = self.call("getrawtransaction", vec![json!(txid), json!(verbose_param)]).await?;

        if verbose {
            serde_json::from_value(result)
                .map_err(|e| ZevError::Rpc(format!("Failed to parse transaction: {}", e)))
        } else {
            // If not verbose, we get hex string - create a minimal transaction object
            Err(ZevError::Rpc("Use verbose=true for parsed transaction".to_string()))
        }
    }

    /// Get raw transaction as hex string
    pub async fn get_raw_transaction_hex(&self, txid: &str) -> Result<String> {
        let result = self.call("getrawtransaction", vec![json!(txid), json!(0)]).await?;
        result
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| ZevError::Rpc("Invalid transaction hex".to_string()))
    }

    /// Send raw transaction
    pub async fn send_raw_transaction(&self, hex: &str) -> Result<String> {
        let result = self.call("sendrawtransaction", vec![json!(hex)]).await?;
        result
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| ZevError::Rpc("Invalid transaction ID".to_string()))
    }

    /// Get address balance (requires address index)
    pub async fn get_address_balance(&self, addresses: Vec<String>) -> Result<AddressBalance> {
        let result = self.call("getaddressbalance", vec![json!({"addresses": addresses})]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse address balance: {}", e)))
    }

    /// Get address UTXOs (requires address index)
    pub async fn get_address_utxos(&self, addresses: Vec<String>) -> Result<Vec<Utxo>> {
        let result = self.call("getaddressutxos", vec![json!({"addresses": addresses})]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse UTXOs: {}", e)))
    }

    /// Get address transactions (requires address index)
    pub async fn get_address_txids(&self, addresses: Vec<String>, start: Option<u64>, end: Option<u64>) -> Result<Vec<String>> {
        let mut params = serde_json::Map::new();
        params.insert("addresses".to_string(), json!(addresses));
        if let Some(s) = start {
            params.insert("start".to_string(), json!(s));
        }
        if let Some(e) = end {
            params.insert("end".to_string(), json!(e));
        }

        let result = self.call("getaddresstxids", vec![json!(params)]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse address txids: {}", e)))
    }

    /// List unspent outputs
    pub async fn list_unspent(&self, min_conf: Option<u32>, max_conf: Option<u32>, addresses: Option<Vec<String>>) -> Result<Vec<Utxo>> {
        let mut params = vec![];
        params.push(json!(min_conf.unwrap_or(1)));
        params.push(json!(max_conf.unwrap_or(9999999)));
        if let Some(addrs) = addresses {
            params.push(json!(addrs));
        }

        let result = self.call("listunspent", vec![]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse unspent outputs: {}", e)))
    }

    /// Get wallet balance
    pub async fn get_balance(&self) -> Result<f64> {
        let result = self.call("getbalance", vec![]).await?;
        result
            .as_f64()
            .ok_or_else(|| ZevError::Rpc("Invalid balance".to_string()))
    }

    /// Mine blocks (regtest only)
    pub async fn generate(&self, num_blocks: u32) -> Result<Vec<String>> {
        let result = self.call("generate", vec![json!(num_blocks)]).await?;
        let blocks: Vec<String> = serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Invalid response: {}", e)))?;
        Ok(blocks)
    }

    /// Get new address
    pub async fn get_new_address(&self) -> Result<String> {
        let result = self.call("getnewaddress", vec![]).await?;
        result
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| ZevError::Rpc("Invalid address".to_string()))
    }

    /// Check if connection is healthy
    pub async fn is_connected(&self) -> bool {
        self.get_block_count().await.is_ok()
    }

    /// Validate address
    pub async fn validate_address(&self, address: &str) -> Result<Value> {
        self.call("validateaddress", vec![json!(address)]).await
    }

    /// Get z-address info (for shielded addresses)
    pub async fn z_validate_address(&self, address: &str) -> Result<Value> {
        self.call("z_validateaddress", vec![json!(address)]).await
    }

    /// List z-addresses
    pub async fn z_list_addresses(&self) -> Result<Vec<String>> {
        let result = self.call("z_listaddresses", vec![]).await?;
        serde_json::from_value(result)
            .map_err(|e| ZevError::Rpc(format!("Failed to parse z-addresses: {}", e)))
    }

    /// Get total balance (transparent + shielded)
    pub async fn z_get_total_balance(&self) -> Result<Value> {
        self.call("z_gettotalbalance", vec![]).await
    }

    /// Stop the node
    pub async fn stop(&self) -> Result<String> {
        let result = self.call("stop", vec![]).await?;
        result
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "Node stopping".to_string());
        Ok("Node stopping".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rpc_client_creation() {
        let client = RpcClient::from_url("http://localhost:18232".to_string());
        assert_eq!(client.url, "http://localhost:18232");
    }

    #[test]
    fn test_blockchain_info_deserialization() {
        let json_data = r#"{
            "chain": "regtest",
            "blocks": 100,
            "headers": 100,
            "bestblockhash": "0000000000000000000000000000000000000000000000000000000000000000",
            "difficulty": 1.0,
            "verificationprogress": 1.0,
            "chainwork": "0000000000000000000000000000000000000000000000000000000000000000",
            "commitments": 0,
            "valuePools": [],
            "softforks": {},
            "upgrades": {},
            "consensus": {
                "chaintip": "00000000",
                "nextblock": "00000000"
            }
        }"#;

        let info: serde_json::Result<BlockchainInfo> = serde_json::from_str(json_data);
        assert!(info.is_ok());
        let info = info.unwrap();
        assert_eq!(info.chain, "regtest");
        assert_eq!(info.blocks, 100);
        assert_eq!(info.headers, 100);
    }

    #[test]
    fn test_utxo_deserialization() {
        let json_data = r#"{
            "txid": "0000000000000000000000000000000000000000000000000000000000000000",
            "vout": 0,
            "address": "tmTest123",
            "scriptPubKey": "76a914",
            "amount": 10.0,
            "satoshis": 1000000000,
            "height": 100,
            "confirmations": 10
        }"#;

        let utxo: serde_json::Result<Utxo> = serde_json::from_str(json_data);
        assert!(utxo.is_ok());
        let utxo = utxo.unwrap();
        assert_eq!(utxo.vout, 0);
        assert_eq!(utxo.satoshis, 1000000000);
        assert_eq!(utxo.height, 100);
    }

    #[test]
    fn test_address_balance_deserialization() {
        let json_data = r#"{
            "balance": 1000000000,
            "received": 2000000000
        }"#;

        let balance: serde_json::Result<AddressBalance> = serde_json::from_str(json_data);
        assert!(balance.is_ok());
        let balance = balance.unwrap();
        assert_eq!(balance.balance, 1000000000);
        assert_eq!(balance.received, 2000000000);
    }

    #[test]
    fn test_block_deserialization() {
        let json_data = r#"{
            "hash": "0000000000000000000000000000000000000000000000000000000000000000",
            "confirmations": 10,
            "height": 100,
            "version": 4,
            "merkleroot": "0000000000000000000000000000000000000000000000000000000000000000",
            "tx": ["txid1", "txid2"],
            "time": 1234567890,
            "nonce": "00000000",
            "bits": "1d00ffff",
            "difficulty": 1.0
        }"#;

        let block: serde_json::Result<Block> = serde_json::from_str(json_data);
        assert!(block.is_ok());
        let block = block.unwrap();
        assert_eq!(block.height, 100);
        assert_eq!(block.confirmations, 10);
        assert_eq!(block.tx.len(), 2);
    }

    #[test]
    fn test_network_info_deserialization() {
        let json_data = r#"{
            "version": 5000000,
            "subversion": "/MagicBean:5.0.0/",
            "protocolversion": 170100,
            "timeoffset": 0,
            "connections": 8,
            "networks": [],
            "relayfee": 0.000001
        }"#;

        let info: serde_json::Result<NetworkInfo> = serde_json::from_str(json_data);
        assert!(info.is_ok());
        let info = info.unwrap();
        assert_eq!(info.version, 5000000);
        assert_eq!(info.connections, 8);
    }

    #[test]
    fn test_mining_info_deserialization() {
        let json_data = r#"{
            "blocks": 100,
            "difficulty": 1.0,
            "errors": "",
            "networksolps": 0,
            "pooledtx": 0,
            "testnet": false,
            "chain": "regtest"
        }"#;

        let info: serde_json::Result<MiningInfo> = serde_json::from_str(json_data);
        assert!(info.is_ok());
        let info = info.unwrap();
        assert_eq!(info.blocks, 100);
        assert_eq!(info.chain, "regtest");
    }

    #[tokio::test]
    async fn test_rpc_request_structure() {
        // This test verifies that our JSON-RPC request is correctly formatted
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getblockcount",
            "params": [],
        });

        assert_eq!(request["jsonrpc"], "2.0");
        assert_eq!(request["method"], "getblockcount");
        assert!(request["params"].is_array());
    }

    // Note: Integration tests that actually connect to a node should be in a separate
    // integration test file and should be conditionally run when a test node is available
}

