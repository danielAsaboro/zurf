use crate::{Result, ZevError};
use bip39::{Language, Mnemonic};

/// BIP39 mnemonic for key derivation
#[derive(Clone)]
pub struct SeedPhrase {
    mnemonic: Mnemonic,
}

impl SeedPhrase {
    /// Generate a new random 24-word mnemonic
    pub fn generate() -> Result<Self> {
        Self::generate_with_words(24)
    }

    /// Generate a mnemonic with specified word count (12 or 24)
    pub fn generate_with_words(word_count: usize) -> Result<Self> {
        use rand::thread_rng;
        use rand::RngCore;

        let mnemonic = match word_count {
            12 => {
                let mut entropy = [0u8; 16];  // 128 bits for 12 words
                thread_rng().fill_bytes(&mut entropy);
                Mnemonic::from_entropy_in(Language::English, &entropy)
                    .map_err(|e| ZevError::Parse(format!("Failed to generate mnemonic: {:?}", e)))?
            }
            24 => {
                let mut entropy = [0u8; 32];  // 256 bits for 24 words
                thread_rng().fill_bytes(&mut entropy);
                Mnemonic::from_entropy_in(Language::English, &entropy)
                    .map_err(|e| ZevError::Parse(format!("Failed to generate mnemonic: {:?}", e)))?
            }
            _ => {
                return Err(ZevError::Parse(
                    "Word count must be 12 or 24".to_string(),
                ))
            }
        };

        Ok(Self { mnemonic })
    }

    /// Create a seed phrase from existing mnemonic words
    pub fn from_words(words: &str) -> Result<Self> {
        let mnemonic = Mnemonic::parse_in_normalized(Language::English, words.trim())
            .map_err(|e| ZevError::Parse(format!("Invalid mnemonic: {:?}", e)))?;

        Ok(Self { mnemonic })
    }

    /// Get the mnemonic as a string
    pub fn as_string(&self) -> String {
        self.mnemonic.to_string()
    }

    /// Get the seed bytes for key derivation
    pub fn to_seed(&self, password: Option<&str>) -> [u8; 64] {
        self.mnemonic.to_seed(password.unwrap_or(""))
    }

    /// Get word count
    pub fn word_count(&self) -> usize {
        self.mnemonic.word_count()
    }
}

impl std::fmt::Display for SeedPhrase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.mnemonic)
    }
}

impl std::fmt::Debug for SeedPhrase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SeedPhrase(*** {} words ***)", self.word_count())
    }
}

/// Key derivation for Zcash addresses
pub struct KeyDerivation;

impl KeyDerivation {
    /// Derive a transparent address from a seed phrase
    ///
    /// Uses BIP44 path: m/44'/133'/account'/chain/index
    /// where 133 is the Zcash coin type
    pub fn derive_transparent(
        _seed: &[u8; 64],
        _account: u32,
        _chain: u32,
        _index: u32,
    ) -> Result<TransparentKey> {
        // For now, return a placeholder
        // TODO: Implement actual BIP44 derivation
        Err(ZevError::NotImplemented(
            "Transparent key derivation not yet implemented".to_string(),
        ))
    }

    /// Derive a Sapling spending key from a seed phrase
    ///
    /// Uses ZIP-32 derivation for Sapling
    pub fn derive_sapling(_seed: &[u8; 64], _account: u32) -> Result<SaplingKey> {
        // For now, return a placeholder
        // TODO: Implement actual ZIP-32 Sapling derivation
        Err(ZevError::NotImplemented(
            "Sapling key derivation not yet implemented".to_string(),
        ))
    }

    /// Derive an Orchard spending key from a seed phrase
    ///
    /// Uses ZIP-32 derivation for Orchard
    pub fn derive_orchard(_seed: &[u8; 64], _account: u32) -> Result<OrchardKey> {
        // For now, return a placeholder
        // TODO: Implement actual ZIP-32 Orchard derivation
        Err(ZevError::NotImplemented(
            "Orchard key derivation not yet implemented".to_string(),
        ))
    }
}

/// Transparent (Bitcoin-style) key
#[derive(Debug, Clone)]
pub struct TransparentKey {
    pub private_key: Vec<u8>,
    pub public_key: Vec<u8>,
}

/// Sapling spending key
#[derive(Debug, Clone)]
pub struct SaplingKey {
    pub spending_key: Vec<u8>,
    pub full_viewing_key: Vec<u8>,
}

/// Orchard spending key
#[derive(Debug, Clone)]
pub struct OrchardKey {
    pub spending_key: Vec<u8>,
    pub full_viewing_key: Vec<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_12_word_mnemonic() {
        let seed = SeedPhrase::generate_with_words(12).unwrap();
        assert_eq!(seed.word_count(), 12);
        assert!(!seed.as_string().is_empty());
    }

    #[test]
    fn test_generate_24_word_mnemonic() {
        let seed = SeedPhrase::generate_with_words(24).unwrap();
        assert_eq!(seed.word_count(), 24);
    }

    #[test]
    fn test_from_words() {
        let words = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = SeedPhrase::from_words(words).unwrap();
        assert_eq!(seed.word_count(), 12);
        assert_eq!(seed.as_string(), words);
    }

    #[test]
    fn test_invalid_mnemonic() {
        let result = SeedPhrase::from_words("invalid mnemonic words");
        assert!(result.is_err());
    }

    #[test]
    fn test_seed_generation() {
        let seed_phrase = SeedPhrase::generate_with_words(12).unwrap();
        let seed1 = seed_phrase.to_seed(None);
        let seed2 = seed_phrase.to_seed(None);
        assert_eq!(seed1, seed2);
    }

    #[test]
    fn test_seed_with_password() {
        let seed_phrase = SeedPhrase::generate_with_words(12).unwrap();
        let seed1 = seed_phrase.to_seed(Some("password"));
        let seed2 = seed_phrase.to_seed(None);
        assert_ne!(seed1, seed2); // Different passwords should produce different seeds
    }

    #[test]
    fn test_debug_format() {
        let seed = SeedPhrase::generate().unwrap();
        let debug_string = format!("{:?}", seed);
        assert!(debug_string.contains("***"));
        assert!(!debug_string.contains(&seed.as_string()));
    }
}
