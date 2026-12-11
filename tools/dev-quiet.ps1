# Background dev launch: the Tauri window renders for CDP screenshots but never
# takes focus, so it stays hidden; the parked state survives Rust restarts.
# Frontend edits still go through Vite HMR; only Rust changes restart the
# process.
#
# Open the window manually with the tray item "打开文溯" or:
#   npm run dev:show
param(
  [switch]$Force
)

$existing = Get-Process -Name yebian -ErrorAction SilentlyContinue
if ($existing) {
  $ids = ($existing | Select-Object -ExpandProperty Id) -join ', '
  if (-not $Force) {
    Write-Host "文溯已在运行（PID $ids）。" -ForegroundColor Yellow
    & node (Join-Path $PSScriptRoot 'park-window.mjs') 2>$null
    if ($LASTEXITCODE -eq 0) {
      Write-Host "已把现有实例收进静默：窗口隐藏，继续沿用它的 Vite / Rust 监听。" -ForegroundColor DarkGray
      Write-Host "需要看界面：npm run dev:show；需要重启：本脚本加 -Force。" -ForegroundColor DarkGray
      exit 0
    }
    Write-Host "旧实例没有可用的 CDP 9222，无法接管；single-instance 会把这次启动路由到旧窗口。" -ForegroundColor Yellow
    Write-Host "先退出旧实例（托盘「退出」或关闭窗口），或加 -Force 结束进程后重试：" -ForegroundColor Yellow
    Write-Host "  powershell -NoProfile -ExecutionPolicy Bypass -File tools/dev-quiet.ps1 -Force" -ForegroundColor Yellow
    exit 1
  }
  Write-Host "结束已运行的文溯进程：$ids" -ForegroundColor Yellow
  $existing | Stop-Process -Force
  Start-Sleep -Milliseconds 600
}

$flags = '--remote-debugging-port=9222 --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-features=CalculateNativeWinOcclusion'
if ($env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS) {
  $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "$flags $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"
} else {
  $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $flags
}
$env:WENSU_DEV_NO_ACTIVATE = '1'
Write-Host "静默模式：窗口隐藏，CDP 仍可截图；npm run dev:show 打开界面。" -ForegroundColor DarkGray
npx tauri dev
