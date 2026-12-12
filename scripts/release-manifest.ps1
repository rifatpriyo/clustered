# Writes latest.json, the file installed copies read to find a new version.
# Run it after `pnpm tauri build`, then upload latest.json to the GitHub release
# v<version> together with the installer and its .sig file.
#
#   powershell -ExecutionPolicy Bypass -File scripts/release-manifest.ps1 -Notes "What changed"
#
# It only reads the build output. Nothing is uploaded.

param([string]$Notes = '')

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$config = Get-Content -Raw -Encoding UTF8 (Join-Path $root 'src-tauri/tauri.conf.json') | ConvertFrom-Json
$version = $config.version
$bundle = Join-Path $root 'src-tauri/target/release/bundle/nsis'
$name = "$($config.productName)_${version}_x64-setup.exe"
$installer = Join-Path $bundle $name
$signature = "$installer.sig"

if (-not (Test-Path -LiteralPath $installer)) {
  throw "$name was not found in $bundle. Run pnpm tauri build first."
}
if (-not (Test-Path -LiteralPath $signature)) {
  throw "$name.sig was not found. Set TAURI_SIGNING_PRIVATE_KEY and build again."
}
if ((Get-Item -LiteralPath $signature).LastWriteTimeUtc -lt (Get-Item -LiteralPath $installer).LastWriteTimeUtc) {
  throw "$name.sig is older than the installer, so it belongs to an earlier build. Build again with the signing key set."
}

$manifest = [ordered]@{
  version   = $version
  notes     = $Notes
  pub_date  = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ', [Globalization.CultureInfo]::InvariantCulture)
  platforms = [ordered]@{
    'windows-x86_64' = [ordered]@{
      signature = [IO.File]::ReadAllText($signature).Trim()
      url       = "https://github.com/rifatpriyo/clustered/releases/download/v$version/$name"
    }
  }
}

# Windows PowerShell adds a byte order mark to UTF-8 files, which the updater
# can't read, so write the file without one.
$out = Join-Path $bundle 'latest.json'
[IO.File]::WriteAllText($out, ($manifest | ConvertTo-Json -Depth 4), (New-Object Text.UTF8Encoding $false))
Write-Host "Wrote $out"
Write-Host "Upload $name, $name.sig and latest.json to the release v$version."
