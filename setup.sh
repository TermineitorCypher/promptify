#!/usr/bin/env bash
# Starter script for quick project setup

echo "🚀 Promptify Developer Setup"
echo "=============================="
echo ""

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed!"
    echo ""
    echo "Please install Rust first:"
    echo "  👉 https://rustup.rs/"
    echo ""
    echo "After installation, run:"
    echo "  source $HOME/.cargo/env"
    echo ""
    exit 1
fi

echo "✓ Rust is installed"
echo "  $(rustc --version)"
echo ""

# Display project info
echo "📦 Project: Promptify"
echo "   A CLI tool for managing LLM prompts"
echo ""

# Clean previous builds
read -p "🧹 Do you want to clean previous builds? (y/n) " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    cargo clean
    echo "✓ Cleaned"
fi

echo ""
echo "🔨 Building project..."
cargo build

echo ""
echo "✓ Build successful!"
echo ""
echo "📖 Next steps:"
echo "  1. Run tests:      cargo test"
echo "  2. Use the CLI:    cargo run -- --help"
echo "  3. Read docs:      README.md"
echo "  4. Develop:        DEVELOPMENT.md"
echo ""
echo "🎉 Happy coding!"
