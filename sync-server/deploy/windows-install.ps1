$ErrorActionPreference = 'Stop'
$root = 'C:\YebianSync'
$taskName = 'YebianSync'
$publicUrl = 'https://119.91.210.85'
$caddyTaskName = 'YebianSyncCaddy'

Stop-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2

$action = New-ScheduledTaskAction `
  -Execute "$root\yebian-sync-server.exe" `
  -Argument "--db `"$root\data\sync.sqlite`" --blobs `"$root\data\blobs`" --bind 127.0.0.1:8787 --public-url $publicUrl"
$trigger = New-ScheduledTaskTrigger -AtStartup
$principal = New-ScheduledTaskPrincipal -UserId 'SYSTEM' -LogonType ServiceAccount -RunLevel Highest
$settings = New-ScheduledTaskSettingsSet `
  -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries `
  -StartWhenAvailable `
  -RestartCount 999 -RestartInterval (New-TimeSpan -Minutes 1)
$settings.ExecutionTimeLimit = 'PT0S'

Register-ScheduledTask `
  -TaskName $taskName -Action $action -Trigger $trigger `
  -Principal $principal -Settings $settings -Force | Out-Null
Start-ScheduledTask -TaskName $taskName
Start-Sleep -Seconds 3

Get-ScheduledTask -TaskName $taskName | Select-Object TaskName, State
$serviceHealthy = $false
try {
  $response = Invoke-WebRequest -UseBasicParsing -TimeoutSec 5 http://127.0.0.1:8787/v1/health
  $serviceHealthy = $response.StatusCode -ge 200 -and $response.StatusCode -lt 300
  $response.Content
} catch {
  Write-Output "health check failed: $_"
  Get-ScheduledTaskInfo -TaskName $taskName | Format-List
}

$caddyExit = 0
$caddyScript = Join-Path $root 'windows-caddy.ps1'
if (-not (Test-Path -LiteralPath $caddyScript)) {
  Write-Output "caddy_install=skipped missing=$caddyScript"
  $caddyExit = 1
} else {
  & powershell.exe -NoProfile -ExecutionPolicy Bypass `
    -File $caddyScript -Root $root -TaskName $caddyTaskName -PublicUrl $publicUrl
  $caddyExit = $LASTEXITCODE
}

$watchdog = Join-Path $root 'windows-watchdog.ps1'
if (Test-Path -LiteralPath $watchdog) {
  & powershell.exe -NoProfile -ExecutionPolicy Bypass `
    -File $watchdog -Install -Root $root -TaskName $taskName `
    -CaddyTaskName $caddyTaskName -HealthUrl 'http://127.0.0.1:8787/v1/health' `
    -PublicUrl $publicUrl
} else {
  Write-Output "watchdog_install=skipped missing=$watchdog"
}

if (-not $serviceHealthy) {
  exit 1
}
if ($caddyExit -ne 0) {
  exit $caddyExit
}
