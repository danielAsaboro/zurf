use serde::{Deserialize, Serialize};

/// Parsed transaction data for display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTransaction {
    /// Transaction ID
    pub txid: String,

    /// Transaction version
    pub version: u32,

    /// Transparent inputs
    pub transparent_inputs: Vec<TransparentInput>,

    /// Transparent outputs
    pub transparent_outputs: Vec<TransparentOutput>,

    /// Sapling spends
    pub sapling_spends: Vec<SaplingSpend>,

    /// Sapling outputs
    pub sapling_outputs: Vec<SaplingOutput>,

    /// Orchard actions (combined spend+output)
    pub orchard_actions: Vec<OrchardAction>,

    /// Transaction fee
    pub fee: Option<u64>,

    /// Expiry height
    pub expiry_height: Option<u32>,

    /// Lock time
    pub lock_time: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransparentInput {
    pub prev_txid: String,
    pub prev_vout: u32,
    pub script_sig: String,
    pub sequence: u32,
    pub value: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransparentOutput {
    pub value: u64,
    pub script_pubkey: String,
    pub address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaplingSpend {
    pub nullifier: String,
    pub anchor: String,
    pub cv: String, // Value commitment
    pub rk: String, // Randomized key
    pub proof: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaplingOutput {
    pub cv: String, // Value commitment
    pub cmu: String, // Note commitment
    pub ephemeral_key: String,
    pub enc_ciphertext: String,
    pub out_ciphertext: String,
    pub proof: String,
    pub decrypted_note: Option<DecryptedNote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrchardAction {
    pub nullifier: String,
    pub cmx: String, // Note commitment
    pub ephemeral_key: String,
    pub enc_ciphertext: String,
    pub out_ciphertext: String,
    pub cv_net: String, // Net value commitment
    pub decrypted_note: Option<DecryptedNote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecryptedNote {
    pub value: u64,
    pub memo: Option<String>,
    pub recipient: String,
}

/// Transaction builder parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionParams {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub memo: Option<String>,
    pub fee: Option<u64>,
}
