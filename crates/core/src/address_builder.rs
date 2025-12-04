use crate::{Result, ZevError};
use bs58;
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};
use zebra_chain::transparent::Script;

/// Address utilities for creating lock scripts
pub struct AddressBuilder;

impl AddressBuilder {
    /// Create a P2PKH (Pay-to-PubKey-Hash) lock script from an address
    ///
    /// Format: OP_DUP OP_HASH160 <pubKeyHash> OP_EQUALVERIFY OP_CHECKSIG
    pub fn create_p2pkh_script(address: &str) -> Result<Script> {
        // Decode the address
        let decoded = bs58::decode(address)
            .into_vec()
            .map_err(|e| ZevError::Build(format!("Invalid base58 address: {}", e)))?;

        if decoded.len() != 26 {
            return Err(ZevError::Build(
                "Invalid address length (expected 26 bytes with checksum)".to_string(),
            ));
        }

        // Verify checksum
        let checksum_start = decoded.len() - 4;
        let payload = &decoded[..checksum_start];
        let checksum = &decoded[checksum_start..];

        let hash1 = Sha256::digest(payload);
        let hash2 = Sha256::digest(&hash1);

        if &hash2[..4] != checksum {
            return Err(ZevError::Build("Invalid address checksum".to_string()));
        }

        // Extract version bytes and pubkey hash
        let version_bytes = &payload[..2];
        let pubkey_hash = &payload[2..];

        // Check for mainnet transparent address: 0x1CB8 (t1)
        // or testnet transparent address: 0x1D25 (tm)
        match (version_bytes[0], version_bytes[1]) {
            (0x1C, 0xB8) | (0x1D, 0x25) => {
                // Valid P2PKH address
                Self::build_p2pkh_script(pubkey_hash)
            }
            _ => Err(ZevError::Build(format!(
                "Unsupported address version: {:02x}{:02x}",
                version_bytes[0], version_bytes[1]
            ))),
        }
    }

    /// Build a P2PKH script from a pubkey hash
    fn build_p2pkh_script(pubkey_hash: &[u8]) -> Result<Script> {
        if pubkey_hash.len() != 20 {
            return Err(ZevError::Build(
                "Invalid pubkey hash length (expected 20 bytes)".to_string(),
            ));
        }

        let mut script_bytes = Vec::new();

        // OP_DUP (0x76)
        script_bytes.push(0x76);

        // OP_HASH160 (0xa9)
        script_bytes.push(0xa9);

        // Push 20 bytes (pubkey hash length)
        script_bytes.push(0x14);

        // Pubkey hash
        script_bytes.extend_from_slice(pubkey_hash);

        // OP_EQUALVERIFY (0x88)
        script_bytes.push(0x88);

        // OP_CHECKSIG (0xac)
        script_bytes.push(0xac);

        Ok(Script::new(&script_bytes))
    }

    /// Create a P2SH (Pay-to-Script-Hash) lock script from an address
    ///
    /// Format: OP_HASH160 <scriptHash> OP_EQUAL
    pub fn create_p2sh_script(address: &str) -> Result<Script> {
        // Decode the address
        let decoded = bs58::decode(address)
            .into_vec()
            .map_err(|e| ZevError::Build(format!("Invalid base58 address: {}", e)))?;

        if decoded.len() != 26 {
            return Err(ZevError::Build(
                "Invalid address length (expected 26 bytes with checksum)".to_string(),
            ));
        }

        // Verify checksum
        let checksum_start = decoded.len() - 4;
        let payload = &decoded[..checksum_start];
        let checksum = &decoded[checksum_start..];

        let hash1 = Sha256::digest(payload);
        let hash2 = Sha256::digest(&hash1);

        if &hash2[..4] != checksum {
            return Err(ZevError::Build("Invalid address checksum".to_string()));
        }

        // Extract version bytes and script hash
        let version_bytes = &payload[..2];
        let script_hash = &payload[2..];

        // Check for mainnet P2SH address: 0x1CBD (t3)
        // or testnet P2SH address: 0x1CBA (t2)
        match (version_bytes[0], version_bytes[1]) {
            (0x1C, 0xBD) | (0x1C, 0xBA) => {
                // Valid P2SH address
                Self::build_p2sh_script(script_hash)
            }
            _ => Err(ZevError::Build(format!(
                "Unsupported P2SH address version: {:02x}{:02x}",
                version_bytes[0], version_bytes[1]
            ))),
        }
    }

    /// Build a P2SH script from a script hash
    fn build_p2sh_script(script_hash: &[u8]) -> Result<Script> {
        if script_hash.len() != 20 {
            return Err(ZevError::Build(
                "Invalid script hash length (expected 20 bytes)".to_string(),
            ));
        }

        let mut script_bytes = Vec::new();

        // OP_HASH160 (0xa9)
        script_bytes.push(0xa9);

        // Push 20 bytes (script hash length)
        script_bytes.push(0x14);

        // Script hash
        script_bytes.extend_from_slice(script_hash);

        // OP_EQUAL (0x87)
        script_bytes.push(0x87);

        Ok(Script::new(&script_bytes))
    }

