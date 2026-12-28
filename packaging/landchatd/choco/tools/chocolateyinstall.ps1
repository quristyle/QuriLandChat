$ErrorActionPreference = 'Stop'

# Server (portable convention) — unpack the zip into the package folder and
# create shims only. There is no arm64 asset, so the same x64 zip is given for
# both slots (choco requires both).
$toolsDir = Split-Path -Parent $MyInvocation.MyCommand.Definition

Install-ChocolateyZipPackage `
  -PackageName 'landchatd' `
  -Url         'https://github.com/SosomLab/landchat/releases/download/landchatd-v@VERSION@/landchatd-@VERSION@-windows-x64.zip' `
  -Checksum    '@SHA_LANDCHATD_WIN_X64@' -ChecksumType 'sha256' `
  -Url64bit    'https://github.com/SosomLab/landchat/releases/download/landchatd-v@VERSION@/landchatd-@VERSION@-windows-x64.zip' `
  -Checksum64  '@SHA_LANDCHATD_WIN_X64@' -ChecksumType64 'sha256' `
  -UnzipLocation $toolsDir

Write-Host 'The first run creates the server identity key and prints the server fingerprint (pin):'
Write-Host '  landchatd --port 47300 --key "C:\ProgramData\landchatd\landchatd.key" --verbose'
Write-Host 'Running as a service (Task Scheduler) and firewall (TCP+UDP 47300): docs/41-landchatd-ops-guide.md'
