use super::StartArgs;
use tokio::sync::mpsc;
use zev_core::network::LocalNetwork;
use zev_types::{NetworkEvent, ZevConfig};

pub async fn execute(args: &StartArgs) -> anyhow::Result<()> {
    println!("🚀 Starting local Zcash network...");

    // Load configuration
    let config_path = std::env::current_dir()?.join(".zecdev/config.toml");
    if !config_path.exists() {
        anyhow::bail!("❌ No configuration found. Run 'zev init' first.");
    }

    let config = ZevConfig::load(&config_path).map_err(|e| anyhow::anyhow!(e))?;

    // Create event channel
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();

    // Create and start network
    let mut network = LocalNetwork::new(config.clone(), event_tx);

    // Start in background
    let network_handle = tokio::spawn(async move {
        network.start().await
    });

    // Handle events
    if !args.daemon {
        println!("\n📡 Network Events:");
        println!("─────────────────────────────────────────────");

        // Spawn event listener
        tokio::spawn(async move {
            while let Some(event) = event_rx.recv().await {
                match event {
                    NetworkEvent::Starting => {
                        println!("⏳ Starting Docker containers...");
                    }
                    NetworkEvent::Ready { rpc_url, lightwalletd_url } => {
                        println!("✅ Network is ready!");
                        println!("\n📍 Connection Details:");
                        println!("   RPC:          {}", rpc_url);
                        println!("   LightwalletD: {}", lightwalletd_url);
                        println!("\n💡 Next steps:");
                        println!("   • Check status: zecdev status");
                        println!("   • Stop network: zecdev stop");
                        println!("   • Clean data:   zecdev clean");
                    }
                    NetworkEvent::Shutdown => {
                        println!("🛑 Network is shutting down...");
                    }
                    NetworkEvent::Error(message) => {
                        println!("❌ Error: {}", message);
                    }
                    NetworkEvent::BlockMined { height, hash, timestamp } => {
                        println!("⛏️  Block #{} mined: {} ({})", height, hash, timestamp.format("%H:%M:%S"));
                    }
                    NetworkEvent::Info(msg) => {
                        println!("ℹ️  {}", msg);
                    }
                    NetworkEvent::Warning(msg) => {
                        println!("⚠️  {}", msg);
                    }
                    _ => {
                        // Ignore other events
                    }
                }
            }
        });
    }

    // Wait for network to start
    match network_handle.await? {
        Ok(_) => {
            if args.daemon {
                println!("✅ Network started in background");
                println!("   Run 'zev status' to check status");
            } else {
                println!("\n✅ Network started successfully");
                println!("   Press Ctrl+C to stop");

                // Keep running
                tokio::signal::ctrl_c().await?;
                println!("\n\n🛑 Stopping network...");
            }
            Ok(())
        }
        Err(e) => {
            anyhow::bail!("❌ Failed to start network: {}", e)
        }
    }
}
