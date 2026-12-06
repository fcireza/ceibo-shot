#!/bin/bash
# Installs the pinned Tauri CLI (cargo-tauri). The version is pinned here, once, for the CI and Release workflows.
# Usage: install-tauri-cli.sh
set -euo pipefail
TAURI_CLI_VERSION="=2.13.0"
cargo install tauri-cli --version "$TAURI_CLI_VERSION" --locked
