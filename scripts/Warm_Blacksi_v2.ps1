$ErrorActionPreference = "Stop"
$Host.UI.RawUI.WindowTitle = "Blacksi Port v2.0.0 | Warm Shaders + Pipelines (Ryzen 5 7500X3D znver4)"

$Exe = "F:\victory-data\run_foxhound\victory.exe"
$Cache = "F:\victory-data\cache_fox"
$Dxc = "F:\victory-data\dxc\dxcompiler.dll"

if (-not (Test-Path $Exe)) {
    Write-Host "ERROR: No se encontro $Exe" -ForegroundColor Red
    Read-Host "Presiona Enter para salir"
    exit 1
}

$env:VICTORY_CACHE = $Cache
if (Test-Path $Dxc) { $env:VICTORY_DXC = $Dxc }
$env:RUST_LOG = "error"
$env:NO_COLOR = "1"

Write-Host "=================================================================" -ForegroundColor Cyan
Write-Host "  Blacksi Port v2.0.0 - Re-Warm de Shaders + Pipelines (znver4)" -ForegroundColor Cyan
Write-Host "  Binario : $Exe" -ForegroundColor Gray
Write-Host "  Cache   : $Cache" -ForegroundColor Gray
Write-Host "=================================================================" -ForegroundColor Cyan
Write-Host ""

$sw = [System.Diagnostics.Stopwatch]::StartNew()
Write-Host "[1/1] Ejecutando warm en $Cache ..." -ForegroundColor Yellow
& $Exe warm
$rc = $LASTEXITCODE
$sw.Stop()

Write-Host ""
if ($rc -eq 0) {
    Write-Host ("LISTO! Warm completado en {0:mm\:ss}" -f $sw.Elapsed) -ForegroundColor Green
} else {
    Write-Host ("Warm termino con codigo $rc en {0:mm\:ss}" -f $sw.Elapsed) -ForegroundColor Red
}
Read-Host "Presiona Enter para cerrar"
