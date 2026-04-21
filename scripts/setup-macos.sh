#!/usr/bin/env bash

set -euo pipefail

MODE="${1:-dev}"

write_step() {
  echo
  echo "==> $1"
}

require_command() {
  local name="$1"
  local help_message="$2"
  if ! command -v "$name" >/dev/null 2>&1; then
    echo "Missing required command '$name'. $help_message" >&2
    exit 1
  fi
}

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

write_step "Checking repository structure"
[[ -f "./package.json" ]] || { echo "package.json not found. Run this script from a cloned TypinTool repository." >&2; exit 1; }
[[ -f "./src-tauri/Cargo.toml" ]] || { echo "src-tauri/Cargo.toml not found. The repository layout looks incomplete." >&2; exit 1; }

write_step "Reminder"
echo "This project is for learning and testing only."
echo "macOS support is currently unverified because the author does not have a Mac workstation for real-device testing."
echo "You may need to grant Accessibility permission in System Settings -> Privacy & Security -> Accessibility."

write_step "Checking required tools"
require_command git "Install Git and re-run this script."
require_command xcode-select "Install Xcode Command Line Tools with 'xcode-select --install' and re-run this script."
require_command node "Install Node.js 18+ and re-run this script."
require_command npm "Install npm and re-run this script."
require_command rustc "Install Rust stable and re-run this script."
require_command cargo "Install Cargo and re-run this script."

write_step "Tool versions"
git --version
xcode-select -p
node --version
npm --version
rustc --version
cargo --version

write_step "Installing frontend dependencies"
npm install

write_step "Fetching Rust dependencies"
cargo fetch --manifest-path ./src-tauri/Cargo.toml

case "$MODE" in
  install-only)
    write_step "Dependencies installed"
    echo "You can now run 'npm run tauri:dev' or re-run this script with 'build'."
    ;;
  dev)
    write_step "Starting Tauri development app"
    npm run tauri:dev
    ;;
  build)
    write_step "Building the Tauri app"
    npm run tauri:build
    ;;
  *)
    echo "Unsupported mode '$MODE'. Use: dev, build, or install-only." >&2
    exit 1
    ;;
esac
