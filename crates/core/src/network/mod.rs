use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use tokio::sync::mpsc;
use tracing::{debug, info, warn};
use zev_types::{NetworkEvent, ZevConfig};

use crate::{Result, ZevError};

/// Local Zcash network manager
pub struct LocalNetwork {
    config: ZevConfig,
    node_process: Option<Child>,
    lightwalletd_process: Option<Child>,
    event_tx: mpsc::UnboundedSender<NetworkEvent>,
}

impl LocalNetwork {
    pub fn new(
        config: ZevConfig,
        event_tx: mpsc::UnboundedSender<NetworkEvent>,
    ) -> Self {
        Self {
            config,
            node_process: None,
            lightwalletd_process: None,
            event_tx,
        }
    }

    /// Start the local network using Docker Compose
    pub async fn start(&mut self) -> Result<()> {
        info!("Starting local Zcash network...");
        self.send_event(NetworkEvent::Starting);

        // Use Docker Compose to start services
        let docker_compose_path = self.get_docker_compose_path()?;

        let output = Command::new("docker")
            .args(["compose", "-f", docker_compose_path.to_str().unwrap(), "up", "-d"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| ZevError::Docker(format!("Failed to start Docker Compose: {}", e)))?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(ZevError::Docker(format!(
                "Docker Compose failed: {}",
                error
            )));
        }

        info!("Waiting for network to be ready...");
        self.wait_for_ready().await?;

        self.send_event(NetworkEvent::Ready {
            rpc_url: self.config.rpc_url(),
            lightwalletd_url: self.config.lightwalletd_url(),
        });

        Ok(())
    }

    /// Stop the local network
    pub async fn stop(&mut self) -> Result<()> {
        info!("Stopping local Zcash network...");
        self.send_event(NetworkEvent::Shutdown);

        let docker_compose_path = self.get_docker_compose_path()?;

        let output = Command::new("docker")
            .args(["compose", "-f", docker_compose_path.to_str().unwrap(), "down"])
            .output()
            .map_err(|e| ZevError::Docker(format!("Failed to stop Docker Compose: {}", e)))?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            warn!("Docker Compose stop warning: {}", error);
        }

        Ok(())
    }

    /// Get network status
    pub async fn status(&self) -> Result<bool> {
        let docker_compose_path = self.get_docker_compose_path()?;

        let output = Command::new("docker")
            .args(["compose", "-f", docker_compose_path.to_str().unwrap(), "ps", "-q"])
            .output()
            .map_err(|e| ZevError::Docker(format!("Failed to check status: {}", e)))?;

        Ok(!output.stdout.is_empty())
    }

    /// Clean up all data
    pub async fn clean(&mut self) -> Result<()> {
        info!("Cleaning up local network data...");

        // Stop first if running
        if self.status().await? {
            self.stop().await?;
        }

        let docker_compose_path = self.get_docker_compose_path()?;

        let output = Command::new("docker")
            .args([
                "compose",
                "-f",
                docker_compose_path.to_str().unwrap(),
                "down",
                "-v",
            ])
            .output()
            .map_err(|e| ZevError::Docker(format!("Failed to clean: {}", e)))?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(ZevError::Docker(format!("Docker clean failed: {}", error)));
        }

        // Also remove local data directory
        if self.config.data_dir.exists() {
            std::fs::remove_dir_all(&self.config.data_dir)?;
        }

        Ok(())
    }

    fn get_docker_compose_path(&self) -> Result<PathBuf> {
        // First try .zecdev directory (most common case)
        let local_zecdev_path = PathBuf::from(".zecdev/docker-compose.yml");
        if local_zecdev_path.exists() {
            return Ok(local_zecdev_path);
        }

        // Try current directory
        let local_path = PathBuf::from("docker-compose.yml");
        if local_path.exists() {
            return Ok(local_path);
        }

        // Try in the data directory
        let data_path = self.config.data_dir.join("docker-compose.yml");
        if data_path.exists() {
            return Ok(data_path);
        }

        Err(ZevError::Config(
            "docker-compose.yml not found. Run 'zev init' first.".to_string(),
        ))
    }

    async fn wait_for_ready(&self) -> Result<()> {
        use tokio::time::{sleep, Duration};

        let max_attempts = 60; // 60 seconds
        let mut attempts = 0;

        while attempts < max_attempts {
            // Try to connect to RPC
            match reqwest::get(&format!("{}/", self.config.rpc_url())).await {
                Ok(_) => {
                    debug!("RPC endpoint is ready");
                    return Ok(());
                }
                Err(_) => {
                    attempts += 1;
                    sleep(Duration::from_secs(1)).await;
                }
            }
        }

        Err(ZevError::Network(
            "Network failed to become ready within timeout".to_string(),
        ))
    }

    fn send_event(&self, event: NetworkEvent) {
        let _ = self.event_tx.send(event);
    }
}

impl Drop for LocalNetwork {
    fn drop(&mut self) {
        if let Some(mut child) = self.node_process.take() {
            let _ = child.kill();
        }
        if let Some(mut child) = self.lightwalletd_process.take() {
            let _ = child.kill();
        }
    }
}
