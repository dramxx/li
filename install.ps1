$ErrorActionPreference = "Stop"

Push-Location $PSScriptRoot
cargo build --release
cargo install --path .
Pop-Location

Write-Host "Done! Run 'li --help' to get started." -ForegroundColor Green
