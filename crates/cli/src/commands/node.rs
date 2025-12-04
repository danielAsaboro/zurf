use super::*;
use zev_core::RpcClient;

pub async fn execute(args: &NodeArgs) -> anyhow::Result<()> {
    match &args.command {
        NodeCommands::Info(args) => info(args).await,
        NodeCommands::GetBlock(args) => get_block(args).await,
        NodeCommands::GetTx(args) => get_tx(args).await,
        NodeCommands::GetBalance(args) => get_balance(args).await,
        NodeCommands::ListUtxos(args) => list_utxos(args).await,
        NodeCommands::SendTx(args) => send_tx(args).await,
        NodeCommands::Mine(args) => mine(args).await,
    }
}

async fn info(_args: &NodeInfoArgs) -> anyhow::Result<()> {
    println!("🌐 Fetching Node Information\n");

    let config = get_config()?;
    let rpc = RpcClient::new(&config);

    // Get blockchain info
    match rpc.get_blockchain_info().await {
        Ok(info) => {
            println!("📊 Blockchain Info:");
            println!("   Chain: {}", info.chain);
            println!("   Blocks: {}", info.blocks);
            println!("   Headers: {}", info.headers);
            println!("   Best Block: {}", &info.bestblockhash[..16]);
            println!("   Difficulty: {:.2}", info.difficulty);
            println!("   Verification Progress: {:.2}%", info.verificationprogress * 100.0);
            println!();
        }
        Err(e) => {
            eprintln!("❌ Failed to get blockchain info: {}", e);
        }
    }

    // Get network info
    match rpc.get_network_info().await {
        Ok(info) => {
            println!("🌍 Network Info:");
            println!("   Version: {}", info.version);
            println!("   Subversion: {}", info.subversion);
            println!("   Protocol: {}", info.protocolversion);
            println!("   Connections: {}", info.connections);
            println!();
        }
        Err(e) => {
            eprintln!("❌ Failed to get network info: {}", e);
        }
    }

    // Get mining info
    match rpc.get_mining_info().await {
        Ok(info) => {
            println!("⛏️  Mining Info:");
            println!("   Blocks: {}", info.blocks);
            println!("   Difficulty: {:.8}", info.difficulty);
            println!("   Network Sol/s: {:.2}", info.network_solps);
            println!("   Pooled Tx: {}", info.pooledtx);
            println!();
        }
        Err(e) => {
            eprintln!("❌ Failed to get mining info: {}", e);
        }
    }

    Ok(())
}

async fn get_block(args: &GetBlockArgs) -> anyhow::Result<()> {
    println!("🔍 Fetching Block Information\n");

    let config = get_config()?;
    let rpc = RpcClient::new(&config);

    let hash = if let Some(height) = args.height {
        // Get block hash from height
        match rpc.get_block_hash(height).await {
            Ok(h) => h,
            Err(e) => {
                eprintln!("❌ Failed to get block hash for height {}: {}", height, e);
                return Ok(());
            }
        }
    } else if let Some(hash) = &args.hash {
        hash.clone()
    } else {
        eprintln!("❌ Either --height or --hash must be specified");
        return Ok(());
    };

    match rpc.get_block(&hash, Some(1)).await {
        Ok(block) => {
            println!("📦 Block Information:");
            println!("   Hash: {}", block.hash);
            println!("   Height: {}", block.height);
            println!("   Confirmations: {}", block.confirmations);
            println!("   Time: {}", block.time);
            println!("   Version: {}", block.version);
            println!("   Merkle Root: {}", block.merkle_root);
            println!("   Difficulty: {:.8}", block.difficulty);
            println!("   Transactions: {}", block.tx.len());

            if args.verbose {
                println!("\n   Transaction IDs:");
                for (i, txid) in block.tx.iter().enumerate() {
                    println!("   {}. {}", i + 1, txid);
                }
            }

            if let Some(prev) = &block.previous_block_hash {
                println!("\n   Previous Block: {}", prev);
            }
            if let Some(next) = &block.next_block_hash {
                println!("   Next Block: {}", next);
            }
        }
        Err(e) => {
            eprintln!("❌ Failed to get block: {}", e);
        }
    }

    Ok(())
}

