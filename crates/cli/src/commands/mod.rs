pub mod init;
pub mod start;
pub mod stop;
pub mod status;
pub mod clean;
pub mod config;
pub mod tx;
pub mod addr;
pub mod test;
pub mod ui;
pub mod node;

use clap::{Args, Subcommand};
use zev_types::ZevConfig;

pub fn get_config() -> anyhow::Result<ZevConfig> {
    let config_path = std::env::current_dir()?.join(".zev/config.toml");
    if !config_path.exists() {
        anyhow::bail!("No configuration found. Run 'zev init' first");
    }
    ZevConfig::load(&config_path).map_err(|e| anyhow::anyhow!("Failed to load config: {}", e))
}

#[derive(Args)]
pub struct InitArgs {
    /// Directory to initialize (default: current directory)
    #[arg(short, long)]
    pub path: Option<String>,

    /// Node type (zebra or zcashd)
    #[arg(long, default_value = "zebra")]
    pub node: String,

    /// Skip interactive prompts
    #[arg(short = 'y', long)]
    pub yes: bool,
}

#[derive(Args)]
pub struct StartArgs {
    /// Run in daemon mode (don't show logs)
    #[arg(short, long)]
    pub daemon: bool,
}

#[derive(Args)]
pub struct StopArgs {}

#[derive(Args)]
pub struct StatusArgs {
    /// Show detailed status
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Args)]
pub struct CleanArgs {
    /// Don't ask for confirmation
    #[arg(short, long)]
    pub force: bool,
}

#[derive(Args)]
pub struct ConfigArgs {
    /// Show configuration
    #[arg(long)]
    pub show: bool,

    /// Edit configuration
    #[arg(long)]
    pub edit: bool,
}

#[derive(Args)]
pub struct TxArgs {
    #[command(subcommand)]
    pub command: TxCommands,
}

#[derive(Subcommand)]
pub enum TxCommands {
    /// Create a new transaction interactively
    Create(TxCreateArgs),

    /// Send a transaction
    Send(TxSendArgs),

    /// Decode a transaction
    Decode(TxDecodeArgs),

    /// Simulate a transaction without broadcasting
    Simulate(TxSimulateArgs),
}

#[derive(Args)]
pub struct TxCreateArgs {}

#[derive(Args)]
pub struct TxSendArgs {
    /// Recipient address
    #[arg(long)]
    pub to: String,

    /// Amount to send (in ZEC)
    #[arg(long)]
    pub amount: f64,

    /// Optional memo field
    #[arg(long)]
    pub memo: Option<String>,

    /// Sender address or key
    #[arg(long)]
    pub from: Option<String>,

    /// Private key in WIF format (optional, will prompt if not provided)
    #[arg(short = 'k', long)]
    pub private_key: Option<String>,
}

#[derive(Args)]
pub struct TxDecodeArgs {
    /// Transaction hash or hex
    pub tx: String,
}

#[derive(Args)]
pub struct TxSimulateArgs {
    /// Transaction file path
    pub file: String,
}

#[derive(Args)]
pub struct AddrArgs {
    #[command(subcommand)]
    pub command: AddrCommands,
}

#[derive(Subcommand)]
pub enum AddrCommands {
    /// Generate a new address
    Generate(AddrGenerateArgs),

    /// Validate an address
    Validate(AddrValidateArgs),

    /// Check address balance
    Balance(AddrBalanceArgs),

    /// Export keys for an address
    ExportKeys(AddrExportKeysArgs),
}

#[derive(Args)]
pub struct AddrGenerateArgs {
    /// Address type (transparent, sapling, orchard)
    #[arg(short, long, default_value = "sapling")]
    pub addr_type: String,

    /// Optional label for the address
    #[arg(short, long)]
    pub label: Option<String>,
}

#[derive(Args)]
pub struct AddrValidateArgs {
    /// Address to validate
    pub address: String,
}

#[derive(Args)]
pub struct AddrBalanceArgs {
    /// Address to check balance for
    pub address: String,
}

#[derive(Args)]
pub struct AddrExportKeysArgs {
    /// Address to export keys for
    pub address: String,
}

#[derive(Args)]
pub struct TestArgs {
    #[command(subcommand)]
    pub command: TestCommands,
}

#[derive(Subcommand)]
pub enum TestCommands {
    /// Start the test harness
    Start(TestStartArgs),

    /// Run a test scenario
    Scenario(TestScenarioArgs),

    /// Trigger a chain reorganization
    Reorg(TestReorgArgs),

    /// Mine blocks
    Mine(TestMineArgs),
}

#[derive(Args)]
pub struct TestStartArgs {}

#[derive(Args)]
pub struct TestScenarioArgs {
    /// Scenario name to run
    pub name: String,
}

#[derive(Args)]
pub struct TestReorgArgs {
    /// Block height to reorg from
    pub height: u64,
}

#[derive(Args)]
pub struct TestMineArgs {
    /// Number of blocks to mine
    pub count: u64,
}

#[derive(Args)]
pub struct UiArgs {
    /// Port to run UI on
    #[arg(short, long, default_value = "3000")]
    pub port: u16,
}

#[derive(Args)]
pub struct NodeArgs {
    #[command(subcommand)]
    pub command: NodeCommands,
}

#[derive(Subcommand)]
pub enum NodeCommands {
    /// Get node information
    Info(NodeInfoArgs),

    /// Get block information
    GetBlock(GetBlockArgs),

    /// Get transaction information
    GetTx(GetTxArgs),

    /// Get balance
    GetBalance(GetBalanceArgs),

    /// List UTXOs
    ListUtxos(ListUtxosArgs),

    /// Send raw transaction
    SendTx(SendTxArgs),

    /// Mine blocks (regtest only)
    Mine(MineArgs),
}

#[derive(Args)]
pub struct NodeInfoArgs {}

#[derive(Args)]
pub struct GetBlockArgs {
    /// Block height
    #[arg(long)]
    pub height: Option<u64>,

    /// Block hash
    #[arg(long)]
    pub hash: Option<String>,

    /// Show verbose output
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Args)]
pub struct GetTxArgs {
    /// Transaction ID
    pub txid: String,

    /// Return raw hex instead of parsed data
    #[arg(long)]
    pub hex: bool,
}

#[derive(Args)]
pub struct GetBalanceArgs {
    /// Specific address to check (requires addressindex)
    #[arg(long)]
    pub address: Option<String>,
}

#[derive(Args)]
pub struct ListUtxosArgs {
    /// Specific address to check (requires addressindex)
    #[arg(long)]
    pub address: Option<String>,

    /// Minimum confirmations
    #[arg(long)]
    pub min_conf: Option<u32>,

    /// Maximum confirmations
    #[arg(long)]
    pub max_conf: Option<u32>,
}

#[derive(Args)]
pub struct SendTxArgs {
    /// Raw transaction hex
    pub hex: String,
}

#[derive(Args)]
pub struct MineArgs {
    /// Number of blocks to mine
    #[arg(default_value = "1")]
    pub blocks: u32,

    /// Show verbose output
    #[arg(short, long)]
    pub verbose: bool,
}
