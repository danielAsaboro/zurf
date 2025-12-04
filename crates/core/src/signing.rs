use crate::{Result, ZevError};
use secp256k1::{ecdsa::Signature, Message, PublicKey, Secp256k1, SecretKey};
use sha2::{Digest, Sha256};
use zebra_chain::{
    amount::Amount,
    serialization::ZcashSerialize,
    transaction::Transaction,
    transparent,
};

/// Transaction signing functionality
pub struct TransactionSigner;

/// A signing key for transparent inputs
pub struct SigningKey {
    secret_key: SecretKey,
    public_key: PublicKey,
}

impl SigningKey {
    /// Create a signing key from a WIF (Wallet Import Format) private key
    pub fn from_wif(wif: &str) -> Result<Self> {
        // Decode WIF
        let decoded = bs58::decode(wif)
            .into_vec()
            .map_err(|e| ZevError::Signing(format!("Invalid WIF: {}", e)))?;

        if decoded.len() < 37 || decoded.len() > 38 {
            return Err(ZevError::Signing("Invalid WIF length".to_string()));
        }

        // Verify checksum
        let checksum_index = decoded.len() - 4;
        let payload = &decoded[..checksum_index];
        let checksum = &decoded[checksum_index..];

        let hash1 = Sha256::digest(payload);
        let hash2 = Sha256::digest(&hash1);

        if &hash2[..4] != checksum {
            return Err(ZevError::Signing("Invalid WIF checksum".to_string()));
        }

        // Extract private key (skip version byte, handle compression flag)
        let key_start = 1;
        let key_end = if decoded.len() == 38 {
            checksum_index - 1 // Compressed
        } else {
            checksum_index // Uncompressed
        };

        let key_bytes = &payload[key_start..key_end];

        if key_bytes.len() != 32 {
            return Err(ZevError::Signing(
                "Invalid private key length".to_string(),
            ));
        }

        let secp = Secp256k1::new();
        let secret_key = SecretKey::from_slice(key_bytes)
            .map_err(|e| ZevError::Signing(format!("Invalid private key: {}", e)))?;
        let public_key = PublicKey::from_secret_key(&secp, &secret_key);

        Ok(Self {
            secret_key,
            public_key,
        })
    }

    /// Create from raw bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 32 {
            return Err(ZevError::Signing(
                "Private key must be 32 bytes".to_string(),
            ));
        }

        let secp = Secp256k1::new();
        let secret_key = SecretKey::from_slice(bytes)
            .map_err(|e| ZevError::Signing(format!("Invalid private key: {}", e)))?;
        let public_key = PublicKey::from_secret_key(&secp, &secret_key);

        Ok(Self {
            secret_key,
            public_key,
        })
    }

    /// Get the public key
    pub fn public_key(&self) -> &PublicKey {
        &self.public_key
    }

    /// Get the secret key
    pub fn secret_key(&self) -> &SecretKey {
        &self.secret_key
    }

    /// Get compressed public key bytes
    pub fn public_key_bytes(&self) -> Vec<u8> {
        self.public_key.serialize().to_vec()
    }
}

impl TransactionSigner {
    /// Sign a transparent input for a transaction
    ///
    /// # Arguments
    /// * `tx` - The transaction to sign
    /// * `input_index` - Index of the input being signed
    /// * `signing_key` - Private key for signing
    /// * `prev_script_pubkey` - The script from the previous output being spent
    /// * `value` - Value of the output being spent (for V5 transactions)
    /// * `sighash_type` - Signature hash type (usually SIGHASH_ALL = 0x01)
    pub fn sign_transparent_input(
        tx: &Transaction,
        input_index: usize,
        signing_key: &SigningKey,
        prev_script_pubkey: &transparent::Script,
        value: Option<Amount<zebra_chain::amount::NonNegative>>,
        sighash_type: u8,
    ) -> Result<Vec<u8>> {
        // Create signature hash
        let sighash = Self::create_signature_hash_for_input(
            tx,
            input_index,
            prev_script_pubkey,
            value,
            sighash_type,
        )?;

        // Sign the hash
        let secp = Secp256k1::new();
        let message = Message::from_digest_slice(&sighash)
            .map_err(|e| ZevError::Signing(format!("Invalid message: {}", e)))?;

        let signature = secp.sign_ecdsa(&message, signing_key.secret_key());

        // Encode signature in DER format
        let der_sig = signature.serialize_der();

        // Create signature script: <DER signature> <sighash type> <public key>
        let mut sig_with_hashtype = der_sig.to_vec();
        sig_with_hashtype.push(sighash_type);

        Ok(sig_with_hashtype)
    }

