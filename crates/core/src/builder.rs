use crate::{Result, ZevError};
use zebra_chain::{
    amount::Amount,
    block::Height,
    parameters::NetworkUpgrade,
    transaction::{Hash, LockTime, Transaction},
    transparent,
};

/// Transaction builder for creating Zcash transactions
pub struct TransactionBuilder {
    /// Transparent inputs
    inputs: Vec<TransparentInput>,
    /// Transparent outputs
    outputs: Vec<TransparentOutput>,
    /// Expiry height (required for v3+)
    expiry_height: Option<Height>,
    /// Lock time
    lock_time: LockTime,
}

/// Transparent input for building
pub struct TransparentInput {
    /// Previous transaction output point
    pub outpoint: transparent::OutPoint,
    /// Script signature (will be signed)
    pub script_sig: transparent::Script,
    /// Sequence number
    pub sequence: u32,
    /// Value from the previous output (for fee calculation)
    pub value: Option<u64>,
}

/// Transparent output for building
pub struct TransparentOutput {
    /// Value in zatoshis
    pub value: Amount<zebra_chain::amount::NonNegative>,
    /// Lock script (scriptPubKey)
    pub lock_script: transparent::Script,
}

impl TransactionBuilder {
    /// Create a new transaction builder
    pub fn new() -> Self {
        Self {
            inputs: Vec::new(),
            outputs: Vec::new(),
            expiry_height: None,
            lock_time: LockTime::unlocked(),
        }
    }

    /// Add a transparent input
    pub fn add_transparent_input(
        &mut self,
        outpoint: transparent::OutPoint,
        script_sig: transparent::Script,
        value: Option<u64>,
    ) -> Result<&mut Self> {
        self.inputs.push(TransparentInput {
            outpoint,
            script_sig,
            sequence: 0xFFFFFFFF, // Default to final sequence
            value,
        });
        Ok(self)
    }

    /// Add a transparent input from UTXO data
    pub fn add_utxo_input(
        &mut self,
        txid: &str,
        vout: u32,
        value: u64,
        _script_pubkey: &[u8],
    ) -> Result<&mut Self> {
        // Parse txid hex string
        let txid_bytes = hex::decode(txid)
            .map_err(|e| ZevError::Build(format!("Invalid txid hex: {}", e)))?;

        if txid_bytes.len() != 32 {
            return Err(ZevError::Build("Invalid txid length".to_string()));
        }

        // Convert to [u8; 32] array
        let mut hash_bytes = [0u8; 32];
        hash_bytes.copy_from_slice(&txid_bytes);

        // Create Hash from bytes - note: zebra-chain uses internal representation
        // We'll use the parse string method instead
        let hash: Hash = txid
            .parse()
            .map_err(|e| ZevError::Build(format!("Invalid txid format: {:?}", e)))?;

        let outpoint = transparent::OutPoint {
            hash,
            index: vout,
        };

        // Empty script sig - will be filled during signing
        let script_sig = transparent::Script::new(&[]);

        self.add_transparent_input(outpoint, script_sig, Some(value))
    }

    /// Add a transparent output
    pub fn add_transparent_output(
        &mut self,
        value: u64,
        lock_script: transparent::Script,
    ) -> Result<&mut Self> {
        let amount = Amount::try_from(value)
            .map_err(|e| ZevError::Build(format!("Invalid amount: {:?}", e)))?;

        self.outputs.push(TransparentOutput {
            value: amount,
            lock_script,
        });
        Ok(self)
    }

    /// Set expiry height
    pub fn set_expiry_height(&mut self, height: u32) -> &mut Self {
        self.expiry_height = Some(Height(height));
        self
    }

    /// Set lock time
    pub fn set_lock_time(&mut self, lock_time: u32) -> &mut Self {
        self.lock_time = LockTime::Height(Height(lock_time));
        self
    }

    /// Build a V4 transparent transaction
    ///
    /// Note: This is a simplified implementation. Full signing will be added later.
    pub fn build_v4(&self) -> Result<Transaction> {
        if self.inputs.is_empty() {
            return Err(ZevError::Build(
                "Transaction must have at least one input".to_string(),
            ));
        }

        if self.outputs.is_empty() {
            return Err(ZevError::Build(
                "Transaction must have at least one output".to_string(),
            ));
        }

        // Convert inputs to zebra-chain format
        let inputs: Vec<transparent::Input> = self
            .inputs
            .iter()
            .map(|input| {
                transparent::Input::PrevOut {
                    outpoint: input.outpoint,
                    unlock_script: input.script_sig.clone(),
                    sequence: input.sequence,
                }
            })
            .collect();

        // Convert outputs to zebra-chain format
        let outputs: Vec<transparent::Output> = self
            .outputs
            .iter()
            .map(|output| transparent::Output {
                value: output.value,
                lock_script: output.lock_script.clone(),
            })
            .collect();

        // Create V4 transaction without Sapling data (transparent-only)
        let tx = Transaction::V4 {
            inputs,
            outputs,
            lock_time: self.lock_time,
            expiry_height: self.expiry_height.unwrap_or(Height(0)),
            sapling_shielded_data: None,
            joinsplit_data: None,
        };

        Ok(tx)
    }

