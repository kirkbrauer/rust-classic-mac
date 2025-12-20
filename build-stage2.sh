#!/bin/bash
# Build script for stage 2 Rust compiler on macOS
# This script builds the compiler and sets up library symlinks for tools like rust-analyzer

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# Detect build target
case "$(uname -m)" in
    arm64) TARGET="aarch64-apple-darwin" ;;
    x86_64) TARGET="x86_64-apple-darwin" ;;
    *) echo "Unknown architecture: $(uname -m)"; exit 1 ;;
esac

BUILD_DIR="$SCRIPT_DIR/build/$TARGET"

echo "=== Building stage 2 Rust compiler for $TARGET ==="

# Build stage 2
LIBRARY_PATH="/opt/homebrew/lib:$LIBRARY_PATH" \
BOOTSTRAP_SKIP_TARGET_SANITY=1 \
./x.py build --stage 2 "$@"

echo "=== Setting up library symlinks ==="

# Create lib symlink so stage2-tools-bin can find libraries
# rust-analyzer (and other tools) look for ../lib/ relative to their location
# stage2-tools-bin/../lib should point to stage2/lib
if [ -d "$BUILD_DIR/stage2/lib" ]; then
    # Remove existing symlink or directory if it exists
    if [ -L "$BUILD_DIR/lib" ]; then
        rm "$BUILD_DIR/lib"
    elif [ -d "$BUILD_DIR/lib" ]; then
        echo "Warning: $BUILD_DIR/lib is a directory, not removing"
    fi

    # Create symlink
    ln -sf "$BUILD_DIR/stage2/lib" "$BUILD_DIR/lib"
    echo "Created symlink: $BUILD_DIR/lib -> stage2/lib"
else
    echo "Warning: $BUILD_DIR/stage2/lib does not exist"
fi

echo "=== Build complete ==="
echo "rust-analyzer: $BUILD_DIR/stage2-tools-bin/rust-analyzer"
echo "rustc:         $BUILD_DIR/stage2/bin/rustc"
echo "cargo:         $BUILD_DIR/stage2-tools-bin/cargo"
