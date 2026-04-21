param(
    [ValidateSet("dev", "build", "install-only")]
    [string]$Mode = "dev"
)

$ErrorActionPreference = "Stop"

function Write-Step {
    param([string]$Message)
    Write-Host ""
    Write-Host "==> $Message" -ForegroundColor Cyan
}

function Require-Command {
    param(
        [string]$Name,
        [string]$HelpMessage
    )

    if (-not (Get-Command $Name -ErrorAction SilentlyContinue)) {
        throw "Missing required command '$Name'. $HelpMessage"
    }
}

$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $repoRoot

Write-Step "Checking repository structure"
if (-not (Test-Path ".\package.json")) {
    throw "package.json not found. Run this script from a cloned TypinTool repository."
}

if (-not (Test-Path ".\src-tauri\Cargo.toml")) {
    throw "src-tauri\Cargo.toml not found. The repository layout looks incomplete."
}

Write-Step "Checking required tools"
Require-Command "git" "Install Git first, then re-run this script."
Require-Command "node" "Install Node.js 18+ first, then re-run this script."
Require-Command "npm" "Install npm first, then re-run this script."
Require-Command "rustc" "Install the Rust stable toolchain first, then re-run this script."
Require-Command "cargo" "Install Cargo first, then re-run this script."

Write-Step "Tool versions"
git --version
node --version
npm --version
rustc --version
cargo --version

Write-Step "Reminder"
Write-Host "This project is for learning and testing only." -ForegroundColor Yellow
Write-Host "If WebView2 Runtime is missing on your machine, install it before running the app." -ForegroundColor Yellow

Write-Step "Installing frontend dependencies"
npm install

Write-Step "Fetching Rust dependencies"
cargo fetch --manifest-path .\src-tauri\Cargo.toml

switch ($Mode) {
    "install-only" {
        Write-Step "Dependencies installed"
        Write-Host "You can now run 'npm run tauri:dev' or re-run this script with -Mode dev/build." -ForegroundColor Green
    }
    "dev" {
        Write-Step "Starting Tauri development app"
        npm run tauri:dev
    }
    "build" {
        Write-Step "Building the Tauri app"
        npm run tauri:build
    }
}
