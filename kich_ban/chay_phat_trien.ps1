$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
    throw "Chua tim thay npm. Hay cai Node.js LTS."
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "Chua tim thay cargo. Hay cai Rust bang rustup."
}

if (-not (Test-Path "node_modules")) {
    npm install
}

npm run tauri:dev
