mod cli;
mod config;
mod docker;
mod error;

use clap::Parser;
use cli::{Cli, Commands};
use config::BuildConfig;
use docker::{DockerClient, ImageBuilder};
use tracing::{error, info};
use tracing_subscriber::{fmt, EnvFilter};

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
    };

    // Handle result
    match result {
        Ok(_) => {
            info!("Build completed successfully");
            std::process::exit(0);
        }
        Err(e) => {
            error!("Build failed: {}", e);
            eprintln!("\nError: {}", e);
            std::process::exit(1);
        }
    }
}
