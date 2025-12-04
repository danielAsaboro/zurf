use super::StopArgs;
use tokio::sync::mpsc;
use zev_core::network::LocalNetwork;
use zev_types::ZevConfig;

pub async fn execute(_args: &StopArgs) -> anyhow::Result<()> {
    println!("🛑 Stopping local Zcash network...");

    let config_path = std::env::current_dir()?.join(".zev/config.toml");
    if !config_path.exists() {
        anyhow::bail!("❌ No configuration found. Run 'zev init' first.");
    }

    let config = ZevConfig::load(&config_path).map_err(|e| anyhow::anyhow!(e))?;

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let mut network = LocalNetwork::new(config, event_tx);

    match network.stop().await {
        Ok(_) => {
            println!("✅ Network stopped successfully");
            Ok(())
        }
        Err(e) => {
            anyhow::bail!("❌ Failed to stop network: {}", e)
        }
    }
}
