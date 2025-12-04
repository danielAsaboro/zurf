use super::StatusArgs;
use tokio::sync::mpsc;
use zev_core::{network::LocalNetwork, rpc::RpcClient};
use zev_types::ZevConfig;

pub async fn execute(args: &StatusArgs) -> anyhow::Result<()> {
    let config_path = std::env::current_dir()?.join(".zev/config.toml");
    if !config_path.exists() {
        println!("❌ No configuration found");
        println!("   Run 'zev init' first");
        return Ok(());
    }

    let config = ZevConfig::load(&config_path).map_err(|e| anyhow::anyhow!(e))?;

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let network = LocalNetwork::new(config.clone(), event_tx);

    println!("📊 Zev Network Status");
    println!("─────────────────────────────────────────────");

    // Check if Docker containers are running
    let is_running = network.status().await?;

    if is_running {
        println!("🟢 Status: Running");
        println!("📍 RPC URL: {}", config.rpc_url());
        println!("📍 LightwalletD URL: {}", config.lightwalletd_url());

        if args.verbose {
            // Try to get blockchain info
            println!("\n📦 Blockchain Info:");
            let rpc_client = RpcClient::new(&config);

            match rpc_client.get_block_count().await {
                Ok(height) => {
                    println!("   Block Height: {}", height);
                }
                Err(e) => {
                    println!("   ⚠️  Cannot fetch block height: {}", e);
                    println!("   (Node might still be starting up)");
                }
            }

            match rpc_client.get_blockchain_info().await {
                Ok(info) => {
                    println!("   Chain: {}", info.chain);
                    println!("   Blocks: {}", info.blocks);
                    println!("   Headers: {}", info.headers);
                    println!("   Best Block: {}", &info.bestblockhash[..16]);
                }
                Err(_) => {
                    // Silent fail - node might not be fully ready
                }
            }
        }
    } else {
        println!("🔴 Status: Stopped");
        println!("\n💡 Start the network with: zev start");
    }

    println!("\n⚙️  Configuration:");
    println!("   Node Type: {:?}", config.network.node_type);
    println!("   Chain: {:?}", config.network.chain);
    println!("   Data Dir: {}", config.data_dir.display());
    println!("   Config: {}", config_path.display());

    Ok(())
}
