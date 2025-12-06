use bollard::Docker;
use crate::error::{OcxError, Result};
use tracing::info;

/// Wrapper around the Bollard Docker client
pub struct DockerClient {
    pub client: Docker,
}

impl DockerClient {
    /// Create a new Docker client connection
    pub fn new() -> Result<Self> {
        let client = Docker::connect_with_local_defaults()
            .map_err(|_| OcxError::DaemonNotAccessible)?;
        Ok(Self { client })
    }

    /// Ping the Docker daemon to verify connectivity
    pub async fn ping(&self) -> Result<()> {
        self.client
            .ping()
            .await
            .map_err(|_| OcxError::DaemonNotAccessible)?;
        info!("Successfully connected to Docker daemon");
        Ok(())
    }

    /// Get the underlying Docker client
    pub fn inner(&self) -> &Docker {
        &self.client
    }
}
