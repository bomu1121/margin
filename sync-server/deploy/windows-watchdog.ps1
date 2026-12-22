param(
  [string]$Root = 'C:\YebianSync',
  [string]$TaskName = 'YebianSync',
  [string]$CaddyTaskName = 'YebianSyncCaddy',
  [string]$WatchdogTaskName = 'YebianSyncWatchdog',
  [string]$HealthUrl = 'http://127.0.0.1:8787/v1/health',
  [string]$PublicUrl = 'https://119.91.210.85',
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

function Test-CaddyHttpsHealth {
  $base = $PublicUrl.TrimEnd('/')
  $uri = [Uri]$base
  $tcp = New-Object Net.Sockets.TcpClient
  $ssl = $null
  $reader = $null
  try {
    $connect = $tcp.BeginConnect('127.0.0.1', $uri.Port, $null, $null)
    if (-not $connect.AsyncWaitHandle.WaitOne(5000)) {
      return $false
    }
    $tcp.EndConnect($connect)
    $validation = [Net.Security.RemoteCertificateValidationCallback] {
      param($sender, $certificate, $chain, $errors)
      return $errors -eq [Net.Security.SslPolicyErrors]::None
    }
    $ssl = New-Object Net.Security.SslStream($tcp.GetStream(), $false, $validation)
    $ssl.AuthenticateAsClient($uri.Host)
    $request = "GET /v1/health HTTP/1.1`r`nHost: $($uri.Host)`r`nConnection: close`r`n`r`n"
    $bytes = [Text.Encoding]::ASCII.GetBytes($request)
    $ssl.Write($bytes, 0, $bytes.Length)
    $ssl.Flush()
    $reader = New-Object IO.StreamReader($ssl, [Text.Encoding]::ASCII, $false, 4096, $true)
    $statusLine = $reader.ReadLine()
    return [string]$statusLine -match '^HTTP/\d\.\d 2\d\d '
  } catch {
    return $false
  } finally {
    if ($reader) { $reader.Dispose() }
    if ($ssl) { $ssl.Dispose() }
    $tcp.Dispose()
  }
}

function Test-CaddyTaskRunning {
  $task = Get-ScheduledTask -TaskName $CaddyTaskName -ErrorAction SilentlyContinue
  return $task -and $task.State -eq 'Running'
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
    -Argument "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$scriptPath`" -Root `"$Root`" -TaskName `"$TaskName`" -CaddyTaskName `"$CaddyTaskName`" -HealthUrl `"$HealthUrl`" -PublicUrl `"$PublicUrl`""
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

$relayHealthy = Test-RelayHealth
if (-not $relayHealthy) {
  Write-WatchdogLog 'relay health check failed; restarting YebianSync'
  Stop-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
  Start-Sleep -Seconds 2
  Start-ScheduledTask -TaskName $TaskName

  for ($attempt = 1; $attempt -le 12; $attempt++) {
    Start-Sleep -Seconds 2
    if (Test-RelayHealth) {
      $relayHealthy = $true
      Write-WatchdogLog "relay recovered after $attempt health check(s)"
      break
    }
  }
}

if (-not $relayHealthy) {
  $task = Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
  $info = Get-ScheduledTaskInfo -TaskName $TaskName -ErrorAction SilentlyContinue
  Write-WatchdogLog (
    'relay did not recover; state={0} last_result={1}' -f
    ($(if ($task) { $task.State } else { 'missing' })),
    ($(if ($info) { $info.LastTaskResult } else { 'unknown' }))
  )
}

$caddyHealthy = $true
if (-not (Test-CaddyTaskRunning)) {
  Write-WatchdogLog 'caddy task is not running; starting it'
  Start-ScheduledTask -TaskName $CaddyTaskName -ErrorAction SilentlyContinue
  Start-Sleep -Seconds 3
  if (-not (Test-CaddyTaskRunning)) {
    $caddyHealthy = $false
    Write-WatchdogLog 'caddy task could not be started'
  }
}
if ($caddyHealthy -and -not $relayHealthy) {
  $caddyHealthy = $false
  Write-WatchdogLog 'caddy cannot serve health while relay is down'
} elseif ($caddyHealthy -and -not (Test-CaddyHttpsHealth)) {
  Write-WatchdogLog 'caddy https probe failed while task appears running; restarting YebianSyncCaddy'
  $caddyHealthy = $false
  Stop-ScheduledTask -TaskName $CaddyTaskName -ErrorAction SilentlyContinue
  Start-Sleep -Seconds 2
  Start-ScheduledTask -TaskName $CaddyTaskName -ErrorAction SilentlyContinue

  for ($attempt = 1; $attempt -le 12; $attempt++) {
    Start-Sleep -Seconds 2
    if ((Test-CaddyTaskRunning) -and (Test-CaddyHttpsHealth)) {
      $caddyHealthy = $true
      Write-WatchdogLog "caddy recovered after $attempt health check(s)"
      break
    }
  }
}

if (-not $caddyHealthy) {
  Write-WatchdogLog 'caddy did not recover; check firewall and C:\YebianSync\caddy.log'
}

if (-not $relayHealthy -or -not $caddyHealthy) {
  exit 1
}
exit 0
