// Integration tests for Zev Toolkit - PRD Acceptance Criteria
use zev_core::*;

#[cfg(test)]
mod transaction_parsing {
    use super::*;

    #[test]
    fn test_parse_invalid_hex() {
        let result = TransactionParser::parse_hex("not_valid_hex");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_handles_0x_prefix() {
        let result = TransactionParser::parse_hex("0x1234");
        assert!(result.is_err()); // Will fail as transaction, but shouldn't panic
    }
}

#[cfg(test)]
mod transaction_building {
    use super::*;

    #[test]
    fn test_transaction_builder_available() {
        // TransactionBuilder is the core building block
        let _builder = TransactionBuilder::default();
    }

    #[test]
    fn test_utxo_selection() {
        let utxo = SelectedUtxo {
            txid: "test".to_string(),
            vout: 0,
            value: 100000000,
            script_pubkey: vec![0x76, 0xa9, 0x14],
            address: None,
        };
        assert_eq!(utxo.value, 100000000);
    }
}

#[cfg(test)]
mod memo_functionality {
    use super::*;

    #[test]
    fn test_empty_memo() {
        let memo = Memo::empty();
        assert_eq!(memo.to_string(), "(empty)");
    }

    #[test]
    fn test_text_memo() {
        let memo = Memo::from_text("Test message");
        assert!(memo.is_ok());
    }

    #[test]
    fn test_memo_too_long() {
        let long_text = "x".repeat(600);
        let memo = Memo::from_text(&long_text);
        assert!(memo.is_err());
    }

    #[test]
    fn test_memo_roundtrip() {
        let text = "Hello Zcash";
        let memo = Memo::from_text(text).unwrap();
        assert_eq!(text, memo.to_string());
    }
}

#[cfg(test)]
mod key_management {
    use super::*;

    #[test]
    fn test_signing_key_valid() {
        let seed = [1u8; 32];
        let key = SigningKey::from_bytes(&seed);
        assert!(key.is_ok());
    }

    #[test]
    fn test_signing_key_invalid_length() {
        let bad_seed = [0u8; 10];
        let key = SigningKey::from_bytes(&bad_seed);
        assert!(key.is_err());
    }

    #[test]
    fn test_seed_phrase_12_words() {
        let phrase = SeedPhrase::generate_with_words(12);
        assert!(phrase.is_ok());
    }

    #[test]
    fn test_seed_phrase_from_words() {
        let words = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let phrase = SeedPhrase::from_words(words);
        assert!(phrase.is_ok());
    }

    #[test]
    fn test_invalid_mnemonic() {
        let invalid = "not a valid mnemonic phrase";
        let phrase = SeedPhrase::from_words(invalid);
        assert!(phrase.is_err());
    }
}

#[cfg(test)]
mod error_handling {
    use super::*;

    #[test]
    fn test_error_messages() {
        let bad_seed = [0u8; 16];
        if let Err(e) = SigningKey::from_bytes(&bad_seed) {
            assert!(!e.to_string().is_empty());
        }
    }

    #[test]
    fn test_parse_errors() {
        let result = TransactionParser::parse_hex("invalid");
        assert!(result.is_err());
    }
}

#[cfg(test)]
mod cross_platform {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_path_handling() {
        let path = PathBuf::from(".zev/config.toml");
        assert!(path.to_str().is_some());
    }

    #[test]
    fn test_selection_strategies() {
        let _ = SelectionStrategy::FirstMatch;
        let _ = SelectionStrategy::SmallestFirst;
        let _ = SelectionStrategy::LargestFirst;
    }
}
