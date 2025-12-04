use crate::{AddressBuilder, Result, RpcClient, TransactionBuilder, ZevError};

/// UTXO selection strategies
pub enum SelectionStrategy {
    /// Select smallest UTXOs first (minimize change)
    SmallestFirst,
    /// Select largest UTXOs first (minimize inputs)
    LargestFirst,
    /// Select UTXOs in order received
    FirstMatch,
}

/// Selected UTXO for transaction building
#[derive(Debug, Clone)]
pub struct SelectedUtxo {
    pub txid: String,
    pub vout: u32,
    pub value: u64,
    pub script_pubkey: Vec<u8>,
    pub address: Option<String>,
}

/// UTXO selector for building transactions
pub struct UtxoSelector {
    rpc_client: RpcClient,
    strategy: SelectionStrategy,
}

impl UtxoSelector {
    /// Create a new UTXO selector
    pub fn new(rpc_client: RpcClient, strategy: SelectionStrategy) -> Self {
        Self {
            rpc_client,
            strategy,
        }
    }

    /// Select UTXOs for a transaction
    ///
    /// Returns selected UTXOs and total value selected
    pub async fn select_utxos(
        &self,
        target_amount: u64,
        fee: u64,
        from_address: Option<String>,
    ) -> Result<(Vec<SelectedUtxo>, u64)> {
        // Fetch available UTXOs
        let utxos = if let Some(addr) = from_address {
            // Get UTXOs for specific address
            self.rpc_client
                .get_address_utxos(vec![addr.clone()])
                .await?
        } else {
            // Get all wallet UTXOs
            self.rpc_client.list_unspent(Some(1), None, None).await?
        };

        if utxos.is_empty() {
            return Err(ZevError::Build(
                "No UTXOs available for transaction".to_string(),
            ));
        }

        // Convert RPC UTXOs to SelectedUtxo
        let mut available_utxos: Vec<SelectedUtxo> = utxos
            .into_iter()
            .map(|utxo| SelectedUtxo {
                txid: utxo.txid,
                vout: utxo.vout,
                value: utxo.satoshis as u64,
                script_pubkey: hex::decode(&utxo.scriptPubKey).unwrap_or_default(),
                address: Some(utxo.address),
            })
            .collect();

        // Sort based on strategy
        match self.strategy {
            SelectionStrategy::SmallestFirst => {
                available_utxos.sort_by_key(|u| u.value);
            }
            SelectionStrategy::LargestFirst => {
                available_utxos.sort_by_key(|u| std::cmp::Reverse(u.value));
            }
            SelectionStrategy::FirstMatch => {
                // Keep original order
            }
        }

        // Select UTXOs until we have enough
        let required_amount = target_amount + fee;
        let mut selected = Vec::new();
        let mut total_selected = 0u64;

        for utxo in available_utxos {
            selected.push(utxo.clone());
            total_selected += utxo.value;

            if total_selected >= required_amount {
                break;
            }
        }

        if total_selected < required_amount {
            return Err(ZevError::Build(format!(
                "Insufficient funds: have {} zatoshis, need {} zatoshis (including fee)",
                total_selected, required_amount
            )));
        }

        Ok((selected, total_selected))
    }

