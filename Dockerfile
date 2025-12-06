FROM debian:bookworm-slim

ARG OPENCODE_VERSION=1.2.3

# Install runtime dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    git \
    bash \
    coreutils \
    findutils \
    grep \
    sed \
    tar \
    gzip \
    jq \
    ripgrep \
    fd-find \
    && rm -rf /var/lib/apt/lists/*

# Download and install OpenCode (x86_64 only)
RUN curl -fsSL "https://github.com/sst/opencode/releases/download/v${OPENCODE_VERSION}/opencode-linux-x64.tar.gz" \
    | tar -xz -C /usr/local/bin/ && \
    chmod +x /usr/local/bin/opencode

# Create user and workspace directories
RUN groupadd -g 1000 user && \
    useradd -u 1000 -g user -m -d /home/user user && \
    mkdir -p /workspace \
             /home/user/.cache \
             /home/user/.local \
             /home/user/.cargo \
             /home/user/.bundle && \
    chown -R user:user /workspace /home/user

# Ensure /usr/bin/env exists for portable shebangs
RUN ln -sf /usr/bin/env /usr/bin/env || true

USER user
WORKDIR /workspace

# SSL certificates
ENV SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt

ENTRYPOINT ["opencode"]
