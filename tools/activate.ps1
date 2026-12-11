param([string]$ProcessName = 'yebian')

. "$PSScriptRoot/window-lib.ps1"

if (-not (Get-Process -Name $ProcessName -ErrorAction SilentlyContinue)) {
  Write-Error "process $ProcessName is not running"
  exit 1
}

# Show through the app (dev_show_main) instead of touching the HWND directly.
# A raw ShowWindow leaves tao's cached visibility false, so the next minimize
# calls SW_HIDE and takes the taskbar button with it.
& node (Join-Path $PSScriptRoot 'activate-window.mjs')
if ($LASTEXITCODE -ne 0) {
  Write-Error "could not show the window over CDP; make sure npm run dev:quiet is running, or use the tray item 打开文溯"
  exit 1
}

Add-Type @"
using System;
using System.Runtime.InteropServices;
public class WinActivate {
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool fAttach);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hWnd);
}
"@

$handle = [IntPtr]::Zero
for ($i = 0; $i -lt 20 -and $handle -eq [IntPtr]::Zero; $i++) {
  Start-Sleep -Milliseconds 100
  $handle = Get-AppWindowHandle $ProcessName
}
if ($handle -eq [IntPtr]::Zero) {
  Write-Error "window not found for process $ProcessName"
  exit 1
}

$processId = 0
$targetThread = [WinActivate]::GetWindowThreadProcessId($handle, [ref]$processId)
$foreground = [WinActivate]::GetForegroundWindow()
$fgProcessId = 0
$fgThread = 0
if ($foreground -ne [IntPtr]::Zero) {
  $fgThread = [WinActivate]::GetWindowThreadProcessId($foreground, [ref]$fgProcessId)
}

if ($fgThread -ne 0 -and $fgThread -ne $targetThread) {
  [WinActivate]::AttachThreadInput($fgThread, $targetThread, $true) | Out-Null
}
[WinActivate]::BringWindowToTop($handle) | Out-Null
$ok = [WinActivate]::SetForegroundWindow($handle)
Start-Sleep -Milliseconds 120
if ($fgThread -ne 0 -and $fgThread -ne $targetThread) {
  [WinActivate]::AttachThreadInput($fgThread, $targetThread, $false) | Out-Null
}
$now = [WinActivate]::GetForegroundWindow()
Write-Output ("target=" + $handle + " ok=" + $ok + " foreground=" + $now + " match=" + ($now -eq $handle))
