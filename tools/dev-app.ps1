# Hands-on dev: the window shows and takes focus as usual, but CDP 9222 stays
# on so another session can later park it with npm run dev:park / dev:quiet.
param(
  [switch]$Force
)

$existing = Get-Process -Name yebian -ErrorAction SilentlyContinue
if ($existing) {
  $ids = ($existing | Select-Object -ExpandProperty Id) -join ', '
  if (-not $Force) {
    Write-Host "文溯已在运行（PID $ids），直接唤出当前窗口。" -ForegroundColor Yellow
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'activate.ps1')
    if ($LASTEXITCODE -eq 0) {
      Write-Host "已复用现有实例；若它是静默启动的，Rust 改动重启后会再次隐藏。" -ForegroundColor DarkGray
      Write-Host "要持续观察，关闭旧实例后运行 dev:app -Force，或用托盘「退出」再启动。" -ForegroundColor DarkGray
      exit 0
    }
    Write-Host "唤出失败；关闭旧实例后重试，或加 -Force 结束进程后重启前台窗口。" -ForegroundColor Yellow
    exit 1
  }
  Write-Host "结束已运行的文溯进程：$ids" -ForegroundColor Yellow
  $existing | Stop-Process -Force
  Start-Sleep -Milliseconds 600
}

# A stale park marker must not hide a window the user explicitly asked to see.
$marker = Join-Path $env:LOCALAPPDATA 'com.yebian.notes\dev-parked'
if (Test-Path -LiteralPath $marker) {
  Remove-Item -LiteralPath $marker -Force
}

$flags = '--remote-debugging-port=9222 --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-features=CalculateNativeWinOcclusion'
if ($env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS) {
  $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "$flags $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"
} else {
  $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $flags
}
Write-Host "前台模式：窗口会显示；CDP 9222 保留，之后可用 npm run dev:park 静默。" -ForegroundColor DarkGray
npx tauri dev