async fn get_tx(args: &GetTxArgs) -> anyhow::Result<()> {
    println!("🔍 Fetching Transaction Information\n");

    let config = get_config()?;
    let rpc = RpcClient::new(&config);

    if args.hex {
        // Get raw hex
        match rpc.get_raw_transaction_hex(&args.txid).await {
            Ok(hex) => {
                println!("📄 Raw Transaction (Hex):");
                println!("{}", hex);
            }
            Err(e) => {
                eprintln!("❌ Failed to get transaction: {}", e);
            }
        }
    } else {
        // Get verbose transaction
        match rpc.get_raw_transaction(&args.txid, true).await {
            Ok(tx) => {
                println!("💸 Transaction Information:");
                println!("   TxID: {}", tx.txid);
                println!("   Version: {}", tx.version);
                println!("   Locktime: {}", tx.locktime);

                if let Some(height) = tx.expiry_height {
                    println!("   Expiry Height: {}", height);
                }

                if let Some(confirmations) = tx.confirmations {
                    println!("   Confirmations: {}", confirmations);
                }

                if let Some(blockhash) = &tx.blockhash {
                    println!("   Block Hash: {}", blockhash);
                }

                println!("\n   Inputs ({}):", tx.vin.len());
                for (i, input) in tx.vin.iter().enumerate() {
                    if let Some(txid) = &input.txid {
                        println!("   {}. {}:{}", i + 1, txid, input.vout.unwrap_or(0));
                    } else if let Some(coinbase) = &input.coinbase {
                        println!("   {}. Coinbase: {}", i + 1, coinbase);
                    }
                }

                println!("\n   Outputs ({}):", tx.vout.len());
                for output in tx.vout.iter() {
                    println!("   {}. {} ZEC", output.n, output.value);
                    if let Some(addrs) = &output.script_pub_key.addresses {
                        println!("      → {}", addrs.join(", "));
                    }
                }

                if let Some(v_spend) = &tx.v_shielded_spend {
                    println!("\n   Shielded Spends: {}", v_spend.len());
                }

                if let Some(v_output) = &tx.v_shielded_output {
                    println!("   Shielded Outputs: {}", v_output.len());
                }
            }
            Err(e) => {
                eprintln!("❌ Failed to get transaction: {}", e);
            }
        }
    }

    Ok(())
}

async fn get_balance(args: &GetBalanceArgs) -> anyhow::Result<()> {
    println!("💰 Checking Balance\n");

    let config = get_config()?;
    let rpc = RpcClient::new(&config);

    if let Some(address) = &args.address {
        // Get balance for specific address (requires addressindex)
        match rpc.get_address_balance(vec![address.clone()]).await {
            Ok(balance) => {
                let zec_balance = balance.balance as f64 / 100_000_000.0;
                let zec_received = balance.received as f64 / 100_000_000.0;

                println!("📬 Address: {}", address);
                println!("   Balance: {:.8} ZEC ({} zatoshis)", zec_balance, balance.balance);
                println!("   Received: {:.8} ZEC ({} zatoshis)", zec_received, balance.received);
            }
            Err(e) => {
                eprintln!("❌ Failed to get address balance: {}", e);
                eprintln!("   Note: Address index may need to be enabled in zcashd");
            }
        }
    } else {
        // Get wallet balance
        match rpc.get_balance().await {
            Ok(balance) => {
                println!("💼 Wallet Balance: {:.8} ZEC", balance);
            }
            Err(e) => {
                eprintln!("❌ Failed to get wallet balance: {}", e);
            }
        }

        // Get total balance (transparent + shielded)
        match rpc.z_get_total_balance().await {
            Ok(balance) => {
                if let Some(transparent) = balance.get("transparent").and_then(|v| v.as_str()) {
                    println!("   Transparent: {} ZEC", transparent);
                }
                if let Some(private) = balance.get("private").and_then(|v| v.as_str()) {
                    println!("   Private: {} ZEC", private);
                }
                if let Some(total) = balance.get("total").and_then(|v| v.as_str()) {
                    println!("   Total: {} ZEC", total);
                }
            }
            Err(_) => {
                // Silent fail - wallet might not have z-addresses
            }
        }
    }

    Ok(())
}

