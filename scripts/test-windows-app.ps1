$ErrorActionPreference = 'Stop'
trap { Write-Host "::error::$($_.Exception.Message) at line $($_.InvocationInfo.ScriptLineNumber)"; exit 1 }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public struct Point2 { public int X; public int Y; }
public static class Win {
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int height, bool repaint);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref Point2 p);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint x, uint y, uint data, UIntPtr extra);
}
'@
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force | Out-Null } catch {}

$data = Join-Path $env:APPDATA 'Bootloom\data'
New-Item -ItemType Directory -Force -Path $data, 'C:\bl-drive\ISO', 'shots' | Out-Null
Copy-Item examples\profiles.json $data
[IO.File]::WriteAllText('C:\bl-drive\ISO\win.iso', 'bootloom test image')
$script:failed = 0

function Check($name, $ok) {
    if ($ok) { Write-Host "PASS  $name" } else { Write-Host "::error::FAIL  $name"; $script:failed++ }
}

$app = Start-Process target\release\bootloom.exe -PassThru -RedirectStandardError app.log
$handle = $app.Handle
Start-Sleep -Seconds 20
$app.Refresh()
if ($app.HasExited) { Write-Host "::error::app exited with $($app.ExitCode): $(Get-Content app.log -Raw)"; exit 1 }
$window = $app.MainWindowHandle
Check 'window opens' ($window -ne [IntPtr]::Zero)
[Win]::MoveWindow($window, 0, 0, 1116, 759, $true) | Out-Null
[Win]::SetForegroundWindow($window) | Out-Null
Start-Sleep -Seconds 2
$origin = New-Object Point2
[Win]::ClientToScreen($window, [ref]$origin) | Out-Null

function Click($x, $y) {
    [Win]::SetCursorPos($origin.X + $x, $origin.Y + $y) | Out-Null
    Start-Sleep -Milliseconds 400
    [Win]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 200
    [Win]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Seconds 3
}

function Shot($name) {
    $image = New-Object Drawing.Bitmap 1100, 720
    $graphics = [Drawing.Graphics]::FromImage($image)
    $graphics.CopyFromScreen($origin.X, $origin.Y, 0, 0, $image.Size)
    $image.Save((Join-Path (Resolve-Path shots) "$name.png"))
    $graphics.Dispose()
    $image.Dispose()
}

Shot '1-devices'
Click 55 162
Click 598 108
Start-Sleep -Seconds 3
[System.Windows.Forms.SendKeys]::SendWait('C:\bl-drive\ISO\win.iso{ENTER}')
Start-Sleep -Seconds 6
Shot '2-library'
Click 37 204
Click 420 145
[System.Windows.Forms.SendKeys]::SendWait('C:\bl-drive')
Start-Sleep -Seconds 2
Click 700 150
Click 295 312
Click 270 390
Click 406 312
Shot '3-drive'
Check 'attach writes the answer file' (Test-Path 'C:\bl-drive\ventoy\script\bootloom-cairo-lab.xml')
Click 45 246
Click 266 82
Shot '4-profiles'
Click 350 82
Check 'new profile is saved' ((Get-Content (Join-Path $data 'profiles.json') -Raw) -match 'profile-1')
Click 45 330
Shot '5-settings'
$app.Refresh()
Check 'app is still running' (-not $app.HasExited)
if (-not $app.HasExited) { Stop-Process -Id $app.Id -Force }
if ($script:failed) { exit 1 }
