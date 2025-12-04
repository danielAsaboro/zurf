use crate::{Result, ZevError};

/// Maximum memo size in bytes (Zcash protocol constant)
pub const MEMO_SIZE: usize = 512;

/// Zcash memo field for shielded transactions
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Memo {
    /// Empty memo (all zeros)
    Empty,
    /// Plaintext UTF-8 memo
    Text(String),
    /// Raw bytes (for non-UTF8 memos)
    Bytes(Vec<u8>),
}

impl Memo {
    /// Create a new empty memo
    pub fn empty() -> Self {
        Memo::Empty
    }

    /// Create a new text memo from a string
    ///
    /// # Errors
    ///
    /// Returns an error if the UTF-8 encoded string exceeds MEMO_SIZE bytes
    pub fn from_text(text: impl Into<String>) -> Result<Self> {
        let text = text.into();
        let bytes = text.as_bytes();

        if bytes.len() > MEMO_SIZE {
            return Err(ZevError::Parse(format!(
                "Memo text too long: {} bytes (max {})",
                bytes.len(),
                MEMO_SIZE
            )));
        }

        Ok(Memo::Text(text))
    }

    /// Create a memo from raw bytes
    ///
    /// # Errors
    ///
    /// Returns an error if bytes exceed MEMO_SIZE
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        if bytes.len() > MEMO_SIZE {
            return Err(ZevError::Parse(format!(
                "Memo bytes too long: {} bytes (max {})",
                bytes.len(),
                MEMO_SIZE
            )));
        }

        // Check if it's an empty memo (all zeros)
        if bytes.iter().all(|&b| b == 0) {
            return Ok(Memo::Empty);
        }

        // Try to decode as UTF-8 text
        if let Ok(text) = String::from_utf8(bytes.clone()) {
            // Remove null padding
            let trimmed = text.trim_end_matches('\0');
            Ok(Memo::Text(trimmed.to_string()))
        } else {
            Ok(Memo::Bytes(bytes))
        }
    }

    /// Encode the memo to a 512-byte array
    pub fn encode(&self) -> [u8; MEMO_SIZE] {
        let mut encoded = [0u8; MEMO_SIZE];

        match self {
            Memo::Empty => {
                // Already all zeros
            }
            Memo::Text(text) => {
                let bytes = text.as_bytes();
                let len = bytes.len().min(MEMO_SIZE);
                encoded[..len].copy_from_slice(&bytes[..len]);
            }
            Memo::Bytes(bytes) => {
                let len = bytes.len().min(MEMO_SIZE);
                encoded[..len].copy_from_slice(&bytes[..len]);
            }
        }

        encoded
    }

    /// Decode a memo from a 512-byte array
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != MEMO_SIZE {
            return Err(ZevError::Parse(format!(
                "Invalid memo size: {} bytes (expected {})",
                bytes.len(),
                MEMO_SIZE
            )));
        }

        Self::from_bytes(bytes.to_vec())
    }

    /// Check if the memo is empty
    pub fn is_empty(&self) -> bool {
        matches!(self, Memo::Empty)
    }

    /// Get the memo as a string, if it's a text memo
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Memo::Text(text) => Some(text),
            _ => None,
        }
    }

    /// Get the memo as bytes
    pub fn as_bytes(&self) -> Vec<u8> {
        match self {
            Memo::Empty => vec![0u8; MEMO_SIZE],
            Memo::Text(text) => {
                let mut bytes = vec![0u8; MEMO_SIZE];
                let text_bytes = text.as_bytes();
                let len = text_bytes.len().min(MEMO_SIZE);
                bytes[..len].copy_from_slice(&text_bytes[..len]);
                bytes
            }
            Memo::Bytes(b) => {
                let mut bytes = vec![0u8; MEMO_SIZE];
                let len = b.len().min(MEMO_SIZE);
                bytes[..len].copy_from_slice(&b[..len]);
                bytes
            }
        }
    }
}

impl Default for Memo {
    fn default() -> Self {
        Memo::Empty
    }
}

impl std::fmt::Display for Memo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Memo::Empty => write!(f, "(empty)"),
            Memo::Text(text) => write!(f, "{}", text),
            Memo::Bytes(bytes) => write!(f, "{} bytes (non-UTF8)", bytes.len()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_memo() {
        let memo = Memo::empty();
        assert!(memo.is_empty());
        assert_eq!(memo.as_bytes().len(), MEMO_SIZE);
        assert!(memo.as_bytes().iter().all(|&b| b == 0));
    }

    #[test]
    fn test_text_memo() {
        let text = "Hello, Zcash!";
        let memo = Memo::from_text(text).unwrap();
        assert_eq!(memo.as_text(), Some(text));

        let encoded = memo.encode();
        assert_eq!(&encoded[..text.len()], text.as_bytes());
        assert!(encoded[text.len()..].iter().all(|&b| b == 0));
    }

    #[test]
    fn test_memo_roundtrip() {
        let original = "Testing memo roundtrip";
        let memo = Memo::from_text(original).unwrap();
        let encoded = memo.encode();
        let decoded = Memo::decode(&encoded).unwrap();

        assert_eq!(decoded.as_text(), Some(original));
    }

    #[test]
    fn test_memo_too_long() {
        let long_text = "a".repeat(MEMO_SIZE + 1);
        let result = Memo::from_text(long_text);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_empty_memo() {
        let bytes = vec![0u8; MEMO_SIZE];
        let memo = Memo::decode(&bytes).unwrap();
        assert!(memo.is_empty());
    }

    #[test]
    fn test_display() {
        assert_eq!(format!("{}", Memo::empty()), "(empty)");
        assert_eq!(format!("{}", Memo::from_text("test").unwrap()), "test");
    }
}
