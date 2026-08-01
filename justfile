# Opcode - NixOS Build & Development Commands

# Show available commands
default:
    @just --list

# Enter the Nix development environment
shell:
    nix-shell

# Install frontend dependencies
install:
    npm install

# Build the React frontend
build-frontend:
    npm run build

# Build the Tauri backend (debug)
build-backend:
    cd src-tauri && cargo build

# Build the Tauri backend (release)
build-backend-release:
    cd src-tauri && cargo build --release

# Build everything (frontend + backend)
build: install build-frontend build-backend

# Run the application in development mode
run: build-frontend
    cd src-tauri && cargo run

# Run the application (release mode)
run-release: build-frontend build-backend-release
    cd src-tauri && cargo run --release

# Clean all build artifacts
clean:
    rm -rf node_modules dist
    cd src-tauri && cargo clean

# Development server (requires frontend build first)
dev: build-frontend
    cd src-tauri && cargo run

# Run tests
test:
    cd src-tauri && cargo test

# Format Rust code
fmt:
    cd src-tauri && cargo fmt

# Check Rust code
check:
    cd src-tauri && cargo check

# Quick development cycle: build frontend and run
quick: build-frontend
    cd src-tauri && cargo run

# Full rebuild from scratch
rebuild: clean build run

# Run web server mode (loopback only - prints the access token URL)
web: build-frontend
    cd src-tauri && cargo run --bin opcode-web

# Run web server on custom port (loopback only)
web-port PORT: build-frontend
    cd src-tauri && cargo run --bin opcode-web -- --port {{PORT}}

# Expose the web server on the network for phone access (token still required)
web-lan: build-frontend
    cd src-tauri && cargo run --bin opcode-web -- --host 0.0.0.0

# Get local IP for phone access
ip:
    @echo "🌐 Your PC's IP addresses:"
    @ip route get 1.1.1.1 | grep -oP 'src \K\S+' || echo "Could not detect IP"
    @echo ""
    @echo "📱 Run 'just web-lan', then open http://YOUR_IP:8080/?token=... on your phone"
    @echo "   (the server prints the token URL on startup)"

# Show build information
info:
    @echo "🚀 Opcode - Claude Code GUI Application"
    @echo "Built for NixOS without Docker"
    @echo ""
    @echo "📦 Frontend: React + TypeScript + Vite"
    @echo "🦀 Backend: Rust + Tauri"
    @echo "🏗️  Build System: Nix + Just"
    @echo ""
    @echo "💡 Common commands:"
    @echo "  just run      - Build and run (desktop)"
    @echo "  just web      - Run web server (loopback only)"
    @echo "  just web-lan  - Run web server on the network, for phone access"
    @echo "  just quick    - Quick build and run"
    @echo "  just rebuild  - Full clean rebuild"
    @echo "  just shell    - Enter Nix environment"
    @echo "  just ip       - Show IP for phone access"