    /// Build a V5 transparent transaction
    pub fn build_v5(&self) -> Result<Transaction> {
        if self.inputs.is_empty() {
            return Err(ZevError::Build(
                "Transaction must have at least one input".to_string(),
            ));
        }

        if self.outputs.is_empty() {
            return Err(ZevError::Build(
                "Transaction must have at least one output".to_string(),
            ));
        }

        // Convert inputs to zebra-chain format
        let inputs: Vec<transparent::Input> = self
            .inputs
            .iter()
            .map(|input| {
                transparent::Input::PrevOut {
                    outpoint: input.outpoint,
                    unlock_script: input.script_sig.clone(),
                    sequence: input.sequence,
                }
            })
            .collect();

        // Convert outputs to zebra-chain format
        let outputs: Vec<transparent::Output> = self
            .outputs
            .iter()
            .map(|output| transparent::Output {
                value: output.value,
                lock_script: output.lock_script.clone(),
            })
            .collect();

        // Create V5 transaction without shielded data (transparent-only)
        let tx = Transaction::V5 {
            network_upgrade: NetworkUpgrade::Nu5, // Default to NU5 for V5 transactions
            inputs,
            outputs,
            lock_time: self.lock_time,
            expiry_height: self.expiry_height.unwrap_or(Height(0)),
            sapling_shielded_data: None,
            orchard_shielded_data: None,
        };

        Ok(tx)
    }

    /// Calculate the total input value (if known)
    pub fn input_value(&self) -> Option<u64> {
        let mut total = 0u64;
        for input in &self.inputs {
            if let Some(value) = input.value {
                total = total.checked_add(value)?;
            } else {
                return None; // If any input value is unknown, we can't calculate total
            }
        }
        Some(total)
    }

    /// Calculate the total output value
    pub fn output_value(&self) -> u64 {
        self.outputs.iter().map(|o| u64::from(o.value)).sum()
    }

    /// Calculate the transaction fee (if input values are known)
    pub fn fee(&self) -> Option<u64> {
        self.input_value().map(|input| {
            let output = self.output_value();
            input.saturating_sub(output)
        })
    }

    /// Estimate transaction size in bytes
    pub fn estimate_size(&self) -> usize {
        // Rough estimation:
        // - Version: 4 bytes
        // - Input count: 1-9 bytes (compact size)
        // - Each input: ~150 bytes (outpoint 36 + script ~110 + sequence 4)
        // - Output count: 1-9 bytes (compact size)
        // - Each output: ~34 bytes (value 8 + script ~26)
        // - Lock time: 4 bytes
        // - Expiry height (v4+): 4 bytes

        let base_size = 4 + 1 + 1 + 4 + 4; // version + input_count + output_count + locktime + expiry
        let input_size = self.inputs.len() * 150;
        let output_size = self.outputs.len() * 34;

        base_size + input_size + output_size
    }

    /// Calculate recommended fee based on size
    /// Default: 1000 zatoshis per 1000 bytes (0.00001 ZEC/kB)
    pub fn calculate_fee(&self, zatoshis_per_kb: u64) -> u64 {
        let size = self.estimate_size();
        let kb = (size + 999) / 1000; // Round up to next KB
        kb as u64 * zatoshis_per_kb
    }

    /// Validate that inputs >= outputs + fee
    pub fn validate(&self) -> Result<()> {
        let input_val = self.input_value()
            .ok_or_else(|| ZevError::Build("Cannot validate: input values unknown".to_string()))?;
        let output_val = self.output_value();

        if input_val < output_val {
            return Err(ZevError::Build(format!(
                "Insufficient funds: inputs {} < outputs {}",
                input_val, output_val
            )));
        }

        let fee = input_val - output_val;
        let estimated_fee = self.calculate_fee(1000);

        if fee < estimated_fee / 2 {
            return Err(ZevError::Build(format!(
                "Fee too low: {} zatoshis (recommended: {} zatoshis)",
                fee, estimated_fee
            )));
        }

        Ok(())
    }

    /// Get number of inputs
    pub fn input_count(&self) -> usize {
        self.inputs.len()
    }

    /// Get number of outputs
    pub fn output_count(&self) -> usize {
        self.outputs.len()
    }

    /// Clear all inputs and outputs
    pub fn clear(&mut self) {
        self.inputs.clear();
        self.outputs.clear();
    }
}

impl Default for TransactionBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_creation() {
        let builder = TransactionBuilder::new();
        assert_eq!(builder.inputs.len(), 0);
        assert_eq!(builder.outputs.len(), 0);
    }

    #[test]
    fn test_output_value_calculation() {
        let mut builder = TransactionBuilder::new();

        // Create a simple lock script (P2PKH example)
        let lock_script = transparent::Script::new(&[0x76, 0xa9, 0x14]); // OP_DUP OP_HASH160 ...

        builder
            .add_transparent_output(100_000, lock_script.clone())
            .unwrap();
        builder
            .add_transparent_output(200_000, lock_script)
            .unwrap();

        assert_eq!(builder.output_value(), 300_000);
    }
}
