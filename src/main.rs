mod cli;
mod config;
mod docker;
mod error;

use clap::Parser;
use cli::{Cli, Commands};
use config::{BuildConfig, StartConfig, ConfigDisplay};
use docker::{DockerClient, ImageBuilder, ContainerRunner};
use tracing::{error, info};
use tracing_subscriber::{fmt, EnvFilter};
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    // Initialize logging
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("ocx=info"));
    
    fmt()
        .with_env_filter(filter)
        .with_target(false)
        .without_time()
        .init();

    // Parse CLI arguments
    let cli = Cli::parse();

    // Execute command
    let result = match cli.command {
        Commands::Build(args) => {
            // Create Docker client
            let client = match DockerClient::new() {
                Ok(client) => client,
                Err(e) => {
                    error!("Failed to connect to Docker daemon: {}", e);
                    eprintln!("Error: {}", e);
                    eprintln!("\nMake sure Docker is running and accessible.");
                    std::process::exit(1);
                }
            };

            // Ping Docker daemon
            if let Err(e) = client.ping().await {
                error!("Docker daemon is not accessible: {}", e);
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }

            // Create build configuration
            let config = BuildConfig::new(args.version, args.tag, args.no_cache);

            // Create image builder
            let builder = ImageBuilder::new(client.inner());

            // Build the image
            builder.build(&config, args.quiet).await
        }
        Commands::Start(args) => {
            // Create Docker client
            let client = match DockerClient::new() {
                Ok(client) => client,
                Err(e) => {
                    error!("Failed to connect to Docker daemon: {}", e);
                    eprintln!("Error: {}", e);
                    eprintln!("\nMake sure Docker is running and accessible.");
                    std::process::exit(1);
                }
            };

            // Ping Docker daemon
            if let Err(e) = client.ping().await {
                error!("Docker daemon is not accessible: {}", e);
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }

            // Create start configuration
            let workspace = PathBuf::from(args.workspace);
            let mut config = StartConfig::new(args.tag, workspace);
            config.name = args.name;
            config.args = args.args;

            // Create container runner
            let runner = ContainerRunner::new(client.inner());

            // Run the container
            runner.run(&config).await
        }
        Commands::Config(args) => {
            // Display current configuration
            let config_display = ConfigDisplay::new();
            config_display.display(args.verbose);
            Ok(())
        }
    };

    // Handle result
    match result {
        Ok(_) => {
            info!("Operation completed successfully");
            std::process::exit(0);
        }
        Err(e) => {
            error!("Operation failed: {}", e);
            eprintln!("\nError: {}", e);
            std::process::exit(1);
        }
    }
}
