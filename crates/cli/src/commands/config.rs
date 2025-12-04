use super::ConfigArgs;
use zev_types::ZevConfig;

pub async fn execute(args: &ConfigArgs) -> anyhow::Result<()> {
    let config_path = std::env::current_dir()?.join(".zev/config.toml");

    if !config_path.exists() {
        println!("❌ No configuration found");
        println!("Run 'zev init' first");
        return Ok(());
    }

    if args.show {
        let config = ZevConfig::load(&config_path).map_err(|e| anyhow::anyhow!(e))?;
        let config_str = toml::to_string_pretty(&config)?;
        println!("{}", config_str);
    } else if args.edit {
        println!("Opening configuration file: {}", config_path.display());
        // TODO: Open in user's default editor
        println!("🚧 Auto-edit coming soon! For now, edit manually:");
        println!("  {}", config_path.display());
    } else {
        println!("Configuration file: {}", config_path.display());
        println!("\nUse:");
        println!("  --show  to display configuration");
        println!("  --edit  to edit configuration");
    }

    Ok(())
}
