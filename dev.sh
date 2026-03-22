#!/bin/bash
# Development helper script

set -e

usage() {
    cat << EOF
Promptify Development Helper

Usage: ./dev.sh [COMMAND]

Commands:
    build       Build in debug mode
    release     Build in release mode
    test        Run all tests
    check       Check code without building
    fmt         Format code
    clippy      Run clippy linter
    clean       Clean build artifacts
    doc         Generate and open documentation
    run         Run the binary (pass args after --)
    help        Show this help message

Examples:
    ./dev.sh build
    ./dev.sh test
    ./dev.sh fmt
    ./dev.sh run -- list
    ./dev.sh run -- create test-prompt
EOF
}

case "${1:-help}" in
    build)
        echo "🔨 Building in debug mode..."
        cargo build
        echo "✓ Build complete"
        ;;
    release)
        echo "🚀 Building in release mode..."
        cargo build --release
        echo "✓ Release build complete"
        ls -lh target/release/promptify
        ;;
    test)
        echo "🧪 Running tests..."
        cargo test
        echo "✓ All tests passed"
        ;;
    check)
        echo "🔍 Checking code..."
        cargo check
        echo "✓ Check complete"
        ;;
    fmt)
        echo "📝 Formatting code..."
        cargo fmt
        echo "✓ Format complete"
        ;;
    clippy)
        echo "🔗 Running clippy..."
        cargo clippy -- -D warnings
        echo "✓ Clippy check passed"
        ;;
    clean)
        echo "🧹 Cleaning build artifacts..."
        cargo clean
        echo "✓ Clean complete"
        ;;
    doc)
        echo "📚 Generating documentation..."
        cargo doc --no-deps --open
        ;;
    run)
        shift
        echo "▶️  Running..."
        cargo run -- "$@"
        ;;
    *)
        usage
        exit 1
        ;;
esac
