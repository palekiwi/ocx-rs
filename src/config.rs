use std::path::PathBuf;

/// Build configuration for the Docker image
#[derive(Debug, Clone)]
pub struct BuildConfig {
    /// OpenCode version to install
    pub version: String,

    /// Image tag
    pub tag: String,

    /// Whether to use Docker build cache
    pub no_cache: bool,

    /// Path to the Dockerfile
    pub dockerfile_path: PathBuf,

    /// Build context directory
    pub context_path: PathBuf,
}

impl BuildConfig {
    pub fn new(version: String, tag: String, no_cache: bool) -> Self {
        Self {
            version,
            tag,
            no_cache,
            dockerfile_path: PathBuf::from("Dockerfile"),
            context_path: PathBuf::from("."),
        }
    }

    /// Validates the configuration
    pub fn validate(&self) -> crate::error::Result<()> {
        // Check if Dockerfile exists
        if !self.dockerfile_path.exists() {
            return Err(crate::error::OcxError::DockerfileNotFound(
                self.dockerfile_path.display().to_string(),
            ));
        }

        // Validate version format (basic check)
        if self.version.is_empty() {
            return Err(crate::error::OcxError::InvalidVersion(
                "Version cannot be empty".to_string(),
            ));
        }

        Ok(())
    }
}
