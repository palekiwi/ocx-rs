use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ocx")]
#[command(about = "OpenCode eXecutor - Build containerized OpenCode images")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Build OpenCode Docker image
    Build(BuildArgs),

    /// Start OpenCode container
    Start(StartArgs),

    /// Display current configuration
    Config(ConfigArgs),
}

#[derive(Args)]
pub struct BuildArgs {
    /// OpenCode version to install
    #[arg(long, default_value = "1.2.3")]
    pub version: String,

    /// Image tag
    #[arg(long, default_value = "opencode:latest")]
    pub tag: String,

    /// Do not use build cache
    #[arg(long)]
    pub no_cache: bool,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Quiet mode
    #[arg(short, long)]
    pub quiet: bool,
}

#[derive(Args)]
pub struct StartArgs {
    /// Image tag to run
    #[arg(long, default_value = "opencode:latest")]
    pub tag: String,

    /// Workspace directory to mount
    #[arg(long, default_value = ".")]
    pub workspace: String,

    /// Container name
    #[arg(long)]
    pub name: Option<String>,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Quiet mode
    #[arg(short, long)]
    pub quiet: bool,

    /// Additional command arguments
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

#[derive(Args)]
pub struct ConfigArgs {
    /// Show verbose configuration details
    #[arg(short, long)]
    pub verbose: bool,
}