async fn list_utxos(args: &ListUtxosArgs) -> anyhow::Result<()> {
    println!("📋 Listing UTXOs\n");

    let config = get_config()?;
    let rpc = RpcClient::new(&config);

    if let Some(address) = &args.address {
        // Get UTXOs for specific address (requires addressindex)
        match rpc.get_address_utxos(vec![address.clone()]).await {
            Ok(utxos) => {
                if utxos.is_empty() {
                    println!("   No UTXOs found for address");
                } else {
                    println!("   Found {} UTXO(s):\n", utxos.len());
                    for utxo in utxos {
                        let zec_amount = utxo.satoshis as f64 / 100_000_000.0;
                        println!("   • {}:{}", utxo.txid, utxo.vout);
                        println!("     Amount: {:.8} ZEC", zec_amount);
                        println!("     Height: {}", utxo.height);
                        println!("     Confirmations: {}", utxo.confirmations);
                        println!();
                    }
                }
            }
            Err(e) => {
                eprintln!("❌ Failed to get address UTXOs: {}", e);
                eprintln!("   Note: Address index may need to be enabled in zcashd");
            }
        }
    } else {
        // List all wallet UTXOs
        match rpc.list_unspent(args.min_conf, args.max_conf, None).await {
            Ok(utxos) => {
                if utxos.is_empty() {
                    println!("   No UTXOs found in wallet");
                } else {
                    let total: i64 = utxos.iter().map(|u| u.satoshis).sum();
                    let total_zec = total as f64 / 100_000_000.0;

                    println!("   Found {} UTXO(s) - Total: {:.8} ZEC\n", utxos.len(), total_zec);

                    for utxo in utxos {
                        let zec_amount = utxo.satoshis as f64 / 100_000_000.0;
                        println!("   • {}:{}", utxo.txid, utxo.vout);
                        println!("     Amount: {:.8} ZEC", zec_amount);
                        println!("     Address: {}", utxo.address);
                        println!("     Confirmations: {}", utxo.confirmations);
                        println!();
                    }
                }
            }
            Err(e) => {
                eprintln!("❌ Failed to list UTXOs: {}", e);
            }
        }
    }

    Ok(())
}

async fn send_tx(args: &SendTxArgs) -> anyhow::Result<()> {
    println!("📤 Sending Transaction\n");

    let config = get_config()?;
    let rpc = RpcClient::new(&config);

    match rpc.send_raw_transaction(&args.hex).await {
        Ok(txid) => {
            println!("✅ Transaction Sent!");
            println!("   TxID: {}", txid);
        }
        Err(e) => {
            eprintln!("❌ Failed to send transaction: {}", e);
        }
    }

    Ok(())
}

async fn mine(args: &MineArgs) -> anyhow::Result<()> {
    let config = get_config()?;
    let rpc = RpcClient::new(&config);

    println!("⛏️  Mining {} block(s)...\n", args.blocks);

    match rpc.generate(args.blocks).await {
        Ok(hashes) => {
            println!("✅ Mined {} block(s)!", hashes.len());
            if args.verbose {
                println!("\n   Block Hashes:");
                for (i, hash) in hashes.iter().enumerate() {
                    println!("   {}. {}", i + 1, hash);
                }
            }
        }
        Err(e) => {
            eprintln!("❌ Failed to mine blocks: {}", e);
            eprintln!("   Note: Mining only works in regtest mode");
        }
    }

    Ok(())
}
