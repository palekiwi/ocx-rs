use thiserror::Error;

#[derive(Error, Debug)]
pub enum OcxError {
    #[error("Docker error: {0}")]
    Docker(#[from] bollard::errors::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Dockerfile not found at path: {0}")]
    DockerfileNotFound(String),

    #[error("Docker daemon is not accessible. Is Docker running?")]
    DaemonNotAccessible,

    #[error("Image build failed: {0}")]
    BuildFailed(String),

    #[error("Invalid version format: {0}")]
    InvalidVersion(String),

    #[error("Container creation failed: {0}")]
    ContainerCreateFailed(String),

    #[error("Container start failed: {0}")]
    ContainerStartFailed(String),

    #[error("Failed to attach to container: {0}")]
    ContainerAttachFailed(String),

    #[error("Failed to resize container TTY: {0}")]
    ContainerResizeFailed(String),

    #[error("Failed to set up terminal: {0}")]
    TerminalSetupFailed(String),

    #[error("Workspace not found: {0}")]
    WorkspaceNotFound(String),
}

pub type Result<T> = std::result::Result<T, OcxError>;