    /// Create a complete signature script for a P2PKH input
    pub fn create_p2pkh_signature_script(
        tx: &Transaction,
        input_index: usize,
        signing_key: &SigningKey,
        prev_script_pubkey: &transparent::Script,
        value: Option<Amount<zebra_chain::amount::NonNegative>>,
    ) -> Result<transparent::Script> {
        let sighash_type = 0x01; // SIGHASH_ALL

        // Sign the input
        let sig_with_hashtype = Self::sign_transparent_input(
            tx,
            input_index,
            signing_key,
            prev_script_pubkey,
            value,
            sighash_type,
        )?;

        // Get public key
        let pubkey_bytes = signing_key.public_key_bytes();

        // Build script: <sig length> <sig> <pubkey length> <pubkey>
        let mut script_bytes = Vec::new();

        // Push signature
        script_bytes.push(sig_with_hashtype.len() as u8);
        script_bytes.extend_from_slice(&sig_with_hashtype);

        // Push public key
        script_bytes.push(pubkey_bytes.len() as u8);
        script_bytes.extend_from_slice(&pubkey_bytes);

        Ok(transparent::Script::new(&script_bytes))
    }

    /// Create signature hash for a specific input
    fn create_signature_hash_for_input(
        tx: &Transaction,
        input_index: usize,
        prev_script_pubkey: &transparent::Script,
        _value: Option<Amount<zebra_chain::amount::NonNegative>>,
        sighash_type: u8,
    ) -> Result<[u8; 32]> {
        // For now, implement simplified signature hash (Version 4 style)
        // Full ZIP-143/ZIP-244 signature hash would be more complex

        // Clone transaction for modification
        let mut tx_copy = match tx {
            Transaction::V4 {
                inputs,
                outputs,
                lock_time,
                expiry_height,
                ..
            } => {
                // Modify inputs for signature hash
                let modified_inputs: Vec<transparent::Input> = inputs
                    .iter()
                    .enumerate()
                    .map(|(i, input)| {
                        if i == input_index {
                            // Replace script with previous output's script
                            match input {
                                transparent::Input::PrevOut {
                                    outpoint,
                                    sequence,
                                    ..
                                } => transparent::Input::PrevOut {
                                    outpoint: *outpoint,
                                    unlock_script: prev_script_pubkey.clone(),
                                    sequence: *sequence,
                                },
                                _ => input.clone(),
                            }
                        } else {
                            // Empty script for other inputs
                            match input {
                                transparent::Input::PrevOut {
                                    outpoint,
                                    sequence,
                                    ..
                                } => transparent::Input::PrevOut {
                                    outpoint: *outpoint,
                                    unlock_script: transparent::Script::new(&[]),
                                    sequence: *sequence,
                                },
                                _ => input.clone(),
                            }
                        }
                    })
                    .collect();

                Transaction::V4 {
                    inputs: modified_inputs,
                    outputs: outputs.clone(),
                    lock_time: *lock_time,
                    expiry_height: *expiry_height,
                    sapling_shielded_data: None,
                    joinsplit_data: None,
                }
            }
            _ => {
                return Err(ZevError::Signing(
                    "Only V4 transactions supported for signing currently".to_string(),
                ))
            }
        };

        // Serialize transaction
        let mut serialized = Vec::new();
        tx_copy
            .zcash_serialize(&mut serialized)
            .map_err(|e| ZevError::Signing(format!("Serialization failed: {:?}", e)))?;

        // Append sighash type (4 bytes, little-endian)
        serialized.extend_from_slice(&(sighash_type as u32).to_le_bytes());

        // Double SHA256
        let hash1 = Sha256::digest(&serialized);
        let hash2 = Sha256::digest(&hash1);

        let mut result = [0u8; 32];
        result.copy_from_slice(&hash2);

        Ok(result)
    }

