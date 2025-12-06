# OCX - OpenCode eXecutor

**OCX** is a Rust CLI tool for building containerized OpenCode AI agent environments using Docker.

## Overview

OCX simplifies the process of building reproducible OpenCode Docker images. It provides a clean, type-safe interface for managing Docker image builds with configurable versions and tags.

## Features

- Build reproducible OpenCode Docker images from Dockerfile
- Pin specific OpenCode versions
- Custom image tagging
- Build cache control
- Verbose and quiet output modes
- Clean error handling and status reporting

## Prerequisites

- Docker daemon running and accessible
- Rust toolchain (for building from source)

## Installation

### From Source

```bash
git clone <repository-url>
cd ocx
cargo build --release
```

The binary will be available at `./target/release/ocx`.

### Using Nix (if available)

```bash
nix develop  # Enter development shell
cargo build --release
```

## Usage

### Basic Build

Build an OpenCode image with default settings:

```bash
ocx build
```

This creates an image tagged `opencode:latest` with OpenCode version `1.2.3`.

### Specify Version

Build with a specific OpenCode version:

```bash
ocx build --version 1.2.5
```

### Custom Tag

Build with a custom image tag:

```bash
ocx build --tag opencode:dev
```

### Combine Options

```bash
ocx build --version 1.2.5 --tag opencode:1.2.5 --no-cache
```

### Quiet Mode

Suppress output (useful for CI/CD):

```bash
ocx build --quiet
```

### Verbose Mode

Enable verbose logging:

```bash
ocx build --verbose
```

## Command Reference

### `ocx build`

Build OpenCode Docker image from Dockerfile.

**Options:**

- `--version <VERSION>` - OpenCode version to install (default: `1.2.3`)
- `--tag <TAG>` - Image tag (default: `opencode:latest`)
- `--no-cache` - Do not use Docker build cache
- `-v, --verbose` - Verbose output
- `-q, --quiet` - Suppress output
- `-h, --help` - Print help

## Docker Image Details

The built image includes:

**Base:** `debian:bookworm-slim`

**Installed Tools:**
- OpenCode (specified version)
- Git, curl, bash
- Core utilities (coreutils, findutils, grep, sed)
- Archive tools (tar, gzip)
- JSON processing (jq)
- Fast search tools (ripgrep, fd-find)

**User Setup:**
- User: `user` (UID 1000, GID 1000)
- Home: `/home/user`
- Working directory: `/workspace`

**Environment:**
- SSL certificates configured
- Portable shebang support (`/usr/bin/env`)

## Architecture

### Project Structure

```
ocx/
├── Cargo.toml          # Rust manifest
├── Dockerfile          # OpenCode image definition
├── README.md           # This file
└── src/
    ├── main.rs         # Entry point
    ├── cli.rs          # CLI argument parsing
    ├── config.rs       # Build configuration
    ├── error.rs        # Error types
    └── docker/
        ├── mod.rs
        ├── client.rs   # Docker client wrapper
        └── build.rs    # Image building logic
```

### Technology Stack

- **Language:** Rust 2021 edition
- **Docker API:** `bollard` (0.16+)
- **Async Runtime:** `tokio` (1.35+)
- **CLI:** `clap` (4.4+) with derive macros
- **Error Handling:** `anyhow`, `thiserror`
- **Logging:** `tracing`, `tracing-subscriber`
- **UI:** `indicatif`, `colored`

## Error Handling

OCX provides clear error messages for common issues:

- **Dockerfile not found** - Ensure Dockerfile exists in current directory
- **Docker daemon not accessible** - Check if Docker is running
- **Build failures** - Review build logs for details
- **Network errors** - Check internet connectivity for downloading OpenCode

## Development

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Type Checking

```bash
cargo check
```

### Linting

```bash
cargo clippy
```

## Roadmap

### v1.0 (Current)
- ✅ Build OpenCode Docker images
- ✅ Version pinning
- ✅ Custom tags
- ✅ Build cache control

### v2.0 (Planned)
- Run containers (`ocx run`)
- Workspace mounting
- Port publishing
- Volume persistence

### v3.0 (Future)
- Configuration files
- Shadow mounts
- Environment variables
- Security policies

### v4.0 (Future)
- Image variants (rust, ruby)
- Multi-architecture support (arm64)

## License

See LICENSE file for details.

## Contributing

Contributions are welcome! Please open an issue or pull request.

## Acknowledgments

- Built with [bollard](https://github.com/fussybeaver/bollard) for Docker API integration
- Uses [OpenCode](https://github.com/sst/opencode) for AI agent functionality
