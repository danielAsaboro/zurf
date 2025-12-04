use super::InitArgs;
use dialoguer::{theme::ColorfulTheme, Confirm, Select};
use std::fs;
use std::path::PathBuf;
use zev_types::{ChainType, NodeType, ZevConfig};

pub async fn execute(args: &InitArgs) -> anyhow::Result<()> {
    println!("Initializing Zev environment...");

    let base_dir = if let Some(path) = &args.path {
        PathBuf::from(path)
    } else {
        std::env::current_dir()?
    };

    // Create .zev directory
    let zev_dir = base_dir.join(".zev");
    fs::create_dir_all(&zev_dir)?;
    println!("✓ Created directory: {}", zev_dir.display());

    // Interactive configuration
    let config = if args.yes {
        ZevConfig::default()
    } else {
        interactive_config()?
    };

    // Save configuration
    let config_path = zev_dir.join("config.toml");
    config.save(&config_path).map_err(|e| anyhow::anyhow!(e))?;
    println!("✓ Configuration saved to: {}", config_path.display());

    // Copy docker-compose.yml
    create_docker_compose(&zev_dir, &config)?;

    println!("\n✅ Zev environment initialized!");
    println!("\nConfiguration file: {}", config_path.display());
    println!("Docker Compose file: {}", zev_dir.join("docker-compose.yml").display());
    println!("\nTo view configuration: zev config --show");

    Ok(())
}

fn interactive_config() -> anyhow::Result<ZevConfig> {
    let mut config = ZevConfig::default();

    // Node selection
    let node_options = vec!["Zebra (recommended)", "zcashd"];
    let node_selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Which Zcash node would you like to use?")
        .items(&node_options)
        .default(0)
        .interact()?;

    config.network.node_type = match node_selection {
        0 => NodeType::Zebra,
        _ => NodeType::Zcashd,
    };

    // Chain selection
    let chain_options = vec!["Regtest (local)", "Testnet", "Mainnet"];
    let chain_selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Which network?")
        .items(&chain_options)
        .default(0)
        .interact()?;

    config.network.chain = match chain_selection {
        0 => ChainType::Regtest,
        1 => ChainType::Testnet,
        _ => ChainType::Mainnet,
    };

    // Web UI
    let enable_ui = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Enable Web UI?")
        .default(true)
        .interact()?;

    config.web_ui.enabled = enable_ui;

    Ok(config)
}

fn create_docker_compose(dir: &PathBuf, config: &ZevConfig) -> anyhow::Result<()> {
    let (node_name, node_image, network_name) = match config.network.node_type {
        NodeType::Zebra => ("zebra", "zfnd/zebra", match config.network.chain {
            ChainType::Mainnet => "Mainnet",
            ChainType::Testnet => "Testnet",
            ChainType::Regtest => "Regtest",
        }),
        NodeType::Zcashd => ("zcashd", "electriccoinco/zcashd", match config.network.chain {
            ChainType::Mainnet => "mainnet",
            ChainType::Testnet => "testnet",
            ChainType::Regtest => "regtest",
        }),
    };

    let rpc_port = match config.network.chain {
        ChainType::Mainnet => "8232",
        _ => "18232",
    };

    // Create Docker Compose file
    let compose_content = format!(
        r#"services:
  zebra:
    container_name: zev-{}
    image: {}
    platform: linux/amd64
    restart: unless-stopped
    volumes:
      - zebrad-cache:/home/zebra/.cache/zebra
    tty: true
    ports:
      - "{}:{}"
    configs:
      - source: zebra-config
        target: /home/zebra/.config/zebrad.toml

  lightwalletd:
    image: electriccoinco/lightwalletd
    platform: linux/amd64
    container_name: zev-lightwalletd
    depends_on:
      zebra:
        condition: service_started
    restart: unless-stopped
    environment:
      - LWD_GRPC_PORT=9067
      - LWD_HTTP_PORT=9068
    configs:
      - source: lwd_config
        target: /etc/lightwalletd/zcash.conf
    volumes:
      - lwd-cache:/var/lib/lightwalletd/db
    command: >
      --no-tls-very-insecure
      --grpc-bind-addr=0.0.0.0:9067
      --http-bind-addr=0.0.0.0:9068
      --zcash-conf-path=/etc/lightwalletd/zcash.conf
      --data-dir=/var/lib/lightwalletd/db
      --log-file=/dev/stdout
      --log-level=7
    ports:
      - "9067:9067"
      - "9068:9068"

configs:
  zebra-config:
    content: |
      [network]
      network = "{}"
      listen_addr = "0.0.0.0"
      cache_dir = "/home/zebra/.cache/zebra"

      [rpc]
      listen_addr = "0.0.0.0:{}"
      cookie_dir = "/home/zebra/.cache/zebra"
      enable_cookie_auth = false

      [state]
      cache_dir = "/home/zebra/.cache/zebra"

      [tracing]
      use_color = true

  lwd_config:
    content: |
      rpcpassword=none
      rpcbind=zebra
      rpcport={}

volumes:
  zebrad-cache:
    driver: local
  lwd-cache:
    driver: local
"#,
        node_name,
        node_image,
        rpc_port,
        rpc_port,
        network_name,
        rpc_port,
        rpc_port
    );

    let compose_path = dir.join("docker-compose.yml");
    fs::write(&compose_path, compose_content)?;
    println!("✓ Created: {}", compose_path.display());

    Ok(())
}
