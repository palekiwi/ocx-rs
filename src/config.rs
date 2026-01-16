use std::env;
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

/// Configuration display structure
#[derive(Debug)]
pub struct ConfigDisplay {
    pub docker_host: String,
    pub config_dir: Option<PathBuf>,
    pub cache_dir: Option<PathBuf>,
    pub workspace: PathBuf,
    pub environment_vars: Vec<(String, String)>,
}

impl ConfigDisplay {
    /// Create a new configuration display with current settings
    pub fn new() -> Self {
        let docker_host =
            env::var("DOCKER_HOST").unwrap_or_else(|_| "unix:///var/run/docker.sock".to_string());

        let config_dir = env::var("OCX_CONFIG_DIR")
            .ok()
            .map(PathBuf::from)
            .or_else(|| dirs::config_dir().map(|d| d.join("ocx")));

        let cache_dir = dirs::cache_dir().map(|d| d.join("ocx"));

        let workspace = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        // Collect relevant environment variables
        let env_vars = vec![
            "CONTEXT7_API_KEY",
            "GEMINI_API_KEY",
            "OPENCODE_API_KEY",
            "ZAI_CODING_PLAN_API_KEY",
            "OPENCODE_ENABLE_EXPERIMENTAL_MODELS",
            "OCX_CONFIG_DIR",
            "OCX_RGIGNORE",
            "AGENTS_FORBIDDEN",
            "TERM",
            "TZ",
        ];

        let environment_vars: Vec<(String, String)> = env_vars
            .iter()
            .filter_map(|&key| {
                env::var(key).ok().map(|val| {
                    // Mask API keys for security
                    let masked_val = if key.contains("API_KEY") && !val.is_empty() {
                        format!(
                            "{}...{}",
                            &val[..4.min(val.len())],
                            &val[val.len().saturating_sub(4)..]
                        )
                    } else {
                        val
                    };
                    (key.to_string(), masked_val)
                })
            })
            .collect();

        Self {
            docker_host,
            config_dir,
            cache_dir,
            workspace,
            environment_vars,
        }
    }

    /// Display the configuration in a human-readable format
    pub fn display(&self, verbose: bool) {
        println!("OCX Configuration");
        println!("=================\n");

        println!("Docker:");
        println!("  Host: {}", self.docker_host);
        println!();

        println!("Directories:");
        println!(
            "  Config: {}",
            self.config_dir
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "Not set".to_string())
        );
        println!(
            "  Cache: {}",
            self.cache_dir
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "Not set".to_string())
        );
        println!("  Workspace: {}", self.workspace.display());
        println!();

        if verbose || !self.environment_vars.is_empty() {
            println!("Environment Variables:");
            if self.environment_vars.is_empty() {
                println!("  (none set)");
            } else {
                for (key, value) in &self.environment_vars {
                    println!("  {}: {}", key, value);
                }
            }
            println!();
        }

        if verbose {
            println!("Default Settings:");
            println!("  Image Tag: opencode:latest");
            println!("  Auto-remove: enabled");
            println!("  TTY: enabled");
            println!("  Interactive: enabled");
        }
    }
}
