use bollard::Docker;
use bollard::models::ContainerCreateBody;
use bollard::query_parameters::{
    AttachContainerOptionsBuilder,
    CreateContainerOptionsBuilder,
    StartContainerOptions,
};
use bollard::container::AttachContainerResults;
use bollard::query_parameters::ResizeContainerTTYOptionsBuilder;
use termion::raw::IntoRawMode;
use termion::terminal_size;
use futures_util::StreamExt;
use tokio::io::{AsyncWriteExt, AsyncReadExt};
use std::io::Write;
use tracing::{debug, error, info};

use crate::config::StartConfig;
use crate::error::{OcxError, Result};

/// Container runner that handles Docker container execution with interactive terminal
pub struct ContainerRunner<'a> {
    client: &'a Docker,
}

impl<'a> ContainerRunner<'a> {
    /// Create a new ContainerRunner
    pub fn new(client: &'a Docker) -> Self {
        Self { client }
    }

    /// Run an interactive container session
    ///
    /// This method:
    /// 1. Creates a container with TTY support
    /// 2. Starts the container
    /// 3. Resizes the container TTY to match the terminal
    /// 4. Attaches to the container with bidirectional I/O
    /// 5. Sets the local terminal to raw mode
    /// 6. Forwards stdin to the container asynchronously
    /// 7. Streams container output to the terminal
    /// 8. Automatically restores terminal state on exit
    pub async fn run(&self, config: &StartConfig) -> Result<()> {
        // Validate configuration
        config.validate()?;

        let container_name = config.get_or_generate_name();
        
        info!("Starting OpenCode container...");
        debug!("Container name: {}", container_name);
        debug!("Image: {}", config.tag);
        debug!("Workspace: {}", config.workspace.display());
        debug!("Args: {:?}", config.args);

        // 1. Create container with TTY configuration
        let container_config = self.create_container_config(config)?;
        let create_options = CreateContainerOptionsBuilder::new()
            .name(&container_name)
            .build();
        
        let container = self.client
            .create_container(Some(create_options), container_config)
            .await
            .map_err(|e| OcxError::ContainerCreateFailed(e.to_string()))?;

        info!("Container created: {}", container.id);

        // 2. Start the container
        self.client
            .start_container(&container.id, None::<StartContainerOptions>)
            .await
            .map_err(|e| OcxError::ContainerStartFailed(e.to_string()))?;

        info!("Container started successfully");

        // 3. Resize container TTY to match current terminal size
        if let Ok((width, height)) = terminal_size() {
            debug!("Resizing container TTY to {}x{}", width, height);
            let resize_options = ResizeContainerTTYOptionsBuilder::default()
                .w(width as i32)
                .h(height as i32)
                .build();
            
            self.client
                .resize_container_tty(&container.id, resize_options)
                .await
                .map_err(|e| OcxError::ContainerResizeFailed(e.to_string()))?;
        } else {
            debug!("Could not detect terminal size, using container defaults");
        }

        // 4. Attach to container for interactive I/O
        let attach_options = AttachContainerOptionsBuilder::default()
            .stdin(true)
            .stdout(true)
            .stderr(true)
            .stream(true)
            .build();

        let AttachContainerResults { mut output, mut input } = self.client
            .attach_container(&container.id, Some(attach_options))
            .await
            .map_err(|e| OcxError::ContainerAttachFailed(e.to_string()))?;

        info!("Attached to container - starting interactive session");

        // 5. Set terminal to raw mode
        // CRITICAL: RawTerminal uses RAII - terminal automatically restored on Drop
        let stdout = std::io::stdout();
        let mut stdout = stdout.lock().into_raw_mode()
            .map_err(|e| OcxError::TerminalSetupFailed(e.to_string()))?;

        debug!("Terminal set to raw mode");

        // 6. Spawn async stdin forwarding task
        // This runs in the background, forwarding terminal input to container
        tokio::spawn(async move {
            let mut stdin = tokio::io::stdin();
            let mut buffer = [0u8; 1024];
            
            loop {
                match stdin.read(&mut buffer).await {
                    Ok(0) => {
                        debug!("Stdin closed (EOF)");
                        break;
                    }
                    Ok(n) => {
                        if input.write_all(&buffer[..n]).await.is_err() {
                            debug!("Stdin forwarding ended - container input closed");
                            break;
                        }
                    }
                    Err(e) => {
                        error!("Failed to read from stdin: {}", e);
                        break;
                    }
                }
            }
        });

        // 7. Stream container output to terminal
        // This blocks until the container exits or output stream closes
        while let Some(result) = output.next().await {
            match result {
                Ok(log_output) => {
                    // Write output bytes directly to terminal
                    if let Err(e) = stdout.write_all(log_output.into_bytes().as_ref()) {
                        error!("Failed to write output: {}", e);
                        break;
                    }
                    if let Err(e) = stdout.flush() {
                        error!("Failed to flush output: {}", e);
                        break;
                    }
                }
                Err(e) => {
                    error!("Output stream error: {}", e);
                    break;
                }
            }
        }

        // 8. Terminal automatically restored when RawTerminal (stdout) is dropped
        // This happens even if we panic or error out

        info!("Container session ended");
        
        // NOTE: Container is NOT automatically removed
        // User can manually remove with: docker rm {container_name}
        // Phase 2 will add automatic cleanup
        
        Ok(())
    }

    /// Create container configuration with TTY and interactive support
    fn create_container_config(&self, config: &StartConfig) -> Result<ContainerCreateBody> {
        use bollard::models::HostConfig;

        // Prepare workspace mount
        let workspace_mount = format!(
            "{}:/workspace",
            config.workspace.canonicalize()
                .map_err(|e| OcxError::WorkspaceNotFound(
                    format!("{}: {}", config.workspace.display(), e)
                ))?
                .display()
        );

        // Build host configuration
        let host_config = HostConfig {
            // Mount workspace directory
            binds: Some(vec![workspace_mount]),
            
            // Note: auto_remove field does NOT exist in Bollard
            // Manual cleanup will be handled in Phase 2
            
            ..Default::default()
        };

        // Build container command
        let cmd = if config.args.is_empty() {
            None  // Use default CMD from image
        } else {
            Some(config.args.clone())
        };

        // Create container body with interactive TTY configuration
        let container_config = ContainerCreateBody {
            image: Some(config.tag.clone()),
            cmd,
            host_config: Some(host_config),
            
            // Interactive TTY configuration
            tty: Some(true),              // Allocate pseudo-TTY
            attach_stdin: Some(true),     // Attach to stdin
            attach_stdout: Some(true),    // Attach to stdout
            attach_stderr: Some(true),    // Attach to stderr
            open_stdin: Some(true),       // Keep stdin open
            
            // Working directory
            working_dir: Some("/workspace".to_string()),
            
            // Preserve environment variables for proper terminal behavior
            env: Some(vec![
                format!("TERM={}", std::env::var("TERM")
                    .unwrap_or_else(|_| "xterm-256color".to_string())),
                format!("COLORTERM={}", std::env::var("COLORTERM")
                    .unwrap_or_else(|_| "truecolor".to_string())),
                "FORCE_COLOR=1".to_string(),
            ]),
            
            ..Default::default()
        };

        Ok(container_config)
    }
}