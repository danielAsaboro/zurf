use crate::{AddressBuilder, Result, RpcClient, SigningKey, TransactionBuilder, TransactionSigner, UtxoSelector, ZevError, SelectionStrategy};
use zebra_chain::transparent;

/// Complete transaction workflow from building to broadcasting
pub struct TransactionWorkflow {
    rpc_client: RpcClient,
}

/// Information about a UTXO being spent
pub struct UtxoInfo {
    pub txid: String,
    pub vout: u32,
    pub value: u64,
    pub script_pubkey: Vec<u8>,
}

impl TransactionWorkflow {
    /// Create a new transaction workflow
    pub fn new(rpc_client: RpcClient) -> Self {
        Self { rpc_client }
    }

    /// Build, sign, and broadcast a transparent transaction
    ///
    /// # Arguments
    /// * `to_address` - Recipient address
    /// * `amount` - Amount to send in zatoshis
    /// * `signing_key` - Private key for signing
    /// * `from_address` - Optional source address (if None, uses any wallet UTXO)
    /// * `change_address` - Optional change address (defaults to from_address)
    /// * `fee_per_kb` - Fee rate in zatoshis per kilobyte
    pub async fn send_transaction(
        &self,
        to_address: &str,
        amount: u64,
        signing_key: &SigningKey,
        from_address: Option<String>,
        change_address: Option<String>,
        fee_per_kb: u64,
    ) -> Result<String> {
        // Step 1: Build the unsigned transaction
        let utxo_selector = UtxoSelector::new(self.rpc_client.clone(), SelectionStrategy::SmallestFirst);

        let mut builder = utxo_selector
            .build_transaction(
                to_address,
                amount,
                from_address.clone(),
                change_address,
                fee_per_kb,
            )
            .await?;

        // Step 2: Get UTXO information for signing
        let utxos = self.fetch_utxo_info(from_address).await?;

        // Step 3: Build the unsigned transaction first
        let unsigned_tx = builder.build_v4()?;

        // Step 4: Sign each input
        let signed_tx = self.sign_transaction(&unsigned_tx, &utxos, signing_key)?;

        // Step 5: Serialize to hex
        let tx_hex = TransactionSigner::serialize_transaction(&signed_tx)?;

        // Step 6: Broadcast
        let txid = self.rpc_client.send_raw_transaction(&tx_hex).await?;

        Ok(txid)
    }

    /// Fetch UTXO information for signing
    async fn fetch_utxo_info(&self, address: Option<String>) -> Result<Vec<UtxoInfo>> {
        let utxos = if let Some(addr) = address {
            self.rpc_client.get_address_utxos(vec![addr]).await?
        } else {
            self.rpc_client.list_unspent(Some(1), None, None).await?
        };

        Ok(utxos
            .into_iter()
            .map(|utxo| UtxoInfo {
                txid: utxo.txid,
                vout: utxo.vout,
                value: utxo.satoshis as u64,
                script_pubkey: hex::decode(&utxo.scriptPubKey).unwrap_or_default(),
            })
            .collect())
    }

    /// Sign a transaction
    fn sign_transaction(
        &self,
        tx: &zebra_chain::transaction::Transaction,
        utxos: &[UtxoInfo],
        signing_key: &SigningKey,
    ) -> Result<zebra_chain::transaction::Transaction> {
        use zebra_chain::transaction::Transaction;

        match tx {
            Transaction::V4 {
                inputs,
                outputs,
                lock_time,
                expiry_height,
                ..
            } => {
                // Sign each input
                let mut signed_inputs = Vec::new();

                for (i, input) in inputs.iter().enumerate() {
                    match input {
                        transparent::Input::PrevOut {
                            outpoint,
                            sequence,
                            ..
                        } => {
                            // Find the corresponding UTXO
                            let utxo = utxos
                                .iter()
                                .find(|u| {
                                    u.txid == format!("{}", outpoint.hash)
                                        && u.vout == outpoint.index
                                })
                                .ok_or_else(|| {
                                    ZevError::Signing(format!(
                                        "UTXO not found for input {}",
                                        i
                                    ))
                                })?;

                            // Create script from UTXO
                            let prev_script =
                                transparent::Script::new(&utxo.script_pubkey);

                            // Sign the input
                            let signature_script =
                                TransactionSigner::create_p2pkh_signature_script(
                                    tx,
                                    i,
                                    signing_key,
                                    &prev_script,
                                    None,
                                )?;

                            signed_inputs.push(transparent::Input::PrevOut {
                                outpoint: *outpoint,
                                unlock_script: signature_script,
                                sequence: *sequence,
                            });
                        }
                        _ => signed_inputs.push(input.clone()),
                    }
                }

                Ok(Transaction::V4 {
                    inputs: signed_inputs,
                    outputs: outputs.clone(),
                    lock_time: *lock_time,
                    expiry_height: *expiry_height,
                    sapling_shielded_data: None,
                    joinsplit_data: None,
                })
            }
            _ => Err(ZevError::Signing(
                "Only V4 transactions supported for signing currently".to_string(),
            )),
        }
    }

    /// Build and sign a transaction without broadcasting
    ///
    /// Returns the hex-encoded signed transaction
    pub async fn build_and_sign_transaction(
        &self,
        to_address: &str,
        amount: u64,
        signing_key: &SigningKey,
        from_address: Option<String>,
        change_address: Option<String>,
        fee_per_kb: u64,
    ) -> Result<String> {
        // Build the unsigned transaction
        let utxo_selector = UtxoSelector::new(self.rpc_client.clone(), SelectionStrategy::SmallestFirst);

        let builder = utxo_selector
            .build_transaction(
                to_address,
                amount,
                from_address.clone(),
                change_address,
                fee_per_kb,
            )
            .await?;

        // Get UTXO information
        let utxos = self.fetch_utxo_info(from_address).await?;

        // Build unsigned transaction
        let unsigned_tx = builder.build_v4()?;

        // Sign the transaction
        let signed_tx = self.sign_transaction(&unsigned_tx, &utxos, signing_key)?;

        // Serialize to hex
        TransactionSigner::serialize_transaction(&signed_tx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_creation() {
        let rpc_client = RpcClient::from_url("http://localhost:18232".to_string());
        let workflow = TransactionWorkflow::new(rpc_client);
        // Just test that we can create it
        assert!(true);
    }
}
