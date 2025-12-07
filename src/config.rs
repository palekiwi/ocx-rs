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

/// Start configuration for running containers
#[derive(Debug, Clone)]
pub struct StartConfig {
    /// Image tag to run
    pub tag: String,

    /// Workspace directory to mount
    pub workspace: PathBuf,

    /// Container name (optional, will be generated if not provided)
    pub name: Option<String>,

    /// Additional command arguments
    pub args: Vec<String>,
}

impl StartConfig {
    pub fn new(tag: String, workspace: PathBuf) -> Self {
        Self {
            tag,
            workspace,
            name: None,
            args: Vec::new(),
        }
    }

    /// Get or generate a container name
    pub fn get_or_generate_name(&self) -> String {
        if let Some(name) = &self.name {
            name.clone()
        } else {
            format!("ocx-{}", uuid::Uuid::new_v4().simple())
        }
    }

    /// Validates the configuration
    pub fn validate(&self) -> crate::error::Result<()> {
        // Check if workspace exists
        if !self.workspace.exists() {
            return Err(crate::error::OcxError::WorkspaceNotFound(
                self.workspace.display().to_string(),
            ));
        }

        // Validate tag is not empty
        if self.tag.is_empty() {
            return Err(crate::error::OcxError::InvalidVersion(
                "Image tag cannot be empty".to_string(),
            ));
        }

        Ok(())
    }
}
