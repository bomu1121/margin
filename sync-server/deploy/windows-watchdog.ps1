param(
  [string]$Root = 'C:\YebianSync',
  [string]$TaskName = 'YebianSync',
  [string]$WatchdogTaskName = 'YebianSyncWatchdog',
  [string]$HealthUrl = 'http://10.88.0.1:8787/v1/health',
  [int]$IntervalMinutes = 1,
  [switch]$Install,
  [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
$scriptPath = Join-Path $Root 'windows-watchdog.ps1'
$logPath = Join-Path $Root 'watchdog.log'

function Write-WatchdogLog([string]$Message) {
  $line = '[{0}] {1}' -f (Get-Date -Format 'yyyy-MM-dd HH:mm:ss'), $Message
  Add-Content -LiteralPath $logPath -Value $line -Encoding UTF8
  Write-Host $line
}

function Test-RelayHealth {
  try {
    $response = Invoke-WebRequest -UseBasicParsing -TimeoutSec 5 $HealthUrl
    return $response.StatusCode -ge 200 -and $response.StatusCode -lt 300
  } catch {
    return $false
  }
}

if ($Install) {
  $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
  $principal = New-Object Security.Principal.WindowsPrincipal($identity)
  if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run the watchdog installer as Administrator.'
  }
  if (-not (Test-Path -LiteralPath (Join-Path $Root 'yebian-sync-server.exe'))) {
    throw "Missing $(Join-Path $Root 'yebian-sync-server.exe')"
  }
  if ($DryRun) {
    Write-Output "Would register $WatchdogTaskName every $IntervalMinutes minute(s)."
    return
  }

  $action = New-ScheduledTaskAction `
    -Execute 'powershell.exe' `
    -Argument "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$scriptPath`" -Root `"$Root`" -TaskName `"$TaskName`" -HealthUrl `"$HealthUrl`""
  $startupTrigger = New-ScheduledTaskTrigger -AtStartup
  $repeatTrigger = New-ScheduledTaskTrigger -Once -At (Get-Date).AddMinutes(1) `
    -RepetitionInterval (New-TimeSpan -Minutes $IntervalMinutes) `
    -RepetitionDuration (New-TimeSpan -Days 3650)
  $settings = New-ScheduledTaskSettingsSet `
    -AllowStartIfOnBatteries `
    -DontStopIfGoingOnBatteries `
    -StartWhenAvailable `
    -ExecutionTimeLimit (New-TimeSpan -Minutes 2) `
    -MultipleInstances IgnoreNew
  $servicePrincipal = New-ScheduledTaskPrincipal `
    -UserId 'SYSTEM' `
    -LogonType ServiceAccount `
    -RunLevel Highest
  Register-ScheduledTask `
    -TaskName $WatchdogTaskName `
    -Action $action `
    -Trigger @($startupTrigger, $repeatTrigger) `
    -Principal $servicePrincipal `
    -Settings $settings `
    -Force | Out-Null
  Start-ScheduledTask -TaskName $WatchdogTaskName
  Write-Output "watchdog_installed=$WatchdogTaskName interval_minutes=$IntervalMinutes"
  return
}

if (Test-RelayHealth) {
  exit 0
}

Write-WatchdogLog 'relay health check failed; restarting YebianSync'
Stop-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2
Start-ScheduledTask -TaskName $TaskName

for ($attempt = 1; $attempt -le 12; $attempt++) {
  Start-Sleep -Seconds 2
  if (Test-RelayHealth) {
    Write-WatchdogLog "relay recovered after $attempt health check(s)"
    exit 0
  }
}

$task = Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
$info = Get-ScheduledTaskInfo -TaskName $TaskName -ErrorAction SilentlyContinue
Write-WatchdogLog (
  'relay did not recover; state={0} last_result={1}' -f
  ($(if ($task) { $task.State } else { 'missing' })),
  ($(if ($info) { $info.LastTaskResult } else { 'unknown' }))
)
exit 1
