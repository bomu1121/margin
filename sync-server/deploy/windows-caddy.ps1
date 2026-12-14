param(
  [string]$Root = 'C:\YebianSync',
  [string]$TaskName = 'YebianSyncCaddy',
  [string]$CaddyExe = '',
  [string]$ConfigPath = '',
  [string]$PublicUrl = 'https://119.91.210.85',
  [int]$WaitSeconds = 30,
  [switch]$SkipPublicCheck
)

$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

if (-not $CaddyExe) { $CaddyExe = Join-Path $Root 'caddy.exe' }
if (-not $ConfigPath) { $ConfigPath = Join-Path $Root 'Caddyfile' }
if (-not (Test-Path -LiteralPath $CaddyExe)) {
  throw "Missing Caddy binary: $CaddyExe"
}
if (-not (Test-Path -LiteralPath $ConfigPath)) {
  throw "Missing Caddy config: $ConfigPath"
}

$caddyVersion = (& $CaddyExe version 2>&1 | Select-Object -First 1)
Write-Output "caddy_version=$caddyVersion"
$versionMatch = [regex]::Match([string]$caddyVersion, 'v?(\d+)\.(\d+)\.(\d+)')
if (-not $versionMatch.Success) {
  throw "Unable to parse Caddy version: $caddyVersion"
}
$caddySemver = [version]::new(
  [int]$versionMatch.Groups[1].Value,
  [int]$versionMatch.Groups[2].Value,
  [int]$versionMatch.Groups[3].Value
)
if ($caddySemver -lt [version]'2.11.9') {
  throw "Caddy v2.11.9 or newer is required for Let's Encrypt IP certificates; found $caddyVersion"
}

& $CaddyExe validate --config $ConfigPath --adapter caddyfile
if ($LASTEXITCODE -ne 0) {
  throw "Caddy configuration validation failed: $ConfigPath"
}

# Tencent Cloud firewall is not the only blocker: Windows Server also has an
# inbound firewall enabled by default. Allow only Caddy's public HTTP/HTTPS
# entrypoints. The sync service stays on loopback 127.0.0.1:8787.
foreach ($port in 80, 443) {
  $ruleName = "YebianSync-Caddy-$port"
  if (Get-NetFirewallRule -Name $ruleName -ErrorAction SilentlyContinue) {
    Remove-NetFirewallRule -Name $ruleName
  }
  New-NetFirewallRule `
    -Name $ruleName `
    -DisplayName "Yebian Sync Caddy TCP $port" `
    -Direction Inbound `
    -Protocol TCP `
    -LocalPort $port `
    -Action Allow `
    -Profile Any `
    | Out-Null
}
Write-Output 'caddy_windows_firewall=80,443'

$existing = Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
if ($existing) {
  Stop-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
  Start-Sleep -Seconds 2
}

$action = New-ScheduledTaskAction `
  -Execute $CaddyExe `
  -Argument "run --config `"$ConfigPath`" --adapter caddyfile" `
  -WorkingDirectory $Root
$trigger = New-ScheduledTaskTrigger -AtStartup
$principal = New-ScheduledTaskPrincipal -UserId 'SYSTEM' -LogonType ServiceAccount -RunLevel Highest
$settings = New-ScheduledTaskSettingsSet `
  -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries `
  -StartWhenAvailable `
  -RestartCount 999 -RestartInterval (New-TimeSpan -Minutes 1)
$settings.ExecutionTimeLimit = 'PT0S'

Register-ScheduledTask `
  -TaskName $TaskName -Action $action -Trigger $trigger `
  -Principal $principal -Settings $settings -Force | Out-Null
Start-ScheduledTask -TaskName $TaskName

function Test-LocalHttpsHealth {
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

function Test-PublicHttpsHealth {
  try {
    $response = Invoke-WebRequest -UseBasicParsing -TimeoutSec 5 `
      "$($PublicUrl.TrimEnd('/'))/v1/health"
    return $response.StatusCode -ge 200 -and $response.StatusCode -lt 300
  } catch {
    return $false
  }
}

$localHealthy = $false
$deadline = (Get-Date).AddSeconds($WaitSeconds)
while ((Get-Date) -lt $deadline) {
  if (Test-LocalHttpsHealth) {
    $localHealthy = $true
    break
  }
  Start-Sleep -Seconds 2
}

$task = Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
$info = Get-ScheduledTaskInfo -TaskName $TaskName -ErrorAction SilentlyContinue
Write-Output "caddy_task_state=$(if ($task) { $task.State } else { 'missing' })"
Write-Output "caddy_local_https_healthy=$localHealthy"
if (-not $localHealthy -and $info) {
  Write-Output "caddy_last_task_result=$($info.LastTaskResult)"
  Write-Output 'caddy_log=C:\YebianSync\caddy.log'
}

if (-not $SkipPublicCheck) {
  $publicHealthy = Test-PublicHttpsHealth
  Write-Output "caddy_public_https_healthy=$publicHealthy"
  if (-not $publicHealthy) {
    Write-Output 'public_check_note=public self-check can fail behind NAT hairpin; verify from an external client'
  }
}

if (-not $localHealthy) {
  exit 1
}
exit 0
