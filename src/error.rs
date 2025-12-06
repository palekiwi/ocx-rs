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

    #[error("Network error: {0}")]
    Network(String),
}

pub type Result<T> = std::result::Result<T, OcxError>;
