# Self-test: lanza run_foxhound con el entorno del launcher (perfil por defecto, log info), espera y cierra.
param([int]$Seconds = 300, [string]$Log = "F:\victory-data\selftest.log", [string]$Runner = "F:\victory-data\run_foxhound\victory.exe")
$launcher = "F:\Backup C\LEONIDA\BlacksiPort.ps1"
$ast = [System.Management.Automation.Language.Parser]::ParseFile($launcher, [ref]$null, [ref]$null)
$top = $ast.EndBlock.Statements
# Variables de rutas del principio del launcher + las dos funciones de entorno.
foreach ($s in $top) {
    $t = $s.Extent.Text
    if ($t -match '^\$(Version|RunDir|CacheDir|DataDir|StateDir|TeleFile|GameExe)\s*=' -or $t -match '^function (Get-HardwareInfo|Set-VictoryEnv)\b') {
        . ([scriptblock]::Create($t))
    }
}
$hw = Get-HardwareInfo
$cmbProfile = $null; $chkFullscreen = $null; $chkMnk = $null
$chkDetailLog = [pscustomobject]@{ Checked = $true }
Set-VictoryEnv
Get-Process victory -ErrorAction SilentlyContinue | Stop-Process -Force
$p = Start-Process cmd.exe -ArgumentList "/c `"`"$Runner`" run `"$GameExe`" --console series-s --execute > `"$Log`" 2>&1`"" -WorkingDirectory (Split-Path $GameExe) -WindowStyle Hidden -PassThru
Start-Sleep 2
Get-Process victory -ErrorAction SilentlyContinue | ForEach-Object { $_.PriorityClass = "AboveNormal" }
Start-Sleep ($Seconds - 2)
Get-Process victory -ErrorAction SilentlyContinue | Stop-Process -Force
"done: $Log"
