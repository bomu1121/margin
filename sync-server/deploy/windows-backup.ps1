$ErrorActionPreference = 'Stop'
$root = 'C:\YebianSync'
$taskName = 'YebianSync'
$watchdogTaskName = 'YebianSyncWatchdog'
$dest = Join-Path $root 'backups'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$snap = Join-Path $dest $stamp

function Test-RelayHealth {
  try {
    $response = Invoke-WebRequest -UseBasicParsing -TimeoutSec 5 'http://127.0.0.1:8787/v1/health'
    return $response.StatusCode -ge 200 -and $response.StatusCode -lt 300
  } catch {
    return $false
  }
}

function Wait-RelayHealth([int]$TimeoutSeconds = 30) {
  $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
  while ((Get-Date) -lt $deadline) {
    if (Test-RelayHealth) { return $true }
    Start-Sleep -Seconds 1
  }
  return $false
}

New-Item -ItemType Directory -Force -Path $snap | Out-Null
$stopped = $false
$watchdogPaused = $false
$backupError = $null

try {
  # Stop the relay for a consistent SQLite + WAL copy, then always restart it
  # below even when copying fails.
  $watchdog = Get-ScheduledTask -TaskName $watchdogTaskName -ErrorAction SilentlyContinue
  if ($watchdog -and $watchdog.State -ne 'Disabled') {
    Disable-ScheduledTask -TaskName $watchdogTaskName | Out-Null
    $watchdogPaused = $true
    Stop-ScheduledTask -TaskName $watchdogTaskName -ErrorAction SilentlyContinue
    $watchdogStopDeadline = (Get-Date).AddSeconds(10)
    while ((Get-Date) -lt $watchdogStopDeadline) {
      $watchTask = Get-ScheduledTask -TaskName $watchdogTaskName -ErrorAction SilentlyContinue
      if (-not $watchTask -or $watchTask.State -ne 'Running') { break }
      Start-Sleep -Milliseconds 250
    }
  }

  $stopped = $true
  Stop-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
  $stopDeadline = (Get-Date).AddSeconds(15)
  $taskStopped = $false
  while ((Get-Date) -lt $stopDeadline) {
    $task = Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
    if (-not $task -or $task.State -ne 'Running') {
      $taskStopped = $true
      break
    }
    Start-Sleep -Milliseconds 250
  }
  if (-not $taskStopped) {
    throw "$taskName did not stop within 15 seconds"
  }
  Start-Sleep -Milliseconds 500

  Copy-Item -Path (Join-Path $root 'data\sync.sqlite*') -Destination $snap -Force
  Copy-Item -LiteralPath (Join-Path $root 'data\blobs') -Destination (Join-Path $snap 'blobs') -Recurse -Force
} catch {
  $backupError = $_
} finally {
  if ($stopped) {
    try {
      $task = Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
      if (-not $task -or $task.State -ne 'Running') {
        Start-ScheduledTask -TaskName $taskName
      }
    } catch {
      Write-Error "failed to restart $taskName after backup: $_" -ErrorAction Continue
      if (-not $backupError) { $backupError = $_ }
    }
  }
  if ($watchdogPaused) {
    try {
      Enable-ScheduledTask -TaskName $watchdogTaskName | Out-Null
    } catch {
      Write-Error "failed to re-enable $watchdogTaskName after backup: $_" -ErrorAction Continue
      if (-not $backupError) { $backupError = $_ }
    }
  }
}

$healthy = Wait-RelayHealth
if ($backupError) {
  throw $backupError
}
if (-not $healthy) {
  throw "relay did not become healthy after backup; check $taskName"
}

Get-ChildItem $dest -Directory | Sort-Object Name -Descending |
  Select-Object -Skip 2 | Remove-Item -Recurse -Force

Write-Output "backup: $snap"
