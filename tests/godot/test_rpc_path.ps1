$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$srvOut = Join-Path $env:TEMP "ah_rpc_srv_out.log"
$srvErr = Join-Path $env:TEMP "ah_rpc_srv_err.log"
$cliOut = Join-Path $env:TEMP "ah_rpc_cli_out.log"
$cliErr = Join-Path $env:TEMP "ah_rpc_cli_err.log"

$srv = Start-Process -FilePath "godot_console.exe" -ArgumentList "--headless --path `"$repo`" res://server.tscn" -RedirectStandardOutput $srvOut -RedirectStandardError $srvErr -PassThru -WindowStyle Hidden
Start-Sleep -Milliseconds 800
$cli = Start-Process -FilePath "godot_console.exe" -ArgumentList "--headless --path `"$repo`" res://main.tscn --connect=127.0.0.1" -RedirectStandardOutput $cliOut -RedirectStandardError $cliErr -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 3

Stop-Process -Id $cli.Id -Force -ErrorAction SilentlyContinue
Stop-Process -Id $srv.Id -Force -ErrorAction SilentlyContinue

$srvText = Get-Content $srvOut -Raw
$cliErrText = Get-Content $cliErr -Raw
Write-Host $srvText
if ($cliErrText) {
  Write-Host "CLIENT_STDERR:"
  Write-Host $cliErrText
}

$matches = [regex]::Matches($srvText, "submit_input_count=(\d+)")
if ($matches.Count -eq 0) {
  Write-Error "submit_input_count logu bulunamadi"
  exit 1
}
$lastCount = [int]$matches[$matches.Count - 1].Groups[1].Value
if ($lastCount -le 0) {
  Write-Error "RPC yol hizalama basarisiz: submit_input_count=$lastCount"
  exit 1
}
if ($cliErrText -match "Node not found|Invalid packet|Unable to get the RPC") {
  Write-Error "Istemci RPC hatasi tespit edildi"
  exit 1
}
Write-Host "Godot headless RPC path test PASSED (submit_input_count=$lastCount)"
