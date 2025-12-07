use bollard::query_parameters::BuildImageOptionsBuilder;
use bollard::Docker;
use bollard::body_full;
use bytes::Bytes;
use colored::Colorize;
use futures::StreamExt;
use std::collections::HashMap;
use std::path::Path;
use tar::Builder;
use tracing::{debug, error};

use crate::config::BuildConfig;
use crate::error::{OcxError, Result};

/// Image builder that handles Docker image creation
pub struct ImageBuilder<'a> {
    client: &'a Docker,
}

impl<'a> ImageBuilder<'a> {
    /// Create a new ImageBuilder
    pub fn new(client: &'a Docker) -> Self {
        Self { client }
    }

    /// Build the Docker image with the given configuration
    pub async fn build(&self, config: &BuildConfig, quiet: bool) -> Result<()> {
        // Validate configuration
        config.validate()?;

        if !quiet {
            println!("{}", "Building OpenCode image...".bold());
            println!("Version: {}", config.version.cyan());
            println!("Tag: {}", config.tag.cyan());
            println!();
        }

        // Create build context tar archive
        let build_context = self.create_build_context(&config.context_path)?;

        // Prepare build options
        let mut build_args = HashMap::new();
        build_args.insert("OPENCODE_VERSION".to_string(), config.version.clone());

        let options = BuildImageOptionsBuilder::new()
            .dockerfile("Dockerfile")
            .t(&config.tag)
            .nocache(config.no_cache)
            .rm(true)
            .forcerm(true)
            .buildargs(&build_args)
            .build();

        // Execute build
        debug!("Starting Docker build with options: {:?}", options);
        let mut stream = self.client.build_image(options, None, Some(body_full(build_context)));

        // Stream build output
        let mut last_step = 0;
        while let Some(result) = stream.next().await {
            match result {
                Ok(output) => {
                    if !quiet {
                        self.handle_build_output(output, &mut last_step);
                    }
                }
                Err(e) => {
                    error!("Build error: {}", e);
                    return Err(OcxError::BuildFailed(e.to_string()));
                }
            }
        }

        if !quiet {
            println!();
            println!("{} {}", "✓".green().bold(), format!("Build complete: {}", config.tag).bold());
        }

        Ok(())
    }

    /// Create a tar archive of the build context
    fn create_build_context(&self, context_path: &Path) -> Result<Bytes> {
        let mut tar = Builder::new(Vec::new());

        // Add Dockerfile
        let dockerfile_path = context_path.join("Dockerfile");
        if !dockerfile_path.exists() {
            return Err(OcxError::DockerfileNotFound(
                dockerfile_path.display().to_string(),
            ));
        }

        debug!("Adding Dockerfile to build context");
        tar.append_path_with_name(&dockerfile_path, "Dockerfile")?;

        // Finalize tar archive
        let data = tar.into_inner()?;
        debug!("Build context size: {} bytes", data.len());

        Ok(Bytes::from(data))
    }

    /// Handle build output messages
    fn handle_build_output(
        &self,
        output: bollard::models::BuildInfo,
        last_step: &mut i32,
    ) {
        if let Some(stream) = output.stream {
            let trimmed = stream.trim();
            if !trimmed.is_empty() {
                // Check if this is a step indicator
                if trimmed.starts_with("Step ") {
                    if let Some(step_str) = trimmed.split('/').next() {
                        if let Some(step_num) = step_str.strip_prefix("Step ") {
                            if let Ok(step) = step_num.parse::<i32>() {
                                if step > *last_step {
                                    *last_step = step;
                                    print!("{}", trimmed.bold().blue());
                                    return;
                                }
                            }
                        }
                    }
                }
                print!("{}", trimmed);
            }
        }

        if let Some(status) = output.status {
            if !status.is_empty() {
                println!("{}", status.dimmed());
            }
        }

        if let Some(error_msg) = output.error {
            eprintln!("{} {}", "Error:".red().bold(), error_msg);
        }
    }
}
