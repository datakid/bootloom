param(
    [Parameter(Mandatory = $true)][string]$Folder,
    [int]$Megabytes = 1024
)
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$cli = Join-Path $here 'bootloom-cli.exe'
if (-not (Test-Path $Folder)) { throw "No such folder: $Folder" }
$source = Join-Path $env:TEMP 'bootloom-speed.iso'
$target = Join-Path $Folder ('bootloom-speed-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $target | Out-Null

$random = New-Object byte[] (1MB)
(New-Object Random 1).NextBytes($random)
$file = [IO.File]::Create($source)
for ($i = 0; $i -lt $Megabytes; $i++) { $file.Write($random, 0, $random.Length) }
$file.Close()

$lines = New-Object System.Collections.ArrayList
function Measure-Copy([scriptblock]$copy) {
    $copied = Join-Path $target 'bootloom-speed.iso'
    $time = Measure-Command {
        & $copy
        $handle = [IO.File]::Open($copied, 'Open', 'ReadWrite')
        $handle.Flush($true)
        $handle.Close()
    }
    if ((Get-Item $copied).Length -ne $Megabytes * 1MB) { throw 'the copy is incomplete' }
    Remove-Item $copied
    $time.TotalSeconds
}

$tools = [ordered]@{
    'Windows copy' = { Copy-Item $source $target }
    'Bootloom without verify' = { & $cli copy $source $target --no-verify | Out-Null }
    'Bootloom with verify' = { & $cli copy $source $target | Out-Null }
}
$times = @{}
foreach ($name in $tools.Keys) { $times[$name] = @() }

try {
    foreach ($round in 1..3) {
        foreach ($name in $tools.Keys) { $times[$name] += Measure-Copy $tools[$name] }
        Write-Host "round $round of 3 done"
    }
    foreach ($name in $tools.Keys) {
        $middle = ($times[$name] | Sort-Object)[1]
        $line = '{0,-28} {1,8:N1} s {2,8:N1} MB/s (median of 3)' -f $name, $middle, ($Megabytes * 1.048576 / $middle)
        Write-Host $line
        [void]$lines.Add($line)
    }
    $volume = Get-Volume -FilePath $target -ErrorAction SilentlyContinue
    if ($volume) { [void]$lines.Add("File system $($volume.FileSystem), drive type $($volume.DriveType)") }
    $lines | Set-Content (Join-Path $here 'speed-report.txt')
    Write-Host 'Saved speed-report.txt'
} finally {
    Remove-Item -Recurse -Force $target -ErrorAction SilentlyContinue
    Remove-Item -Force $source -ErrorAction SilentlyContinue
}
