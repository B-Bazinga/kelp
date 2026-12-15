#!/usr/bin/env bash
# Draws every view to pictures. Usage: tooling/shots.sh <folder> [scale]
set -e; cd "$(dirname "$0")/.."
cargo build --release -p kelp --features demo --target-dir target/demo
mkdir -p "$1"; CLAUDE_CONFIG_DIR="$1/claude" KELP_HOME="$1/home" ./target/demo/release/KelpApp.exe --shots "$1" "${2:-1.5}"
