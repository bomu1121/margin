param(
  [Parameter(Mandatory = $true)]
  [AllowEmptyString()]
  [string]$Filter
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$crate = Join-Path $root 'src-tauri'

Push-Location $crate
try {
  $previousErrorAction = $ErrorActionPreference
  $ErrorActionPreference = 'Continue'
  $testArgs = @('test', '--lib')
  if ($Filter) { $testArgs += $Filter }
  $testArgs += '--no-run'
  $output = & cargo @testArgs 2>&1
  $exit = $LASTEXITCODE
  $ErrorActionPreference = $previousErrorAction
  $output | ForEach-Object { Write-Host $_ }
  if ($exit -ne 0) { exit $exit }

  $line = $output | Where-Object { $_ -match 'Executable unittests .+ \((.+\.exe)\)' } | Select-Object -Last 1
  if ($line -notmatch 'Executable unittests .+ \((.+\.exe)\)') {
    throw "cargo did not report a test executable for filter '$Filter'"
  }
  $exe = $Matches[1]

  $mt = Get-Command mt.exe -ErrorAction SilentlyContinue
  if (-not $mt) {
    $mt = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Recurse -Filter mt.exe -ErrorAction SilentlyContinue |
      Where-Object { $_.FullName -match '\\x64\\mt\.exe$' } |
      Sort-Object FullName -Descending |
      Select-Object -First 1
  }
  if (-not $mt) {
    throw 'mt.exe was not found; Common Controls manifest injection is unavailable'
  }
  $mtPath = if ($mt.Source) { $mt.Source } else { $mt.FullName }

  $manifest = Join-Path $env:TEMP 'yebian-agent-test.manifest'
  $manifestXml = @'
<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*" />
    </dependentAssembly>
  </dependency>
</assembly>
'@
  [IO.File]::WriteAllText($manifest, $manifestXml, [Text.UTF8Encoding]::new($false))

  & $mtPath -nologo -manifest $manifest "-outputresource:$exe;#1"
  if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
  if ($Filter) {
    & $exe $Filter
  } else {
    & $exe
  }
  exit $LASTEXITCODE
} finally {
  Pop-Location
}