    /// Detect address type and create appropriate script
    pub fn create_script_from_address(address: &str) -> Result<Script> {
        // Try to decode and detect address type by prefix
        if address.starts_with("t1") || address.starts_with("tm") {
            // P2PKH address
            Self::create_p2pkh_script(address)
        } else if address.starts_with("t2") || address.starts_with("t3") {
            // P2SH address
            Self::create_p2sh_script(address)
        } else if address.starts_with("zs") || address.starts_with("ztestsapling") {
            Err(ZevError::Build(
                "Sapling shielded addresses not yet supported in transparent outputs".to_string(),
            ))
        } else if address.starts_with("u1") {
            Err(ZevError::Build(
                "Unified addresses not yet supported".to_string(),
            ))
        } else {
            Err(ZevError::Build(format!(
                "Unknown address format: {}",
                address
            )))
        }
    }

    /// Create an address from a public key hash
    pub fn create_p2pkh_address(pubkey_hash: &[u8], mainnet: bool) -> Result<String> {
        if pubkey_hash.len() != 20 {
            return Err(ZevError::Build(
                "Invalid pubkey hash length (expected 20 bytes)".to_string(),
            ));
        }

        let mut payload = Vec::new();

        // Add version bytes
        if mainnet {
            payload.extend_from_slice(&[0x1C, 0xB8]); // t1 prefix
        } else {
            payload.extend_from_slice(&[0x1D, 0x25]); // tm prefix (testnet)
        }

        // Add pubkey hash
        payload.extend_from_slice(pubkey_hash);

        // Calculate checksum
        let hash1 = Sha256::digest(&payload);
        let hash2 = Sha256::digest(&hash1);
        let checksum = &hash2[..4];

        // Combine payload and checksum
        payload.extend_from_slice(checksum);

        // Encode to base58
        Ok(bs58::encode(payload).into_string())
    }

    /// Hash a public key to get pubkey hash for P2PKH
    pub fn hash_public_key(pubkey: &[u8]) -> [u8; 20] {
        // SHA256 then RIPEMD160
        let sha_hash = Sha256::digest(pubkey);
        let ripemd_hash = Ripemd160::digest(&sha_hash);

        let mut result = [0u8; 20];
        result.copy_from_slice(&ripemd_hash);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p2pkh_script_creation() {
        // This is a testnet address format test
        // Real address validation would need actual valid addresses
        let pubkey_hash = [0u8; 20];
        let script = AddressBuilder::build_p2pkh_script(&pubkey_hash);
        assert!(script.is_ok());

        let script = script.unwrap();
        let bytes = script.as_raw_bytes();

        // Check script format: OP_DUP OP_HASH160 <20 bytes> OP_EQUALVERIFY OP_CHECKSIG
        assert_eq!(bytes.len(), 25); // 1 + 1 + 1 + 20 + 1 + 1
        assert_eq!(bytes[0], 0x76); // OP_DUP
        assert_eq!(bytes[1], 0xa9); // OP_HASH160
        assert_eq!(bytes[2], 0x14); // Push 20 bytes
        assert_eq!(bytes[23], 0x88); // OP_EQUALVERIFY
        assert_eq!(bytes[24], 0xac); // OP_CHECKSIG
    }

    #[test]
    fn test_p2sh_script_creation() {
        let script_hash = [0u8; 20];
        let script = AddressBuilder::build_p2sh_script(&script_hash);
        assert!(script.is_ok());

        let script = script.unwrap();
        let bytes = script.as_raw_bytes();

        // Check script format: OP_HASH160 <20 bytes> OP_EQUAL
        assert_eq!(bytes.len(), 23); // 1 + 1 + 20 + 1
        assert_eq!(bytes[0], 0xa9); // OP_HASH160
        assert_eq!(bytes[1], 0x14); // Push 20 bytes
        assert_eq!(bytes[22], 0x87); // OP_EQUAL
    }

    #[test]
    fn test_public_key_hashing() {
        let pubkey = [0u8; 33]; // Compressed public key
        let hash = AddressBuilder::hash_public_key(&pubkey);
        assert_eq!(hash.len(), 20);
    }

    #[test]
    fn test_address_creation() {
        let pubkey_hash = [0u8; 20];

        // Test mainnet
        let addr = AddressBuilder::create_p2pkh_address(&pubkey_hash, true);
        assert!(addr.is_ok());
        let addr = addr.unwrap();
        assert!(addr.starts_with("t1"));

        // Test testnet
        let addr = AddressBuilder::create_p2pkh_address(&pubkey_hash, false);
        assert!(addr.is_ok());
        let addr = addr.unwrap();
        assert!(addr.starts_with("tm"));
    }

    #[test]
    fn test_invalid_address_length() {
        let result = AddressBuilder::build_p2pkh_script(&[0u8; 19]);
        assert!(result.is_err());
    }
}
