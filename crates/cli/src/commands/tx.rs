use super::*;
use dialoguer::{theme::ColorfulTheme, Confirm, Input, Password, Select};
use zev_core::{
    AddressBuilder, RpcClient, SelectionStrategy, SigningKey,
    TransactionParser, TransactionWorkflow, UtxoSelector,
};

pub async fn execute(args: &TxArgs) -> anyhow::Result<()> {
    match &args.command {
        TxCommands::Create(args) => create(args).await,
        TxCommands::Send(args) => send(args).await,
        TxCommands::Decode(args) => decode(args).await,
        TxCommands::Simulate(args) => simulate(args).await,
    }
}

async fn create(_args: &TxCreateArgs) -> anyhow::Result<()> {
    println!("🔨 Interactive Transaction Builder");
    println!("──────────────────────────────────\n");

    // Transaction type selection
    let tx_types = vec!["Transparent", "Shielded (Sapling)", "Shielded (Orchard)"];
    let tx_type_idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select transaction type")
        .items(&tx_types)
        .default(0)
        .interact()?;

    if tx_type_idx != 0 {
        println!("⚠️  Shielded transaction creation is experimental");
        println!("💡 Note: Currently implementing full shielded support...");
        println!();

        let proceed = Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Continue with experimental shielded transaction?")
            .default(false)
            .interact()?;

        if !proceed {
            println!("Transaction cancelled.");
            return Ok(());
        }
    }

    // Get configuration
    let config = get_config()?;

    // Create RPC client
    let rpc_url = format!("http://{}:{}", config.rpc.host, config.rpc.port);
    let rpc_client = RpcClient::from_url(rpc_url);

    // Check connection
    println!("🔗 Connecting to Zcash node...");
    if !rpc_client.is_connected().await {
        println!("❌ Cannot connect to Zcash node");
        println!("💡 Make sure your node is running:");
        println!("   zev start");
        return Ok(());
    }
    println!("✅ Connected to node\n");

    // Get recipient
    let to: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("To address")
        .interact_text()?;

    // Validate recipient address
    if let Err(e) = AddressBuilder::create_script_from_address(&to) {
        println!("❌ Invalid recipient address: {}", e);
        return Ok(());
    }

    // Get amount in ZEC
    let amount_zec: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Amount (ZEC)")
        .interact_text()?;

    let amount_f64: f64 = amount_zec.parse()?;
    let amount_zatoshis = (amount_f64 * 100_000_000.0) as u64;

    // Optional: from address (if not specified, use all wallet UTXOs)
    let from_str: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("From address (optional, press Enter for any)")
        .allow_empty(true)
        .interact_text()?;

    let from_address = if from_str.is_empty() {
        None
    } else {
        Some(from_str.clone())
    };

    // Change address (default to from address)
    let change_str: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Change address (optional, press Enter to use from address)")
        .allow_empty(true)
        .interact_text()?;

    let change_address = if change_str.is_empty() {
        from_address.clone()
    } else {
        Some(change_str)
    };

    println!("\n📋 Transaction Summary:");
    println!("──────────────────────────────────");
    println!("Type:   Transparent");
    if let Some(ref f) = from_address {
        println!("From:   {}", f);
    } else {
        println!("From:   Any wallet UTXO");
    }
    println!("To:     {}", to);
    println!("Amount: {} ZEC ({} zatoshis)", amount_f64, amount_zatoshis);
    println!("──────────────────────────────────\n");

    // Confirm before building
    let confirm = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Build this transaction?")
        .default(true)
        .interact()?;

    if !confirm {
        println!("Transaction cancelled");
        return Ok(());
    }

    println!("\n🔨 Building transparent transaction...");

    // Create UTXO selector
    let utxo_selector = UtxoSelector::new(rpc_client.clone(), SelectionStrategy::SmallestFirst);

    // Build the transaction
    match utxo_selector
        .build_transaction(&to, amount_zatoshis, from_address, change_address, 1000)
        .await
    {
        Ok(builder) => {
            println!("✅ Transaction built successfully!\n");

            println!("📊 Transaction Details:");
            println!("──────────────────────────────────");
            println!("Inputs:        {}", builder.input_count());
            println!("Outputs:       {}", builder.output_count());

            if let Some(input_val) = builder.input_value() {
                println!("Input value:   {} ZEC", input_val as f64 / 100_000_000.0);
            }

            let output_val = builder.output_value();
            println!("Output value:  {} ZEC", output_val as f64 / 100_000_000.0);

            if let Some(fee) = builder.fee() {
                println!("Fee:           {} zatoshis ({} ZEC)", fee, fee as f64 / 100_000_000.0);
            }

            println!("Size estimate: {} bytes", builder.estimate_size());
            println!("──────────────────────────────────\n");

            println!("⚠️  Transaction signing and broadcasting not yet implemented");
            println!("💡 Next steps:");
            println!("   • Add private key management");
            println!("   • Implement ECDSA signing for transparent inputs");
            println!("   • Broadcast signed transaction via RPC");
            println!("\n✨ Transaction structure is ready for signing!");
        }
        Err(e) => {
            println!("❌ Failed to build transaction: {}", e);
            println!("\n💡 Common issues:");
            println!("   • Insufficient funds in wallet/address");
            println!("   • Invalid address format");
            println!("   • Node not fully synced");
        }
    }

    Ok(())
}