    /// Build a transparent transaction with automatic UTXO selection
    ///
    /// This is a high-level helper that:
    /// 1. Selects appropriate UTXOs
    /// 2. Creates the transaction with inputs and outputs
    /// 3. Adds change output if needed
    /// 4. Returns the builder ready for signing
    pub async fn build_transaction(
        &self,
        to_address: &str,
        amount: u64,
        from_address: Option<String>,
        change_address: Option<String>,
        fee_per_kb: u64,
    ) -> Result<TransactionBuilder> {
        let mut builder = TransactionBuilder::new();

        // Estimate fee (will be refined after adding inputs)
        let estimated_fee = 1000 * fee_per_kb / 1000; // Start with 1KB estimate

        // Select UTXOs
        let (selected_utxos, total_input) = self
            .select_utxos(amount, estimated_fee, from_address.clone())
            .await?;

        // Add inputs to builder
        for utxo in &selected_utxos {
            builder.add_utxo_input(&utxo.txid, utxo.vout, utxo.value, &utxo.script_pubkey)?;
        }

        // Add recipient output
        let to_script = AddressBuilder::create_script_from_address(to_address)?;
        builder.add_transparent_output(amount, to_script)?;

        // Calculate actual fee based on transaction size
        let actual_fee = builder.calculate_fee(fee_per_kb);

        // Calculate change
        let total_output = amount + actual_fee;
        if total_input < total_output {
            return Err(ZevError::Build(format!(
                "Insufficient funds after fee calculation: have {}, need {}",
                total_input, total_output
            )));
        }

        let change = total_input - total_output;

        // Add change output if significant
        if change > 1000 {
            // Only add change if > 1000 zatoshis (dust threshold)
            let change_addr = change_address
                .or(from_address)
                .ok_or_else(|| {
                    ZevError::Build(
                        "Change address required when UTXO value exceeds amount + fee".to_string(),
                    )
                })?;

            let change_script = AddressBuilder::create_script_from_address(&change_addr)?;
            builder.add_transparent_output(change, change_script)?;
        }

        // Set expiry height (20 blocks from now)
        // In production, get current height from RPC
        let current_height = self
            .rpc_client
            .get_block_count()
            .await
            .unwrap_or(1_000_000);
        builder.set_expiry_height((current_height + 20) as u32);

        // Validate the transaction
        builder.validate()?;

        Ok(builder)
    }

    /// Estimate fee for a transaction
    pub async fn estimate_transaction_fee(
        &self,
        to_address: &str,
        amount: u64,
        _from_address: Option<String>,
        fee_per_kb: u64,
    ) -> Result<u64> {
        // Build a dummy transaction to estimate size
        let mut builder = TransactionBuilder::new();

        // Estimate with 2 inputs (average)
        for i in 0..2 {
            let dummy_txid = format!("{:064x}", i);
            builder.add_utxo_input(&dummy_txid, 0, amount / 2, &[])?;
        }

        // Add output
        let to_script = AddressBuilder::create_script_from_address(to_address)?;
        builder.add_transparent_output(amount, to_script)?;

        // Add change output (assume we need one)
        builder.add_transparent_output(
            1000,
            AddressBuilder::create_script_from_address(to_address)?,
        )?;

        Ok(builder.calculate_fee(fee_per_kb))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selection_strategy() {
        let mut utxos = vec![
            SelectedUtxo {
                txid: "tx1".to_string(),
                vout: 0,
                value: 1000,
                script_pubkey: vec![],
                address: None,
            },
            SelectedUtxo {
                txid: "tx2".to_string(),
                vout: 0,
                value: 5000,
                script_pubkey: vec![],
                address: None,
            },
            SelectedUtxo {
                txid: "tx3".to_string(),
                vout: 0,
                value: 3000,
                script_pubkey: vec![],
                address: None,
            },
        ];

        // Test SmallestFirst
        utxos.sort_by_key(|u| u.value);
        assert_eq!(utxos[0].value, 1000);
        assert_eq!(utxos[2].value, 5000);

        // Test LargestFirst
        utxos.sort_by_key(|u| std::cmp::Reverse(u.value));
        assert_eq!(utxos[0].value, 5000);
        assert_eq!(utxos[2].value, 1000);
    }

    #[test]
    fn test_selected_utxo_creation() {
        let utxo = SelectedUtxo {
            txid: "abc123".to_string(),
            vout: 1,
            value: 100000,
            script_pubkey: vec![0x76, 0xa9],
            address: Some("t1Test".to_string()),
        };

        assert_eq!(utxo.txid, "abc123");
        assert_eq!(utxo.vout, 1);
        assert_eq!(utxo.value, 100000);
    }
}
