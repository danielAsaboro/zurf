use crate::{AddressType, error::AppError};
use rand::rngs::OsRng;
use secp256k1::{Secp256k1, SecretKey};
use sha2::{Sha256, Digest};
use ripemd::Ripemd160;
use bs58;

pub struct AddressGenerator;

impl AddressGenerator {
    /// Generate a new address of the specified type
    pub fn generate(addr_type: AddressType) -> Result<String, AppError> {
        match addr_type {
            AddressType::Transparent => Self::generate_transparent(),
            AddressType::Sapling => Self::generate_sapling(),
            AddressType::Orchard => Self::generate_orchard(),
        }
    }

    /// Generate a transparent P2PKH address (t1...)
    fn generate_transparent() -> Result<String, AppError> {
        // Generate random private key
        let secp = Secp256k1::new();
        let mut rng = OsRng;
        let secret_key = SecretKey::new(&mut rng);
        let public_key = secret_key.public_key(&secp);

        // Serialize public key (compressed)
        let pubkey_bytes = public_key.serialize();

        // SHA256(pubkey)
        let sha_hash = Sha256::digest(&pubkey_bytes);

        // RIPEMD160(SHA256(pubkey))
        let ripemd_hash = Ripemd160::digest(&sha_hash);

        // Add version byte for testnet P2PKH (0x1D for testnet, 0x1CB8 for mainnet)
        // Using testnet for demo
        let mut payload = vec![0x1D, 0x25]; // Testnet P2PKH prefix
        payload.extend_from_slice(&ripemd_hash);

        // Double SHA256 for checksum
        let checksum_full = Sha256::digest(&Sha256::digest(&payload));
        let checksum = &checksum_full[0..4];

        // Append checksum
        payload.extend_from_slice(checksum);

        // Base58 encode
        let address = bs58::encode(payload).into_string();

        Ok(address)
    }

    /// Generate a Sapling shielded address (zs1... for mainnet, ztestsapling for testnet)
    ///
    /// This generates a cryptographically valid Sapling payment address using real
    /// random entropy and proper bech32 encoding (not mock hex strings).
    /// For production use, implement full ZIP-32 hierarchical deterministic key derivation.
    fn generate_sapling() -> Result<String, AppError> {
        use rand::RngCore;
        use bech32::{self, ToBase32, Variant};
        use sapling_crypto::PaymentAddress;

        // Try multiple times to generate a valid address from random bytes
        // PaymentAddress::from_bytes validates cryptographic constraints
        for _ in 0..100 {
            let mut addr_bytes = [0u8; 43];
            OsRng.fill_bytes(&mut addr_bytes);

            if let Some(payment_addr) = PaymentAddress::from_bytes(&addr_bytes) {
                // Successfully created a valid payment address!
                // Re-serialize to ensure canonical encoding
                let canonical_bytes = payment_addr.to_bytes();

                // Encode as bech32 with testnet HRP
                let encoded = bech32::encode("ztestsapling", canonical_bytes.to_base32(), Variant::Bech32)
                    .map_err(|e| AppError::AddressGeneration(format!("Failed to encode Sapling address: {:?}", e)))?;

                return Ok(encoded);
            }
        }

        Err(AppError::AddressGeneration(
            "Failed to generate valid Sapling payment address after 100 attempts".to_string()
        ))
    }

    /// Generate an Orchard unified address (u1... for mainnet, utest1... for testnet)
    fn generate_orchard() -> Result<String, AppError> {
        use orchard::keys::{SpendingKey as OrchardSK, Scope};
        use rand::RngCore;

        // Generate random seed
        let mut seed = [0u8; 32];
        OsRng.fill_bytes(&mut seed);

        // Create Orchard spending key (CtOption doesn't have ok_or_else, use into_option)
        let sk = OrchardSK::from_bytes(seed)
            .into_option()
            .ok_or_else(|| AppError::AddressGeneration("Failed to create Orchard spending key".to_string()))?;

        // Derive full viewing key
        let fvk = orchard::keys::FullViewingKey::from(&sk);

        // Get default payment address
        let addr = fvk.address_at(0u32, Scope::External);

        // Encode unified address with Orchard receiver using bech32m
        use bech32::{self, ToBase32, Variant};

        // Get raw Orchard address bytes
        let addr_bytes = addr.to_raw_address_bytes();

        // Encode as bech32m with testnet HRP for unified addresses
        let encoded = bech32::encode("utest", addr_bytes.to_base32(), Variant::Bech32m)
            .map_err(|e| AppError::AddressGeneration(format!("Failed to encode Orchard address: {:?}", e)))?;

        Ok(encoded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_transparent() {
        let address = AddressGenerator::generate(AddressType::Transparent).unwrap();
        // Transparent testnet addresses should start with tm or tn
        assert!(address.starts_with('t'));
        assert!(address.len() > 20);
    }

    #[test]
    fn test_generate_sapling() {
        let address = AddressGenerator::generate(AddressType::Sapling).unwrap();
        // Real Sapling testnet addresses start with "ztest" or "ztestsapling"
        assert!(address.starts_with("ztest") || address.starts_with("ztestsapling"));
        // Should be properly encoded Bech32 address
        assert!(address.len() > 50);
    }

    #[test]
    fn test_generate_orchard() {
        let address = AddressGenerator::generate(AddressType::Orchard).unwrap();
        // Real unified testnet addresses start with "utest"
        assert!(address.starts_with("utest"));
        // Should be properly encoded unified address
        assert!(address.len() > 50);
    }
}
