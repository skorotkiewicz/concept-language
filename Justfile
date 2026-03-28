# Concept Language — Development Workflow

# Default: build everything
default: build

# Build the Rust CLI and library
build:
    cargo build --release

# # Build the WASM package for the web demo
# wasm:
#     wasm-pack build --target web --out-dir web/pkg

# Run the local development server for the web demo
serve:
    python3 -m http.server 8080 -d web

# Run the CLI tool (usage: just cli "G maj Pres Self" -o out.wav)
cli notation *args='':
    cargo run -- "{{notation}}" {{args}}

# Run tests
test:
    cargo test

# Run development tools
dev:
    cargo check
    cargo clippy --all-targets -- -D warnings
    cargo fmt
    cargo shear --fix # cargo install shear first

# Clean build artifacts
clean:
    cargo clean
