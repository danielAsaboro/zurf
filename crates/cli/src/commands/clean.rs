use super::CleanArgs;
use dialoguer::{theme::ColorfulTheme, Confirm};
use tokio::sync::mpsc;
use zev_core::network::LocalNetwork;
use zev_types::ZevConfig;

pub async fn execute(args: &CleanArgs) -> anyhow::Result<()> {
    let config_path = std::env::current_dir()?.join(".zev/config.toml");
    if !config_path.exists() {
        println!("❌ No configuration found");
        println!("   Run 'zev init' first");
        return Ok(());
    }

    if !args.force {
        let confirm = Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("This will remove ALL blockchain data and Docker volumes. Continue?")
            .default(false)
            .interact()?;

        if !confirm {
            println!("❌ Cancelled");
            return Ok(());
        }
    }

    println!("🧹 Cleaning up Zev environment...");

    let config = ZevConfig::load(&config_path).map_err(|e| anyhow::anyhow!(e))?;

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let mut network = LocalNetwork::new(config, event_tx);

    match network.clean().await {
        Ok(_) => {
            println!("✅ Environment cleaned successfully");
            println!("\n💡 To start fresh, run:");
            println!("   zev init");
            Ok(())
        }
        Err(e) => {
            anyhow::bail!("❌ Failed to clean environment: {}", e)
        }
    }
}
