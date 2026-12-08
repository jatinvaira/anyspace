$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

Write-Host "Building release anyspace-agent..."
cargo build --release -p anyspace-agent

$BinDir = Join-Path $Root "apps\desktop\src-tauri\binaries"
New-Item -ItemType Directory -Force -Path $BinDir | Out-Null

$SrcExe = Join-Path $Root "target\release\anyspace-agent.exe"
$DstExe = Join-Path $BinDir "anyspace-agent-x86_64-pc-windows-msvc.exe"
Copy-Item -Force $SrcExe $DstExe

Write-Host "Copied sidecar to $DstExe"
Write-Host "Building Tauri Windows installer..."
Set-Location (Join-Path $Root "apps\desktop")
npm install
npm run tauri build
