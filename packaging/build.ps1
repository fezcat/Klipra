# Requires PowerShell 7, Python 3, Rust MSVC x64 and NSIS 3 with Unicode support.
param(
    [string]$OutputDir = "$PSScriptRoot\..\dist",
    [string]$MakeNSIS = "makensis.exe",
    [string]$RemapRoot = $env:USERPROFILE
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$target = 'x86_64-pc-windows-msvc'
$output = [IO.Path]::GetFullPath($OutputDir)
$work = Join-Path $output "package-$([guid]::NewGuid())"
$payload = Join-Path $work 'Klipra'
$oldFlags = $env:RUSTFLAGS
$oldEncoded = $env:CARGO_ENCODED_RUSTFLAGS
Push-Location $root
try {
    New-Item -ItemType Directory -Path $payload -Force | Out-Null
    $env:RUSTFLAGS = $null
    $env:CARGO_ENCODED_RUSTFLAGS = @('-C','target-feature=+crt-static',"--remap-path-prefix=$RemapRoot=/build") -join [char]31
    cargo build --release --locked --offline --target $target
    if ($LASTEXITCODE) { throw 'Release build failed' }
    $meta = cargo metadata --format-version 1 --no-deps --locked --offline | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Could not read Cargo metadata' }
    $binary = Join-Path $meta.target_directory "$target\release\Klipra.exe"
    Copy-Item -LiteralPath $binary, "LICENSE", "THIRD_PARTY.md" -Destination $payload
    python "$PSScriptRoot\notices.py" "$payload\Rust-Notices.txt"
    if ($LASTEXITCODE) { throw 'License inventory failed' }
    $version = $meta.packages[0].version
    & $MakeNSIS /V2 "/DOUTPUT=$work" "/DPAYLOAD=$payload" "/DVERSION=$version" "$PSScriptRoot\installer.nsi"
    if ($LASTEXITCODE) { throw 'Installer build failed' }
    [IO.Compression.ZipFile]::CreateFromDirectory($payload, "$work\Klipra-Portable.zip")
    $names = 'Klipra-Setup.exe', 'Klipra-Portable.zip'
    $checksums = foreach ($name in $names) {
        $hash = (Get-FileHash -LiteralPath "$work\$name" -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $name"
    }
    Set-Content -LiteralPath "$work\SHA256SUMS.txt" -Value $checksums -Encoding ascii
    foreach ($name in ($names + 'SHA256SUMS.txt')) {
        Copy-Item -LiteralPath "$work\$name" -Destination $output -Force
    }
    $checksums
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $oldEncoded
    $env:RUSTFLAGS = $oldFlags
    Pop-Location
    if ((Test-Path -LiteralPath $work) -and (Resolve-Path -LiteralPath $work).Path -eq $work -and
        (Split-Path -Parent $work) -eq $output -and (Split-Path -Leaf $work) -match '^package-[a-f0-9-]{36}$') {
        Remove-Item -LiteralPath $work -Recurse -Force
    }
}
