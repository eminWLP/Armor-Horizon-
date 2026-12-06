# Tekrarlanabilir Godot 4.7 kapısı (F0.3)
$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $RepoRoot

$godot = Get-Command "godot_console.exe" -ErrorAction SilentlyContinue
if (-not $godot) {
    Write-Output "ÇALIŞTIRILMADI: godot_console.exe bulunamadı"
    exit 0
}

Write-Output "Godot ikilisi bulundu: $($godot.Source)"
node tools/verify_godot_rust_match.mjs
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}
