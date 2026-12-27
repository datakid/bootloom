param([string]$Setup, [string]$Version)
$ErrorActionPreference = 'Stop'

function Fail($message) {
    Write-Host "::error::$message"
    exit 1
}

$dir = Join-Path $env:TEMP 'bootloom-installed'
$run = Start-Process $Setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/DIR=$dir" -Wait -PassThru
if ($run.ExitCode -ne 0) { Fail "install exit $($run.ExitCode)" }
foreach ($file in 'bootloom.exe', 'bootloom-cli.exe', 'profiles.json', 'unins000.exe') {
    if (-not (Test-Path (Join-Path $dir $file))) { Fail "missing $file" }
}
$info = (Get-Item (Join-Path $dir 'bootloom.exe')).VersionInfo
if ($info.ProductName.Trim() -ne 'Bootloom') { Fail "product name '$($info.ProductName)'" }
if ($info.ProductVersion.Trim() -ne $Version) { Fail "product version '$($info.ProductVersion)'" }
& (Join-Path $dir 'bootloom-cli.exe') devices | Out-Null
if ($LASTEXITCODE -ne 0) { Fail 'installed CLI failed' }
$run = Start-Process (Join-Path $dir 'unins000.exe') -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
if ($run.ExitCode -ne 0) { Fail "uninstall exit $($run.ExitCode)" }
Start-Sleep -Seconds 5
if (Test-Path (Join-Path $dir 'bootloom.exe')) { Fail 'uninstall left the app behind' }
Write-Host 'PASS  install, version details, run and uninstall'
