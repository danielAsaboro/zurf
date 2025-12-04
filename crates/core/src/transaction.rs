use crate::{Result, ZevError};
use hex;
use zebra_chain::{
    serialization::ZcashDeserializeInto,
    transaction::Transaction,
};
use zev_types::{
    OrchardAction, ParsedTransaction, SaplingOutput, SaplingSpend, TransparentInput,
    TransparentOutput,
};

/// Transaction parser using zebra-chain
pub struct TransactionParser;

impl TransactionParser {
    /// Parse a transaction from hex string
    pub fn parse_hex(hex_str: &str) -> Result<ParsedTransaction> {
        // Remove 0x prefix if present
        let hex_clean = hex_str.trim_start_matches("0x");

        // Decode hex to bytes
        let tx_bytes = hex::decode(hex_clean)
            .map_err(|e| ZevError::Parse(format!("Invalid hex: {}", e)))?;

        Self::parse_bytes(&tx_bytes)
    }

    /// Parse a transaction from bytes
    pub fn parse_bytes(bytes: &[u8]) -> Result<ParsedTransaction> {
        // Parse transaction using zebra-chain
        let tx: Transaction = bytes
            .zcash_deserialize_into()
            .map_err(|e| ZevError::Parse(format!("Failed to parse transaction: {:?}", e)))?;

        // Get version
        let version = Self::extract_version(&tx);

        // Calculate TXID
        let txid = format!("{}", tx.hash());

        // Extract all transaction components
        let transparent_inputs = Self::extract_transparent_inputs(&tx);
        let transparent_outputs = Self::extract_transparent_outputs(&tx);
        let (sapling_spends, sapling_outputs) = Self::extract_sapling_data(&tx);
        let orchard_actions = Self::extract_orchard_actions(&tx);

        // Get expiry height and lock time
        let (expiry_height, lock_time) = Self::extract_metadata(&tx);

        Ok(ParsedTransaction {
            txid,
            version,
            transparent_inputs,
            transparent_outputs,
            sapling_spends,
            sapling_outputs,
            orchard_actions,
            fee: None, // Fee calculation requires input values (from previous transactions)
            expiry_height,
            lock_time,
        })
    }

    /// Extract version from transaction
    fn extract_version(tx: &Transaction) -> u32 {
        match tx {
            Transaction::V1 { .. } => 1,
            Transaction::V2 { .. } => 2,
            Transaction::V3 { .. } => 3,
            Transaction::V4 { .. } => 4,
            Transaction::V5 { .. } => 5,
        }
    }

    /// Extract transparent inputs from transaction
    fn extract_transparent_inputs(tx: &Transaction) -> Vec<TransparentInput> {
        let inputs = match tx {
            Transaction::V1 { inputs, .. }
            | Transaction::V2 { inputs, .. }
            | Transaction::V3 { inputs, .. }
            | Transaction::V4 { inputs, .. }
            | Transaction::V5 { inputs, .. } => inputs,
        };

        inputs
            .iter()
            .filter_map(|input| {
                // Only extract PrevOut inputs, skip coinbase
                match input {
                    zebra_chain::transparent::Input::PrevOut {
                        outpoint,
                        unlock_script,
                        sequence,
                    } => Some(TransparentInput {
                        prev_txid: format!("{}", outpoint.hash),
                        prev_vout: outpoint.index,
                        script_sig: hex::encode(unlock_script.as_raw_bytes()),
                        sequence: *sequence,
                        value: None, // Would need to fetch previous transaction
                    }),
                    zebra_chain::transparent::Input::Coinbase { .. } => None, // Skip coinbase inputs
                }
            })
            .collect()
    }

    /// Extract transparent outputs from transaction
    fn extract_transparent_outputs(tx: &Transaction) -> Vec<TransparentOutput> {
        let outputs = match tx {
            Transaction::V1 { outputs, .. }
            | Transaction::V2 { outputs, .. }
            | Transaction::V3 { outputs, .. }
            | Transaction::V4 { outputs, .. }
            | Transaction::V5 { outputs, .. } => outputs,
        };

        outputs
            .iter()
            .map(|output| TransparentOutput {
                value: u64::from(output.value),
                script_pubkey: hex::encode(output.lock_script.as_raw_bytes()),
                address: None, // Would need to decode script_pubkey
            })
            .collect()
    }

