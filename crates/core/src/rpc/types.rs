use serde::{Deserialize, Deserializer, Serialize};

// Custom deserializer for chainwork that handles both string and integer
fn deserialize_chainwork<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::Error;
    let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
    match value {
        serde_json::Value::String(s) => Ok(s),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        _ => Err(Error::custom("expected string or number for chainwork")),
    }
}

/// Response from `getblockchaininfo`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainInfo {
    pub chain: String,
    pub blocks: u64,
    pub headers: u64,
    pub bestblockhash: String,
    pub difficulty: f64,
    pub verificationprogress: f64,
    #[serde(deserialize_with = "deserialize_chainwork")]
    pub chainwork: String,
    #[serde(rename = "size_on_disk")]
    pub size_on_disk: Option<u64>,
    pub commitments: u64,
    pub valuePools: Vec<ValuePool>,
    #[serde(default)]
    pub softforks: Option<serde_json::Value>,
    pub upgrades: serde_json::Value,
    pub consensus: ConsensusInfo,
}

/// Value pool information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValuePool {
    pub id: String,
    pub chainValue: f64,
    pub chainValueZat: i64,
    #[serde(default)]
    pub valueDelta: f64,
    #[serde(default)]
    pub valueDeltaZat: i64,
}

/// Consensus branch information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusInfo {
    pub chaintip: String,
    pub nextblock: String,
}

/// Response from `getinfo`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInfo {
    pub version: u32,
    pub subversion: String,
    pub protocolversion: u32,
    #[serde(default)]
    pub localservices: String,
    pub timeoffset: i64,
    pub connections: u32,
    pub networks: Vec<NetworkDetails>,
    pub relayfee: f64,
    #[serde(default)]
    pub localaddresses: Vec<serde_json::Value>,
    #[serde(default)]
    pub warnings: String,
}

/// Network details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkDetails {
    pub name: String,
    pub limited: bool,
    pub reachable: bool,
    pub proxy: String,
    pub proxy_randomize_credentials: bool,
}

/// UTXO information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Utxo {
    pub txid: String,
    pub vout: u32,
    pub address: String,
    pub scriptPubKey: String,
    pub amount: f64,
    pub satoshis: i64,
    pub height: u64,
    pub confirmations: u64,
}

/// Address balance information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressBalance {
    pub balance: i64,
    pub received: i64,
}

/// Block information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub hash: String,
    pub confirmations: i64,
    pub height: u64,
    pub version: u32,
    #[serde(rename = "merkleroot")]
    pub merkle_root: String,
    #[serde(rename = "finalsaplingroot")]
    pub final_sapling_root: Option<String>,
    pub tx: Vec<String>,
    pub time: u64,
    pub nonce: String,
    pub bits: String,
    pub difficulty: f64,
    #[serde(rename = "previousblockhash")]
    pub previous_block_hash: Option<String>,
    #[serde(rename = "nextblockhash")]
    pub next_block_hash: Option<String>,
}

/// Transaction information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcTransaction {
    pub txid: String,
    pub overwintered: bool,
    pub version: u32,
    #[serde(rename = "versiongroupid")]
    pub version_group_id: Option<String>,
    pub locktime: u32,
    #[serde(rename = "expiryheight")]
    pub expiry_height: Option<u64>,
    pub vin: Vec<TxInput>,
    pub vout: Vec<TxOutput>,
    #[serde(rename = "vjoinsplit")]
    pub v_joinsplit: Option<Vec<serde_json::Value>>,
    #[serde(rename = "vShieldedSpend")]
    pub v_shielded_spend: Option<Vec<serde_json::Value>>,
    #[serde(rename = "vShieldedOutput")]
    pub v_shielded_output: Option<Vec<serde_json::Value>>,
    #[serde(rename = "valueBalance")]
    pub value_balance: Option<f64>,
    pub hex: Option<String>,
    pub blockhash: Option<String>,
    pub confirmations: Option<i64>,
    pub time: Option<u64>,
    pub blocktime: Option<u64>,
}

/// Transaction input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxInput {
    pub txid: Option<String>,
    pub vout: Option<u32>,
    #[serde(rename = "scriptSig")]
    pub script_sig: Option<ScriptSig>,
    pub sequence: Option<u32>,
    pub coinbase: Option<String>,
}

/// Script signature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptSig {
    pub asm: String,
    pub hex: String,
}

/// Transaction output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxOutput {
    pub value: f64,
    #[serde(rename = "valueZat")]
    pub value_zat: i64,
    pub n: u32,
    #[serde(rename = "scriptPubKey")]
    pub script_pub_key: ScriptPubKey,
}

/// Script public key
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptPubKey {
    pub asm: String,
    pub hex: String,
    #[serde(rename = "reqSigs")]
    pub req_sigs: Option<u32>,
    #[serde(rename = "type")]
    pub type_: String,
    pub addresses: Option<Vec<String>>,
}

/// Mining info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiningInfo {
    pub blocks: u64,
    #[serde(rename = "currentblocksize")]
    pub current_block_size: Option<u64>,
    #[serde(rename = "currentblocktx")]
    pub current_block_tx: Option<u64>,
    pub difficulty: f64,
    pub errors: String,
    #[serde(rename = "genproclimit")]
    pub gen_proc_limit: Option<i32>,
    #[serde(rename = "localsolps")]
    pub local_solps: Option<f64>,
    #[serde(rename = "networksolps")]
    pub network_solps: f64,
    #[serde(rename = "networkhashps")]
    pub network_hashps: Option<f64>,
    pub pooledtx: u32,
    pub testnet: bool,
    pub chain: String,
    pub generate: Option<bool>,
}

/// Peer information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub id: u32,
    pub addr: String,
    #[serde(rename = "addrlocal")]
    pub addr_local: Option<String>,
    pub services: String,
    #[serde(rename = "lastsend")]
    pub last_send: u64,
    #[serde(rename = "lastrecv")]
    pub last_recv: u64,
    #[serde(rename = "bytessent")]
    pub bytes_sent: u64,
    #[serde(rename = "bytesrecv")]
    pub bytes_recv: u64,
    #[serde(rename = "conntime")]
    pub conn_time: u64,
    #[serde(rename = "timeoffset")]
    pub time_offset: i64,
    pub version: u32,
    pub subver: String,
    pub inbound: bool,
    #[serde(rename = "startingheight")]
    pub starting_height: i64,
    #[serde(rename = "banscore")]
    pub ban_score: u32,
    #[serde(rename = "synced_headers")]
    pub synced_headers: Option<i64>,
    #[serde(rename = "synced_blocks")]
    pub synced_blocks: Option<i64>,
}
