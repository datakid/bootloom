$ErrorActionPreference = 'Continue'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$cli = Join-Path $here 'bootloom-cli.exe'
$profiles = Join-Path $here 'profiles.json'
$work = Join-Path $env:TEMP ('bootloom-test-' + [guid]::NewGuid().ToString('N'))
$drive = Join-Path $work 'drive'
$iso = Join-Path $work 'win.iso'
New-Item -ItemType Directory -Force -Path (Join-Path $drive 'ISO'), (Join-Path $work 'out') | Out-Null
[IO.File]::WriteAllText($iso, 'bootloom test image')
Copy-Item $iso (Join-Path $drive 'ISO\win.iso')
$report = New-Object System.Collections.ArrayList
$script:failed = 0

function Check($name, [scriptblock]$test) {
    $ok = $false
    $detail = ''
    try { $ok = [bool](& $test) } catch { $detail = $_.Exception.Message }
    if ($ok) {
        $line = "PASS  $name"
    } else {
        $line = "FAIL  $name  $detail"
        $script:failed++
        if ($env:GITHUB_ACTIONS) { Write-Host "::error::$line" }
    }
    Write-Host $line
    [void]$report.Add($line)
}

function Run {
    $text = & $cli @args 2>$null
    if ($LASTEXITCODE -ne 0) { throw "exit $LASTEXITCODE for $($args -join ' ')" }
    ($text | Out-String | ConvertFrom-Json).data
}

$hash = (Get-FileHash $iso -Algorithm SHA256).Hash.ToLower()
Check 'devices are listed' { @(Run devices).Count -gt 0 }
Check 'digest matches Windows' { (Run inspect $iso --sha256 $hash).sha256 -eq $hash }
Check 'copy is identical' { Run copy $iso (Join-Path $work 'out') | Out-Null; (Get-FileHash (Join-Path $work 'out\win.iso')).Hash.ToLower() -eq $hash }
Check 'copy refuses to overwrite' { & $cli copy $iso (Join-Path $work 'out') 2>$null | Out-Null; $LASTEXITCODE -eq 1 }
Check 'drive lists the image' { (Run drive $drive).images[0].path -eq '/ISO/win.iso' }
Check 'menu name is saved' { (Run alias $drive /ISO/win.iso 'Test menu').images[0].alias -eq 'Test menu' }
Check 'profile attaches' { (Run attach $profiles cairo-lab $drive /ISO/win.iso) -eq '/ventoy/script/bootloom-cairo-lab.xml' }
Check 'answer file is valid XML' { [xml](Get-Content (Join-Path $drive 'ventoy\script\bootloom-cairo-lab.xml') -Raw) -ne $null }
Check 'config was backed up' { Test-Path (Join-Path $drive 'ventoy\ventoy.json.bak-1') }
Check 'profile detaches' { @((Run detach $drive /ISO/win.iso /ventoy/script/bootloom-cairo-lab.xml).images[0].templates).Count -eq 0 }

Remove-Item -Recurse -Force $work
$report | Set-Content (Join-Path $here 'test-report.txt')
Write-Host "$($script:failed) failed. Report: test-report.txt"
if ($script:failed) { exit 1 }
