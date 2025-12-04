use clap::{Parser, Subcommand};

use crate::commands::{self, *};

/// Zev Toolkit - Developer tools for Zcash
#[derive(Parser)]
#[command(name = "zev")]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new Zev environment
    Init(InitArgs),

    /// Start the local Zcash network
    Start(StartArgs),

    /// Stop the local Zcash network
    Stop(StopArgs),

    /// Show network status
    Status(StatusArgs),

    /// Clean up all data
    Clean(CleanArgs),

    /// Show configuration
    Config(ConfigArgs),

    /// Transaction operations
    Tx(TxArgs),

    /// Address management
    Addr(AddrArgs),

    /// Testing operations
    Test(TestArgs),

    /// Open web UI
    Ui(UiArgs),

    /// Node RPC operations
    Node(NodeArgs),
}

impl Cli {
    pub async fn execute(&self) -> anyhow::Result<()> {
        match &self.command {
            Commands::Init(args) => commands::init::execute(args).await,
            Commands::Start(args) => commands::start::execute(args).await,
            Commands::Stop(args) => commands::stop::execute(args).await,
            Commands::Status(args) => commands::status::execute(args).await,
            Commands::Clean(args) => commands::clean::execute(args).await,
            Commands::Config(args) => commands::config::execute(args).await,
            Commands::Tx(args) => commands::tx::execute(args).await,
            Commands::Addr(args) => commands::addr::execute(args).await,
            Commands::Test(args) => commands::test::execute(args).await,
            Commands::Ui(args) => commands::ui::execute(args).await,
            Commands::Node(args) => commands::node::execute(args).await,
        }
    }
}