async fn send(args: &TxSendArgs) -> anyhow::Result<()> {
    println!("📤 Sending Transaction");
    println!("──────────────────────────────────");
    println!("To:     {}", args.to);
    println!("Amount: {} ZEC", args.amount);
    if let Some(ref memo) = args.memo {
        println!("Memo:   {}", memo);
    }
    if let Some(ref from) = args.from {
        println!("From:   {}", from);
    }
    println!("──────────────────────────────────\n");

    // Get configuration
    let config = get_config()?;

    // Create RPC client
    let rpc_url = format!("http://{}:{}", config.rpc.host, config.rpc.port);
    let rpc_client = RpcClient::from_url(rpc_url);

    // Check connection
    if !rpc_client.is_connected().await {
        println!("❌ Cannot connect to Zcash node");
        println!("💡 Make sure your node is running: zev start");
        return Ok(());
    }

    // Get private key
    let private_key_wif = if let Some(ref key) = args.private_key {
        key.clone()
    } else {
        println!("\n⚠️  Private key required for signing");
        println!("💡 You can provide it with --private-key or enter it now\n");

        Password::with_theme(&ColorfulTheme::default())
            .with_prompt("Private key (WIF format)")
            .interact()?
    };

    // Parse private key
    println!("🔑 Loading private key...");
    let signing_key = match SigningKey::from_wif(&private_key_wif) {
        Ok(key) => key,
        Err(e) => {
            println!("❌ Invalid private key: {}", e);
            println!("💡 Make sure the key is in WIF format (starts with K, L, or 5 for mainnet, c for testnet)");
            return Ok(());
        }
    };

    println!("✅ Private key loaded");

    // Parse amount
    let amount_zatoshis = (args.amount * 100_000_000.0) as u64;

    // Confirm before sending
    println!("\n⚠️  You are about to send real funds!");
    let confirm = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Continue with transaction?")
        .default(false)
        .interact()?;

    if !confirm {
        println!("Transaction cancelled");
        return Ok(());
    }

    // Create transaction workflow
    println!("\n🔨 Building and signing transaction...");
    let workflow = TransactionWorkflow::new(rpc_client.clone());

    match workflow
        .send_transaction(
            &args.to,
            amount_zatoshis,
            &signing_key,
            args.from.clone(),
            args.from.clone(), // Use from as change address
            1000,
        )
        .await
    {
        Ok(txid) => {
            println!("\n✅ Transaction broadcast successfully!");
            println!("──────────────────────────────────");
            println!("Transaction ID: {}", txid);
            println!("──────────────────────────────────");
            println!("\n💡 You can track your transaction:");
            println!("   zev node get-tx {}", txid);
        }
        Err(e) => {
            println!("\n❌ Transaction failed: {}", e);
            println!("\n💡 Common issues:");
            println!("   • Insufficient funds");
            println!("   • Invalid private key for address");
            println!("   • Network issues");
            println!("   • Node not fully synced");
        }
    }

    Ok(())
}

async fn decode(args: &TxDecodeArgs) -> anyhow::Result<()> {
    println!("🔍 Decoding Transaction");
    println!("──────────────────────────────────");
    println!("Transaction: {}", args.tx);
    println!("──────────────────────────────────\n");

    // Check if it's a hash or hex
    let is_hash = args.tx.len() == 64 && args.tx.chars().all(|c| c.is_ascii_hexdigit());

    if is_hash {
        println!("📍 Detected transaction hash");
        println!("⚠️  Fetching transaction from network not yet implemented");
        println!("💡 To decode, provide the full transaction hex data");
    } else {
        println!("📍 Detected transaction hex data");

        match TransactionParser::parse_hex(&args.tx) {
            Ok(parsed_tx) => {
                println!("✅ Transaction Parsed Successfully\n");

                println!("📋 Transaction Details:");
                println!("──────────────────────────────────");
                println!("Transaction ID:  {}", parsed_tx.txid);
                println!("Version:         {} ({})", parsed_tx.version, TransactionParser::get_tx_type(parsed_tx.version));
                println!("Lock Time:       {}", parsed_tx.lock_time);
                if let Some(expiry) = parsed_tx.expiry_height {
                    println!("Expiry Height:   {}", expiry);
                }
                if let Some(fee) = parsed_tx.fee {
                    println!("Fee:             {} zatoshis ({} ZEC)", fee, fee as f64 / 100_000_000.0);
                }
                println!();

                println!("📥 Transparent Inputs:  {}", parsed_tx.transparent_inputs.len());
                println!("📤 Transparent Outputs: {}", parsed_tx.transparent_outputs.len());
                println!("🔒 Sapling Spends:      {}", parsed_tx.sapling_spends.len());
                println!("🔓 Sapling Outputs:     {}", parsed_tx.sapling_outputs.len());
                println!("🌳 Orchard Actions:     {}", parsed_tx.orchard_actions.len());

                println!("\n⚠️  Full transaction field parsing coming soon!");
                println!("💡 Currently showing basic transaction structure");
            }
            Err(e) => {
                println!("❌ Failed to parse transaction");
                println!("Error: {}", e);
                println!("\n💡 Make sure the transaction hex is valid");
            }
        }
    }

    Ok(())
}

async fn simulate(args: &TxSimulateArgs) -> anyhow::Result<()> {
    println!("🧪 Simulating Transaction");
    println!("──────────────────────────────────");
    println!("File: {}", args.file);
    println!("──────────────────────────────────\n");

    println!("⚠️  Transaction simulation not yet implemented");
    println!("💡 This will validate the transaction without broadcasting");

    Ok(())
}
