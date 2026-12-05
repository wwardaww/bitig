# Builds the Bitig TSF input method (x64 + x86) and stages an installable folder.
#
#   powershell -ExecutionPolicy Bypass -File windows\build-windows.ps1
#
# Output: dist\windows\ (bitig_tsf_x64.dll, bitig_tsf_x86.dll, bitig.ico, install.ps1, uninstall.ps1)
param(
    [ValidateSet('all', 'x64', 'x86')]
    [string]$Arch = 'all'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$dist = Join-Path $root 'dist\windows'

$targets = [ordered]@{
    x64 = 'x86_64-pc-windows-msvc'
    x86 = 'i686-pc-windows-msvc'
}
if ($Arch -ne 'all') {
    $targets = [ordered]@{ $Arch = $targets[$Arch] }
}

New-Item -ItemType Directory -Force $dist | Out-Null

foreach ($arch in $targets.Keys) {
    $triple = $targets[$arch]
    $installed = rustup target list --installed
    if ($installed -notcontains $triple) {
        Write-Host "Installing Rust target $triple"
        rustup target add $triple
        if ($LASTEXITCODE -ne 0) { throw "rustup target add $triple failed" }
    }

    Write-Host "Building bitig_tsf.dll ($arch)"
    cargo build --release --package bitig-windows --target $triple --manifest-path (Join-Path $root 'Cargo.toml')
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed for $triple" }

    $dll = Join-Path $root "target\$triple\release\bitig_tsf.dll"
    Copy-Item $dll (Join-Path $dist "bitig_tsf_$arch.dll") -Force
}

Copy-Item (Join-Path $PSScriptRoot 'bitig.ico') $dist -Force
Copy-Item (Join-Path $PSScriptRoot 'install.ps1') $dist -Force
Copy-Item (Join-Path $PSScriptRoot 'uninstall.ps1') $dist -Force

Write-Host ""
Write-Host "Ready: $dist"
Write-Host "Install (elevated): powershell -ExecutionPolicy Bypass -File `"$dist\install.ps1`""