    /// Extract Sapling spends and outputs from transaction
    fn extract_sapling_data(tx: &Transaction) -> (Vec<SaplingSpend>, Vec<SaplingOutput>) {
        match tx {
            Transaction::V4 {
                sapling_shielded_data: Some(data),
                ..
            } => {
                let spends = data
                    .spends()
                    .map(|spend| SaplingSpend {
                        nullifier: format!("{:?}", spend.nullifier), // Use Debug format
                        anchor: format!("{:?}", spend.per_spend_anchor), // Use Debug format
                        cv: format!("{:?}", spend.cv), // Use Debug format
                        rk: format!("{:?}", spend.rk), // Use Debug format
                        proof: format!("{:?}", spend.zkproof), // Use Debug format
                    })
                    .collect();

                let outputs = data
                    .outputs()
                    .map(|output| SaplingOutput {
                        cv: format!("{:?}", output.cv),
                        cmu: format!("{:?}", output.cm_u),
                        ephemeral_key: format!("{:?}", output.ephemeral_key),
                        enc_ciphertext: format!("{:?}", output.enc_ciphertext),
                        out_ciphertext: format!("{:?}", output.out_ciphertext),
                        proof: format!("{:?}", output.zkproof),
                        decrypted_note: None, // Would need viewing key to decrypt
                    })
                    .collect();

                (spends, outputs)
            }
            Transaction::V5 {
                sapling_shielded_data: Some(data),
                ..
            } => {
                let spends = data
                    .spends()
                    .map(|spend| SaplingSpend {
                        nullifier: format!("{:?}", spend.nullifier), // Use Debug format
                        anchor: format!("{:?}", spend.per_spend_anchor), // Use Debug format
                        cv: format!("{:?}", spend.cv),
                        rk: format!("{:?}", spend.rk),
                        proof: format!("{:?}", spend.zkproof),
                    })
                    .collect();

                let outputs = data
                    .outputs()
                    .map(|output| SaplingOutput {
                        cv: format!("{:?}", output.cv),
                        cmu: format!("{:?}", output.cm_u),
                        ephemeral_key: format!("{:?}", output.ephemeral_key),
                        enc_ciphertext: format!("{:?}", output.enc_ciphertext),
                        out_ciphertext: format!("{:?}", output.out_ciphertext),
                        proof: format!("{:?}", output.zkproof),
                        decrypted_note: None, // Would need viewing key to decrypt
                    })
                    .collect();

                (spends, outputs)
            }
            _ => (vec![], vec![]),
        }
    }

    /// Extract Orchard actions from transaction
    fn extract_orchard_actions(tx: &Transaction) -> Vec<OrchardAction> {
        let orchard_data = match tx {
            Transaction::V5 {
                orchard_shielded_data: Some(data),
                ..
            } => Some(data),
            _ => None,
        };

        if let Some(data) = orchard_data {
            data.actions()
                .map(|action| OrchardAction {
                    nullifier: format!("{:?}", action.nullifier),
                    cmx: format!("{:?}", action.cm_x),
                    ephemeral_key: format!("{:?}", action.ephemeral_key),
                    enc_ciphertext: format!("{:?}", action.enc_ciphertext),
                    out_ciphertext: format!("{:?}", action.out_ciphertext),
                    cv_net: format!("{:?}", action.cv),
                    decrypted_note: None, // Would need viewing key to decrypt
                })
                .collect()
        } else {
            vec![]
        }
    }

