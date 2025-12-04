use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use chrono::Utc;
use uuid::Uuid;
use zev_core::TransactionParser;

use crate::{error::{ApiResult, AppError}, AddressRecord, AddressType, AppState};

mod address_gen;
use address_gen::AddressGenerator;

//
// Network Status Route
//

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkStatusResponse {
    pub node_status: NodeStatus,
    pub shielded_pools: ShieldedPools,
    pub recent_transactions: Vec<RecentTransaction>,
    pub blocks: Vec<BlockInfo>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeStatus {
    pub connected: bool,
    pub block_height: u64,
    pub peers: usize,
    pub sync: u32,
    pub mempool_size: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShieldedPools {
    pub sapling: f64,
    pub orchard: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentTransaction {
    pub txid: String,
    #[serde(rename = "type")]
    pub tx_type: String,
    pub amount: f64,
    pub timestamp: i64,
    pub confirmations: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockInfo {
    pub height: u64,
    pub timestamp: i64,
    pub tx_count: usize,
    pub size: usize,
}

pub async fn network_status(
    State(state): State<AppState>,
) -> ApiResult<Json<NetworkStatusResponse>> {
    tracing::info!("Fetching network status");

    // Get blockchain info
    let blockchain_info = state
        .rpc_client
        .get_blockchain_info()
        .await
        .map_err(AppError::Rpc)?;

    // Get peer info
    let peers = state
        .rpc_client
        .get_peer_info()
        .await
        .map_err(AppError::Rpc)?;

    // Get mempool (not yet implemented in RpcClient, using empty for now)
    let mempool: Vec<String> = Vec::new();

    // Extract value pools (sapling and orchard)
    let sapling_value = blockchain_info
        .valuePools
        .iter()
        .find(|p| p.id == "sapling")
        .map(|p| p.chainValue)
        .unwrap_or(0.0);

    let orchard_value = blockchain_info
        .valuePools
        .iter()
        .find(|p| p.id == "orchard")
        .map(|p| p.chainValue)
        .unwrap_or(0.0);

    // Get recent blocks (last 10)
    let current_height = blockchain_info.blocks;
    let mut blocks = Vec::new();
    let start_height = current_height.saturating_sub(9);

    for height in start_height..=current_height {
        if let Ok(block_hash) = state.rpc_client.get_block_hash(height).await {
            if let Ok(block) = state.rpc_client.get_block(&block_hash, Some(1)).await {
                blocks.push(BlockInfo {
                    height,
                    timestamp: (block.time * 1000) as i64, // Convert to ms
                    tx_count: block.tx.len(),
                    size: 0, // Size not available in basic block info
                });
            }
        }
    }

    // Get recent transactions from mempool (up to 10)
    let mut recent_txs = Vec::new();
    for txid in mempool.iter().take(10) {
        if let Ok(tx) = state.rpc_client.get_raw_transaction(txid, true).await {
            recent_txs.push(RecentTransaction {
                txid: txid.to_string(),
                tx_type: determine_tx_type(&tx),
                amount: calculate_tx_amount(&tx),
                timestamp: Utc::now().timestamp() * 1000,
                confirmations: tx.confirmations.unwrap_or(0) as u32,
            });
        }
    }

    Ok(Json(NetworkStatusResponse {
        node_status: NodeStatus {
            connected: true,
            block_height: blockchain_info.blocks,
            peers: peers.len(),
            sync: (blockchain_info.verificationprogress * 100.0) as u32,
            mempool_size: mempool.len(),
        },
        shielded_pools: ShieldedPools {
            sapling: sapling_value,
            orchard: orchard_value,
        },
        recent_transactions: recent_txs,
        blocks,
    }))
}

//
// Transaction Decode Route
//

#[derive(Debug, Deserialize)]
pub struct DecodeRequest {
    pub input: String,
}

pub async fn decode_transaction(
    State(state): State<AppState>,
    Json(payload): Json<DecodeRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    tracing::info!("Decoding transaction: {}", payload.input);

    // Check if input is a txid (64 hex characters) or raw hex
    let tx_hex = if payload.input.len() == 64
        && payload.input.chars().all(|c| c.is_ascii_hexdigit())
    {
        // It's a txid, fetch from node
        tracing::debug!("Input is txid, fetching from node");
        state
            .rpc_client
            .get_raw_transaction_hex(&payload.input)
            .await
            .map_err(AppError::Rpc)?
    } else {
        // It's raw hex
        tracing::debug!("Input is raw hex, parsing directly");
        payload.input
    };

    // Parse transaction
    let parsed_tx = TransactionParser::parse_hex(&tx_hex)
        .map_err(|e| AppError::TransactionParse(e.to_string()))?;

    // Serialize to JSON
    let json_value = serde_json::to_value(&parsed_tx)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(json_value))
}

//
// Address List Route
//

#[derive(Debug, Serialize)]
pub struct AddressesResponse {
    pub addresses: Vec<AddressRecord>,
}

pub async fn list_addresses(
    State(state): State<AppState>,
) -> ApiResult<Json<AddressesResponse>> {
    tracing::info!("Listing addresses");

    let store = state.address_store.read().await;
    let addresses: Vec<AddressRecord> = store.values().cloned().collect();

    Ok(Json(AddressesResponse { addresses }))
}

//
// Address Generate Route
//

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateAddressRequest {
    #[serde(rename = "type")]
    pub address_type: String,
    pub label: String,
}

pub async fn generate_address(
    State(state): State<AppState>,
    Json(payload): Json<GenerateAddressRequest>,
) -> ApiResult<Json<AddressRecord>> {
    tracing::info!(
        "Generating {} address with label: {}",
        payload.address_type,
        payload.label
    );

    // Parse address type
    let addr_type: AddressType = payload
        .address_type
        .parse()
        .map_err(|e| AppError::InvalidInput(e))?;

    // Generate address
    let address = AddressGenerator::generate(addr_type)
        .map_err(|e| AppError::AddressGeneration(e.to_string()))?;

    // Create record
    let record = AddressRecord {
        id: Uuid::new_v4().to_string(),
        address,
        label: payload.label,
        address_type: addr_type,
        balance: 0.0,
        created_at: Utc::now(),
        tags: vec![addr_type.to_string()],
    };

    // Store in address book
    state
        .address_store
        .write()
        .await
        .insert(record.id.clone(), record.clone());

    tracing::info!("Generated address: {} ({})", record.address, record.id);

    Ok(Json(record))
}

//
// Address Delete Route
//

#[derive(Debug, Serialize)]
pub struct DeleteResponse {
    pub success: bool,
    pub id: String,
}

pub async fn delete_address(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<DeleteResponse>> {
    tracing::info!("Deleting address: {}", id);

    let mut store = state.address_store.write().await;

    if store.remove(&id).is_some() {
        Ok(Json(DeleteResponse {
            success: true,
            id,
        }))
    } else {
        Err(AppError::AddressNotFound(id))
    }
}

//
// Transaction History Route
//

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionHistoryResponse {
    pub transactions: Vec<HistoricalTransaction>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoricalTransaction {
    pub txid: String,
    #[serde(rename = "type")]
    pub tx_type: String,
    pub direction: String,
    pub amount: f64,
    pub timestamp: i64,
    pub confirmations: u32,
    pub block_height: Option<u64>,
    pub memo: Option<String>,
}

pub async fn transaction_history(
    State(state): State<AppState>,
) -> ApiResult<Json<TransactionHistoryResponse>> {
    tracing::info!("Fetching transaction history");

    // For now, return empty - would need to query wallet or address index
    // In a full implementation, this would query the node's transaction index
    // or maintain our own database of watched addresses

    // Try to get some recent transactions from the blockchain as a demo
    let mut transactions = Vec::new();

    // Get last few blocks and extract transactions
    if let Ok(blockchain_info) = state.rpc_client.get_blockchain_info().await {
        let current_height = blockchain_info.blocks;
        let start_height = current_height.saturating_sub(5);

        for height in start_height..=current_height {
            if let Ok(block_hash) = state.rpc_client.get_block_hash(height).await {
                if let Ok(block) = state.rpc_client.get_block(&block_hash, Some(1)).await {
                    for txid in block.tx.iter().take(3) {
                        // Limit to 3 per block
                        if let Ok(tx) = state.rpc_client.get_raw_transaction(txid, true).await {
                            transactions.push(HistoricalTransaction {
                                txid: txid.clone(),
                                tx_type: determine_tx_type(&tx),
                                direction: "received".to_string(), // Default for demo
                                amount: calculate_tx_amount(&tx),
                                timestamp: (block.time * 1000) as i64,
                                confirmations: tx.confirmations.unwrap_or(0) as u32,
                                block_height: Some(height),
                                memo: None,
                            });
                        }
                    }
                }
            }
        }
    }

    Ok(Json(TransactionHistoryResponse { transactions }))
}

//
// Helper functions
//

fn determine_tx_type(tx: &zev_core::rpc::RpcTransaction) -> String {
    // Simple heuristic: check for shielded components
    let has_shielded = tx.v_joinsplit.as_ref().map(|v| !v.is_empty()).unwrap_or(false)
        || tx.v_shielded_spend.as_ref().map(|v| !v.is_empty()).unwrap_or(false)
        || tx.v_shielded_output.as_ref().map(|v| !v.is_empty()).unwrap_or(false);

    let has_transparent = !tx.vin.is_empty() || !tx.vout.is_empty();

    match (has_transparent, has_shielded) {
        (true, true) => "mixed".to_string(),
        (false, true) => "shielded".to_string(),
        _ => "transparent".to_string(),
    }
}

fn calculate_tx_amount(tx: &zev_core::rpc::RpcTransaction) -> f64 {
    // Sum up transparent outputs as a simple approximation
    tx.vout
        .iter()
        .map(|output| output.value)
        .sum::<f64>()
}