    /// Sign a Sapling spend
    ///
    /// # Arguments
    /// * `tx_bytes` - The transaction bytes
    /// * `spend_index` - Index of the spend being signed
    /// * `spending_key` - Sapling spending key
    pub fn sign_sapling_spend(
        _tx_bytes: &[u8],
        _spend_index: usize,
        _spending_key: &[u8],
    ) -> Result<Vec<u8>> {
        // TODO: Implement Sapling spend authorization signature
        // This uses RedJubjub signatures
        Err(ZevError::NotImplemented(
            "Sapling spend signing not yet implemented".to_string(),
        ))
    }

    /// Sign an Orchard action
    ///
    /// # Arguments
    /// * `tx_bytes` - The transaction bytes
    /// * `action_index` - Index of the action being signed
    /// * `spending_key` - Orchard spending key
    pub fn sign_orchard_action(
        _tx_bytes: &[u8],
        _action_index: usize,
        _spending_key: &[u8],
    ) -> Result<Vec<u8>> {
        // TODO: Implement Orchard action signature
        // This uses RedPallas signatures
        Err(ZevError::NotImplemented(
            "Orchard action signing not yet implemented".to_string(),
        ))
    }

    /// Compute the binding signature for shielded transactions
    ///
    /// # Arguments
    /// * `tx_bytes` - The transaction bytes
    /// * `balance_value` - The balance value commitment
    pub fn compute_binding_signature(_tx_bytes: &[u8], _balance_value: i64) -> Result<Vec<u8>> {
        // TODO: Implement binding signature computation
        // This ensures that the sum of inputs equals the sum of outputs
        Err(ZevError::NotImplemented(
            "Binding signature computation not yet implemented".to_string(),
        ))
    }

    /// Verify a signature for a transparent input
    pub fn verify_signature(
        signature: &[u8],
        message: &[u8; 32],
        public_key: &PublicKey,
    ) -> Result<bool> {
        if signature.len() < 1 {
            return Ok(false);
        }

        // Remove sighash type byte
        let sig_bytes = &signature[..signature.len() - 1];

        let secp = Secp256k1::new();
        let signature = Signature::from_der(sig_bytes)
            .map_err(|e| ZevError::Signing(format!("Invalid signature: {}", e)))?;

        let message = Message::from_digest_slice(message)
            .map_err(|e| ZevError::Signing(format!("Invalid message: {}", e)))?;

        Ok(secp.verify_ecdsa(&message, &signature, public_key).is_ok())
    }

    /// Serialize a transaction to hex
    pub fn serialize_transaction(tx: &Transaction) -> Result<String> {
        let mut bytes = Vec::new();
        tx.zcash_serialize(&mut bytes)
            .map_err(|e| ZevError::Signing(format!("Serialization failed: {:?}", e)))?;

        Ok(hex::encode(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signing_key_from_bytes() {
        let key_bytes = [1u8; 32];
        let signing_key = SigningKey::from_bytes(&key_bytes);
        assert!(signing_key.is_ok());

        let signing_key = signing_key.unwrap();
        assert_eq!(signing_key.public_key_bytes().len(), 33); // Compressed pubkey
    }

    #[test]
    fn test_signing_key_invalid_length() {
        let key_bytes = [1u8; 31]; // Wrong length
        let result = SigningKey::from_bytes(&key_bytes);
        assert!(result.is_err());
    }

    #[test]
    fn test_public_key_generation() {
        let key_bytes = [2u8; 32];
        let signing_key = SigningKey::from_bytes(&key_bytes).unwrap();
        let pubkey = signing_key.public_key_bytes();

        // Compressed public key starts with 0x02 or 0x03
        assert!(pubkey[0] == 0x02 || pubkey[0] == 0x03);
        assert_eq!(pubkey.len(), 33);
    }

    #[test]
    fn test_sapling_signing_not_implemented() {
        let result = TransactionSigner::sign_sapling_spend(&[0u8; 100], 0, &[0u8; 32]);
        assert!(result.is_err());
    }

    #[test]
    fn test_orchard_signing_not_implemented() {
        let result = TransactionSigner::sign_orchard_action(&[0u8; 100], 0, &[0u8; 32]);
        assert!(result.is_err());
    }

    #[test]
    fn test_binding_signature_not_implemented() {
        let result = TransactionSigner::compute_binding_signature(&[0u8; 100], 0);
        assert!(result.is_err());
    }
}