    /// Extract metadata (expiry height, lock time)
    fn extract_metadata(tx: &Transaction) -> (Option<u32>, u32) {
        match tx {
            Transaction::V1 { .. } | Transaction::V2 { .. } => {
                // V1/V2 transactions don't have expiry height
                (None, 0)
            }
            Transaction::V3 {
                expiry_height,
                ..
            }
            | Transaction::V4 {
                expiry_height,
                ..
            }
            | Transaction::V5 {
                expiry_height,
                ..
            } => {
                // Convert Height to u32 by accessing inner value
                let expiry = expiry_height.0;
                (Some(expiry), 0)  // Simplified: lock_time parsing is complex, skip for now
            }
        }
    }

    /// Get transaction type from version
    pub fn get_tx_type(version: u32) -> &'static str {
        // Zcash transaction versions:
        // 1-2: Transparent only
        // 3: Overwinter
        // 4: Sapling
        // 5: NU5 (Orchard)
        match version {
            1 | 2 => "Transparent",
            3 => "Overwinter",
            4 => "Sapling (v4)",
            5 => "NU5 (v5 with Orchard)",
            _ if version >= 0x80000000 => "Unknown (Overwinter flag set)",
            _ => "Unknown",
        }
    }
}

/// Address utilities
pub struct AddressUtils;

impl AddressUtils {
    /// Validate a Zcash address
    pub fn validate(address: &str) -> Result<AddressInfo> {
        // Basic validation based on prefix
        let info = if address.starts_with("t1") {
            AddressInfo {
                valid: true,
                address_type: "Transparent P2PKH".to_string(),
                network: "Mainnet".to_string(),
                pool: None,
            }
        } else if address.starts_with("t3") {
            AddressInfo {
                valid: true,
                address_type: "Transparent P2SH".to_string(),
                network: "Mainnet".to_string(),
                pool: None,
            }
        } else if address.starts_with("zs1") {
            AddressInfo {
                valid: true,
                address_type: "Shielded Sapling".to_string(),
                network: "Mainnet".to_string(),
                pool: Some("Sapling".to_string()),
            }
        } else if address.starts_with("ztestsapling") {
            AddressInfo {
                valid: true,
                address_type: "Shielded Sapling".to_string(),
                network: "Testnet".to_string(),
                pool: Some("Sapling".to_string()),
            }
        } else if address.starts_with("u1") {
            AddressInfo {
                valid: true,
                address_type: "Unified Address".to_string(),
                network: "Mainnet".to_string(),
                pool: Some("Orchard + Sapling".to_string()),
            }
        } else if address.starts_with("utest1") {
            AddressInfo {
                valid: true,
                address_type: "Unified Address".to_string(),
                network: "Testnet".to_string(),
                pool: Some("Orchard + Sapling".to_string()),
            }
        } else {
            AddressInfo {
                valid: false,
                address_type: "Unknown".to_string(),
                network: "Unknown".to_string(),
                pool: None,
            }
        };

        Ok(info)
    }

    /// Generate a new address (placeholder)
    pub fn generate(_addr_type: &str) -> Result<GeneratedAddress> {
        // TODO: Implement actual key generation using zcash libraries
        Err(ZevError::NotImplemented(
            "Address generation not yet implemented".to_string(),
        ))
    }
}

#[derive(Debug, Clone)]
pub struct AddressInfo {
    pub valid: bool,
    pub address_type: String,
    pub network: String,
    pub pool: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GeneratedAddress {
    pub address: String,
    pub spending_key: String,
    pub viewing_key: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_transparent_address() {
        let info = AddressUtils::validate("t1XYZ123").unwrap();
        assert!(info.valid);
        assert_eq!(info.network, "Mainnet");
    }

    #[test]
    fn test_validate_sapling_address() {
        let info = AddressUtils::validate("zs1test123").unwrap();
        assert!(info.valid);
        assert_eq!(info.pool.unwrap(), "Sapling");
    }

    #[test]
    fn test_get_tx_type() {
        assert_eq!(TransactionParser::get_tx_type(1), "Transparent");
        assert_eq!(TransactionParser::get_tx_type(4), "Sapling (v4)");
        assert_eq!(TransactionParser::get_tx_type(5), "NU5 (v5 with Orchard)");
    }
}
