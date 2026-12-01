# Secret Americas | Blacksi Port v0.2.0 - Launcher & Debug HUD
#Requires -Version 5.1
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

$Version   = "v2.2.1"
$AppTitle  = "Secret Americas | Blacksi Port $Version"
$Repo      = "F:\victory-data\foxhound"
$GameExe   = "F:\GTAVI\GTA6-mllorente37dump\game_scarlett_master.exe"
$ShadersRpf= "F:\GTAVI\GTA6-mllorente37dump\shaders.rpf"
$RunDir    = "F:\victory-data\run_foxhound"
$Runner    = "$RunDir\victory.exe"
$CacheDir  = "F:\victory-data\cache_fox"
$DataDir   = "F:\victory-data\data_fox"
$StateDir  = "F:\victory-data\state_fox"
$LogFile   = "F:\victory-data\ultima_corrida_fox.log"
$TeleFile  = "$RunDir\telemetry.json"

New-Item -ItemType Directory -Force $RunDir, $CacheDir, $DataDir, $StateDir | Out-Null

# --- Detectar hardware del equipo ---
function Get-HardwareInfo {
    $cpuObj = Get-CimInstance Win32_Processor | Select-Object -First 1
    $cpu = $cpuObj.Name.Trim()
    $cores = [int]$cpuObj.NumberOfCores
    $gpuObj = Get-CimInstance Win32_VideoController | Where-Object { $_.Name -match "NVIDIA|AMD|Radeon|RTX|GTX" } | Select-Object -First 1
    if (-not $gpuObj) { $gpuObj = Get-CimInstance Win32_VideoController | Select-Object -First 1 }
    $gpu = $gpuObj.Name.Trim()
    $mems = Get-CimInstance Win32_PhysicalMemory
    $ramGB = [math]::Round((($mems | Measure-Object -Property Capacity -Sum).Sum / 1GB), 0)
    $speed = ($mems | Where-Object { $_.ConfiguredClockSpeed -gt 0 } | Select-Object -First 1).ConfiguredClockSpeed
    if (-not $speed) { $speed = ($mems | Where-Object { $_.Speed -gt 0 } | Select-Object -First 1).Speed }
    $speedStr = if ($speed) { "$speed MHz" } else { "N/D" }
    return @{
        CPU        = $cpu
        Cores      = $cores
        GPU        = $gpu
        RAM        = "$ramGB GB @ $speedStr"
        TotalRamGB = $ramGB
    }
}

$hw = Get-HardwareInfo

# --- Preparar variables de entorno para Blacksi Port v2.0.1 (VIctory-NVIDIA 28-Nov + DLSS 4 Preset K + 7500X3D) ---
function Set-VictoryEnv {
    Get-ChildItem Env: | Where-Object { $_.Name -like "VICTORY_*" -or $_.Name -like "VILOCITY_*" } | ForEach-Object { Remove-Item "Env:$($_.Name)" -ErrorAction SilentlyContinue }

    $workers   = if ($hw.Cores -le 4) { "4" } else { "6" }
    $landWorkers = if ($hw.Cores -le 4) { "4" } else { "8" }
    # Ventanas de memoria directo a VRAM por ReBAR (16 GB). El port igual deja de usarla si queda menos de 1/5 libre.
    $barMb     = if ($hw.TotalRamGB -le 18) { "512" } else { "4096" }
    $discardMb = if ($hw.TotalRamGB -le 18) { "5120" } else { "4096" }

    $base = @{
        VICTORY_D3D12_AGILITY         = "F:\victory-data\agility\x64"
        VICTORY_STREAMLINE_DIR        = "F:\victory-data\streamline\bin\x64"
        VICTORY_GAME_DIR              = "F:\GTAVI\GTA6-mllorente37dump"
        VICTORY_CACHE_DIR             = $CacheDir
        VICTORY_DATA_DIR              = $DataDir
        VICTORY_KEYS                  = "35:Enter,45:Enter,55:Enter,65:Enter,80:Enter"
        VICTORY_TELEMETRY_FILE        = $TeleFile
        VICTORY_D3D12_DRED            = "0"
        # Fast recipe (7500X3D 12 hilos + 16 GB DDR5 EXPO 6000)
        VICTORY_THIN                  = "1"; VICTORY_THIN_THREADS = $workers; VICTORY_RELAY = "2"; VICTORY_RELAY_COPY = "1"; VICTORY_WIDE_BACK = "1"
        VICTORY_CARD_REHASH_RUNS      = "1"; VICTORY_JOIN_COPIES = "1"; VICTORY_CARD_STEPS = "2"; VICTORY_CARD_AWAKE = "0"
        VICTORY_CARD_BUFFERS_MIN_KB   = "64"; VICTORY_INDIRECT_WINDOW = "1"; VICTORY_INDIRECT_BATCH = "2"
        VICTORY_UPLOAD_AHEAD          = "1"; VICTORY_SHOW_AFTER = "1"; VICTORY_MAP_THREADS = "1"
        VICTORY_WC_NO_BACK            = "1"; VICTORY_WC_NO_BACK_MIN_KB = "1024"
        VICTORY_SOFT_VIEWS            = "copies"
        VICTORY_TEXTURE_POOL          = "1"; VICTORY_RIPE_BLOCKS = "0"; VICTORY_TEXTURE_NO_WAIT = "1"; VICTORY_TEXTURE_CATCHUP = "0"
        VICTORY_TEXTURE_STAGE_MS      = "8"; VICTORY_LEVELS_ON_DEMAND = "0"
        VICTORY_PRELUDE_UPLOADS       = "1"; VICTORY_SHOW_NEW_LATER = "1"; VICTORY_POOL_SMALL = "0"; VICTORY_TABLED_REREAD = "1"
        VICTORY_QUEUE_HOST_TEXTURES   = "0"
        VICTORY_HEAP_SYNC_FIRST       = "1"; VICTORY_SYNC_IN_PLACE = "1"; VICTORY_SPANS_QUICK = "1"; VICTORY_SYNC_FINE = "1"
        VICTORY_HEAP_SYNC_AT_SUBMIT   = "1"
        VICTORY_AMBIENT               = "1.2"; VICTORY_AMBIENT_AIR = "1.5"; VICTORY_AMBIENT_SPECULAR = "1"
        VICTORY_FRESH_OPEN            = "1"
        VICTORY_EARLY_DEPTH           = "1"
        VICTORY_PIPELINE_BOOK         = "1"
        # Sin decal defrag, sin heat-haze borroso, sin motion blur
        VICTORY_LEAVE_OUT             = "02384a60fda6f2d0,731a39171b568298,51e19585b4753814"
        # DLSS 4 Transformer + Nitidez AF16x
        VICTORY_DLSS_PRESET           = "k"
        VICTORY_FORCE_AF              = "16"
        # Workers y RAM
        VICTORY_WIDE_THREADS          = $workers
        VICTORY_WIDE_SPIN             = "200"
        VICTORY_NT_COPY               = "1"
        VICTORY_COPY_PARALLEL_KB      = "256"
        VICTORY_WC_BAR                = "1"
        VICTORY_WINDOWS_BAR_MB        = $barMb
        VICTORY_TEXSPK_PASS_MS        = "4"
        VICTORY_EARLY_TEXTURES_MS     = "4"
        VICTORY_RECHECK_SOON          = "0"
        VICTORY_PASSES_HOT            = "1"
        VICTORY_HELPER_PRIORITY       = "1"
        VICTORY_POOL_DISCARD          = "1"
        VICTORY_POOL_DISCARD_BELOW_MB = $discardMb
        VICTORY_BURY_ASIDE            = "1"
        VICTORY_FILL_TITLE            = "2"
        VICTORY_PLACED_ORDER          = "1"
        VICTORY_LAND_SKIP             = "1"
        VICTORY_LAND_THREADS          = $landWorkers
        VICTORY_JOIN_PARTS            = $workers
    }
    foreach ($k in $base.Keys) { Set-Item "Env:$k" $base[$k] }

    $prof = if ($cmbProfile -and $cmbProfile.SelectedItem) { $cmbProfile.SelectedItem.ToString() } else { "Blacksi Nitidez + Max FPS (DLSS Quality + Preset K)" }
    $script:consoleProfile = "series-s"
    if ($prof -like "Blacksi Ultra 1440p Series X + FG 3x*") {
        $script:consoleProfile = "series-x"
        $env:VICTORY_NATIVE_1440P = "1"
        $env:VICTORY_DLSS         = "1"
        $env:VICTORY_DLSS_MODE    = "quality"
        $env:VICTORY_FRAMEGEN     = "1"
        $env:VICTORY_FRAMEGEN_X   = "3"
    } elseif ($prof -like "Blacksi Ultra 1440p Series X*") {
        $script:consoleProfile = "series-x"
        $env:VICTORY_NATIVE_1440P = "1"
        $env:VICTORY_DLSS         = "1"
        $env:VICTORY_DLSS_MODE    = "quality"
        $env:VICTORY_FRAMEGEN     = "0"
    } elseif ($prof -like "Blacksi Nitidez + Multi-FG 4x*") {
        $env:VICTORY_DLSS         = "1"
        $env:VICTORY_DLSS_MODE    = "quality"
        $env:VICTORY_FRAMEGEN     = "1"
        $env:VICTORY_FRAMEGEN_X   = "4"
    } elseif ($prof -like "Blacksi Nitidez + Multi-FG 3x*") {
        $env:VICTORY_DLSS         = "1"
        $env:VICTORY_DLSS_MODE    = "quality"
        $env:VICTORY_FRAMEGEN     = "1"
        $env:VICTORY_FRAMEGEN_X   = "3"
    } elseif ($prof -like "Blacksi Nitidez + FG 2x*") {
        $env:VICTORY_DLSS         = "1"
        $env:VICTORY_DLSS_MODE    = "quality"
        $env:VICTORY_FRAMEGEN     = "1"
        $env:VICTORY_FRAMEGEN_X   = "2"
    } elseif ($prof -like "Clásico*") {
        $env:VICTORY_DLSS         = "0"
        $env:VICTORY_FRAMEGEN     = "0"
    } else {
        $env:VICTORY_DLSS         = "1"
        $env:VICTORY_DLSS_MODE    = "quality"
        $env:VICTORY_FRAMEGEN     = "0"
    }
    $env:VICTORY_FULLSCREEN = if ($chkFullscreen -and $chkFullscreen.Checked) { "1" } else { "0" }
    if ($chkMnk -and $chkMnk.Checked) {
        $bindDst = Join-Path $RunDir "bindings.ini"
        if (Test-Path $bindDst) { $env:VICTORY_MNK_BINDINGS = $bindDst }
    }
    $env:VICTORY_LOG = if ($chkDetailLog -and $chkDetailLog.Checked) { "info" } else { "warn" }
    # Sin tope de 30: el juego espera el tick de 33,3 ms antes de cada present, asi un frame de 40 ms se va a 66,6 (15 fps). 0 = sin espera, y el loader parchea la tasa del juego a "sin limite".
    $env:VICTORY_FRAME_INTERVAL_MS = "0"
}

# --- Colores y fuentes ---
$bgDark   = [System.Drawing.Color]::FromArgb(24, 24, 27)
$bgCard   = [System.Drawing.Color]::FromArgb(39, 39, 42)
$fgMain   = [System.Drawing.Color]::FromArgb(244, 244, 245)
$fgMuted  = [System.Drawing.Color]::FromArgb(161, 161, 170)
$accent   = [System.Drawing.Color]::FromArgb(59, 130, 246)
$green    = [System.Drawing.Color]::FromArgb(34, 197, 94)
$fontTitle= New-Object System.Drawing.Font("Segoe UI", 14, [System.Drawing.FontStyle]::Bold)
$fontSub  = New-Object System.Drawing.Font("Segoe UI", 9.5, [System.Drawing.FontStyle]::Regular)
$fontBold = New-Object System.Drawing.Font("Segoe UI", 10, [System.Drawing.FontStyle]::Bold)
$fontMono = New-Object System.Drawing.Font("Consolas", 10.5, [System.Drawing.FontStyle]::Bold)

# --- Ventana principal ---
$form = New-Object System.Windows.Forms.Form
$form.Text = $AppTitle
$form.Size = New-Object System.Drawing.Size(560, 535)
$form.StartPosition = "CenterScreen"
$form.BackColor = $bgDark
$form.ForeColor = $fgMain
$form.FormBorderStyle = "FixedSingle"
$form.MaximizeBox = $false
if (Test-Path "D:\victory-data\blacksi.ico") {
    try { $form.Icon = New-Object System.Drawing.Icon("D:\victory-data\blacksi.ico") } catch {}
}

$tabs = New-Object System.Windows.Forms.TabControl
$tabs.Dock = "Fill"
$tabs.Font = $fontSub
$form.Controls.Add($tabs)

# ==================== TAB 1: INICIO / PRECARGA ====================
$tabHome = New-Object System.Windows.Forms.TabPage
$tabHome.Text = "Inicio / Precarga"
$tabHome.BackColor = $bgDark
$tabHome.ForeColor = $fgMain
$tabs.TabPages.Add($tabHome)

$lblHeader = New-Object System.Windows.Forms.Label
$lblHeader.Text = "Secret Americas | Blacksi Port"
$lblHeader.Font = $fontTitle
$lblHeader.ForeColor = $fgMain
$lblHeader.Location = New-Object System.Drawing.Point(20, 16)
$lblHeader.AutoSize = $true
$tabHome.Controls.Add($lblHeader)

$lblVer = New-Object System.Windows.Forms.Label
$lblVer.Text = "Build $Version  •  Windows 10 Agility SDK  •  Series S Profile"
$lblVer.Font = $fontSub
$lblVer.ForeColor = $fgMuted
$lblVer.Location = New-Object System.Drawing.Point(22, 46)
$lblVer.AutoSize = $true
$tabHome.Controls.Add($lblVer)

# Tarjeta de hardware
$grpHw = New-Object System.Windows.Forms.GroupBox
$grpHw.Text = " Equipo detectado "
$grpHw.ForeColor = $fgMuted
$grpHw.BackColor = $bgCard
$grpHw.Location = New-Object System.Drawing.Point(20, 78)
$grpHw.Size = New-Object System.Drawing.Size(500, 95)
$tabHome.Controls.Add($grpHw)

$lblHwText = New-Object System.Windows.Forms.Label
$lblHwText.Text = "CPU:  $($hw.CPU)`r`nGPU:  $($hw.GPU)`r`nRAM:  $($hw.RAM)"
$lblHwText.Font = $fontSub
$lblHwText.ForeColor = $fgMain
$lblHwText.Location = New-Object System.Drawing.Point(12, 22)
$lblHwText.Size = New-Object System.Drawing.Size(476, 66)
$grpHw.Controls.Add($lblHwText)

# Selector de perfil de rendimiento
$lblProf = New-Object System.Windows.Forms.Label
$lblProf.Text = "Perfil:"
$lblProf.Font = $fontSub
$lblProf.ForeColor = $fgMuted
$lblProf.Location = New-Object System.Drawing.Point(20, 184)
$lblProf.Size = New-Object System.Drawing.Size(45, 22)
$tabHome.Controls.Add($lblProf)

$cmbProfile = New-Object System.Windows.Forms.ComboBox
$cmbProfile.DropDownStyle = "DropDownList"
$cmbProfile.BackColor = $bgCard
$cmbProfile.ForeColor = $fgMain
$cmbProfile.Location = New-Object System.Drawing.Point(68, 181)
$cmbProfile.Size = New-Object System.Drawing.Size(262, 24)
[void]$cmbProfile.Items.Add("Blacksi Nitidez + Max FPS (DLSS Quality + Preset K)")
[void]$cmbProfile.Items.Add("Blacksi Nitidez + FG 2x (DLSS Quality + Preset K)")
[void]$cmbProfile.Items.Add("Blacksi Nitidez + Multi-FG 3x (RTX 50 + Preset K)")
[void]$cmbProfile.Items.Add("Blacksi Nitidez + Multi-FG 4x (RTX 50 + Preset K)")
[void]$cmbProfile.Items.Add("Blacksi Ultra 1440p Series X (DLSS Quality + Preset K)")
[void]$cmbProfile.Items.Add("Blacksi Ultra 1440p Series X + FG 3x (RTX 50)")
[void]$cmbProfile.Items.Add("Clásico Sin DLSS (Seguro)")
$cmbProfile.SelectedIndex = 0
$tabHome.Controls.Add($cmbProfile)

$chkFullscreen = New-Object System.Windows.Forms.CheckBox
$chkFullscreen.Text = "Pantalla completa 1:1 (F11)"
$chkFullscreen.ForeColor = $fgMain
$chkFullscreen.Checked = $true
$chkFullscreen.Location = New-Object System.Drawing.Point(342, 174)
$chkFullscreen.AutoSize = $true
$tabHome.Controls.Add($chkFullscreen)

$chkMnk = New-Object System.Windows.Forms.CheckBox
$chkMnk.Text = "Teclado y Mouse (F9 libera)"
$chkMnk.ForeColor = $fgMuted
$chkMnk.Location = New-Object System.Drawing.Point(342, 194)
$chkMnk.AutoSize = $true
$tabHome.Controls.Add($chkMnk)

$chkDetailLog = New-Object System.Windows.Forms.CheckBox
$chkDetailLog.Text = "Log detallado (info)"
$chkDetailLog.ForeColor = $fgMuted
$chkDetailLog.Location = New-Object System.Drawing.Point(342, 214)
$chkDetailLog.AutoSize = $true
$tabHome.Controls.Add($chkDetailLog)

# Botones principales
$btnLaunch = New-Object System.Windows.Forms.Button
$btnLaunch.Text = "Lanzar directo"
$btnLaunch.Font = $fontBold
$btnLaunch.BackColor = $green
$btnLaunch.ForeColor = [System.Drawing.Color]::White
$btnLaunch.FlatStyle = "Flat"
$btnLaunch.FlatAppearance.BorderSize = 0
$btnLaunch.Location = New-Object System.Drawing.Point(20, 238)
$btnLaunch.Size = New-Object System.Drawing.Size(240, 46)
$tabHome.Controls.Add($btnLaunch)

$btnPreload = New-Object System.Windows.Forms.Button
$btnPreload.Text = "Precargar todo (Shaders + Warm)"
$btnPreload.Font = $fontBold
$btnPreload.BackColor = $accent
$btnPreload.ForeColor = [System.Drawing.Color]::White
$btnPreload.FlatStyle = "Flat"
$btnPreload.FlatAppearance.BorderSize = 0
$btnPreload.Location = New-Object System.Drawing.Point(280, 238)
$btnPreload.Size = New-Object System.Drawing.Size(240, 46)
$tabHome.Controls.Add($btnPreload)

# Barra de progreso de precarga
$lblProgStatus = New-Object System.Windows.Forms.Label
$lblProgStatus.Text = "Listo para lanzar o precargar."
$lblProgStatus.Font = $fontSub
$lblProgStatus.ForeColor = $fgMuted
$lblProgStatus.Location = New-Object System.Drawing.Point(20, 296)
$lblProgStatus.Size = New-Object System.Drawing.Size(420, 22)
$tabHome.Controls.Add($lblProgStatus)

$lblProgPct = New-Object System.Windows.Forms.Label
$lblProgPct.Text = "0%"
$lblProgPct.Font = $fontMono
$lblProgPct.ForeColor = $fgMain
$lblProgPct.TextAlign = "MiddleRight"
$lblProgPct.Location = New-Object System.Drawing.Point(450, 294)
$lblProgPct.Size = New-Object System.Drawing.Size(70, 22)
$tabHome.Controls.Add($lblProgPct)

$progBar = New-Object System.Windows.Forms.ProgressBar
$progBar.Location = New-Object System.Drawing.Point(20, 322)
$progBar.Size = New-Object System.Drawing.Size(500, 24)
$progBar.Minimum = 0
$progBar.Maximum = 100
$progBar.Value = 0
$tabHome.Controls.Add($progBar)

$txtLog = New-Object System.Windows.Forms.TextBox
$txtLog.Multiline = $true
$txtLog.ReadOnly = $true
$txtLog.ScrollBars = "Vertical"
$txtLog.BackColor = $bgCard
$txtLog.ForeColor = $fgMuted
$txtLog.Font = New-Object System.Drawing.Font("Consolas", 8.5)
$txtLog.Location = New-Object System.Drawing.Point(20, 356)
$txtLog.Size = New-Object System.Drawing.Size(500, 88)
$tabHome.Controls.Add($txtLog)

# ==================== TAB 2: DEBUG ====================
$tabDebug = New-Object System.Windows.Forms.TabPage
$tabDebug.Text = "Debug"
$tabDebug.BackColor = $bgDark
$tabDebug.ForeColor = $fgMain
$tabs.TabPages.Add($tabDebug)

$lblDbgTitle = New-Object System.Windows.Forms.Label
$lblDbgTitle.Text = "Monitor de rendimiento en vivo — $AppTitle"
$lblDbgTitle.Font = $fontBold
$lblDbgTitle.ForeColor = $fgMain
$lblDbgTitle.Location = New-Object System.Drawing.Point(16, 14)
$lblDbgTitle.AutoSize = $true
$tabDebug.Controls.Add($lblDbgTitle)

$chkTopMost = New-Object System.Windows.Forms.CheckBox
$chkTopMost.Text = "Siempre visible (Overlay)"
$chkTopMost.ForeColor = $fgMain
$chkTopMost.Location = New-Object System.Drawing.Point(16, 40)
$chkTopMost.AutoSize = $true
$chkTopMost.Add_CheckedChanged({ $form.TopMost = $chkTopMost.Checked })
$tabDebug.Controls.Add($chkTopMost)

$btnResetStats = New-Object System.Windows.Forms.Button
$btnResetStats.Text = "Resetear AVG / 1% / 0.1%"
$btnResetStats.BackColor = $bgCard
$btnResetStats.ForeColor = $fgMain
$btnResetStats.FlatStyle = "Flat"
$btnResetStats.Location = New-Object System.Drawing.Point(340, 36)
$btnResetStats.Size = New-Object System.Drawing.Size(180, 26)
$tabDebug.Controls.Add($btnResetStats)

$lblMetrics = New-Object System.Windows.Forms.Label
$lblMetrics.Font = $fontMono
$lblMetrics.BackColor = $bgCard
$lblMetrics.ForeColor = $fgMain
$lblMetrics.Location = New-Object System.Drawing.Point(16, 72)
$lblMetrics.Size = New-Object System.Drawing.Size(504, 195)
$lblMetrics.Padding = New-Object System.Windows.Forms.Padding(12)
$lblMetrics.Text = "Esperando telemetria del juego..."
$tabDebug.Controls.Add($lblMetrics)

$grpHwDbg = New-Object System.Windows.Forms.GroupBox
$grpHwDbg.Text = " Especificaciones del equipo "
$grpHwDbg.ForeColor = $fgMuted
$grpHwDbg.BackColor = $bgCard
$grpHwDbg.Location = New-Object System.Drawing.Point(16, 280)
$grpHwDbg.Size = New-Object System.Drawing.Size(504, 105)
$tabDebug.Controls.Add($grpHwDbg)

$lblHwDbg = New-Object System.Windows.Forms.Label
$lblHwDbg.Text = "CPU:  $($hw.CPU)`r`nGPU:  $($hw.GPU)`r`nRAM:  $($hw.RAM)"
$lblHwDbg.Font = $fontSub
$lblHwDbg.ForeColor = $fgMain
$lblHwDbg.Location = New-Object System.Drawing.Point(12, 24)
$lblHwDbg.Size = New-Object System.Drawing.Size(480, 70)
$grpHwDbg.Controls.Add($lblHwDbg)

# --- Estado de telemetría ---
$script:fpsSamples = New-Object System.Collections.Generic.List[double]
$script:inWorldReset = $false
$script:preloadProc = $null
$script:preloadPhase = 0
$script:preloadLogPath = "$StateDir\preload_live.log"

$btnResetStats.Add_Click({ $script:fpsSamples.Clear() })

function Start-GameDirect {
    Set-VictoryEnv
    $old = Get-Process vilocity,victory -ErrorAction SilentlyContinue
    if ($old) {
        $old | Stop-Process -Force -ErrorAction SilentlyContinue
        $old | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue
    }
    if (Test-Path $TeleFile) { Remove-Item $TeleFile -Force -ErrorAction SilentlyContinue }
    $script:fpsSamples.Clear()
    $script:inWorldReset = $false
    $txtLog.AppendText("[$(Get-Date -Format 'HH:mm:ss')] Lanzando $AppTitle ($($cmbProfile.SelectedItem))...`r`n")
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = "cmd.exe"
    $psi.Arguments = "/c `"`"$Runner`" run `"$GameExe`" --console $($script:consoleProfile) --execute > `"$LogFile`" 2>&1`""
    $psi.WorkingDirectory = Split-Path $GameExe -Parent
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    [System.Diagnostics.Process]::Start($psi) | Out-Null
    Start-Sleep -Milliseconds 600
    Get-Process victory -ErrorAction SilentlyContinue | ForEach-Object { try { $_.PriorityClass = "AboveNormal" } catch {} }
    $tabs.SelectedTab = $tabDebug
}

$btnLaunch.Add_Click({ Start-GameDirect })

# --- Precarga con progreso (abre consola visible de Shaders + Warm v2.0) ---
$btnPreload.Add_Click({
    $txtLog.AppendText("[$(Get-Date -Format 'HH:mm:ss')] Abriendo consola de Shaders + Warm v2.0...`r`n")
    $warmScript = Join-Path $PSScriptRoot "Warm_Blacksi_v2.ps1"
    Start-Process powershell.exe -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$warmScript`""
})

# --- Timer de actualización (cada 500 ms) ---
$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 500
$timer.Add_Tick({
    # 1. Progreso de precarga
    if ($script:preloadPhase -gt 0 -and $script:preloadProc -ne $null) {
        if ($script:preloadPhase -eq 1) {
            if (Test-Path $script:preloadLogPath) {
                $lines = Get-Content $script:preloadLogPath -Tail 5 -ErrorAction SilentlyContinue
                foreach ($l in $lines) {
                    if ($l -match "(\d+)\s+shaders in the cache") {
                        $done = [int]$matches[1]
                        $pct = [math]::Min(45, [math]::Floor(($done / 25663.0) * 45))
                        $progBar.Value = $pct
                        $lblProgPct.Text = "$pct%"
                        $lblProgStatus.Text = "Fase 1/2: Shaders ($done / ~25663)..."
                    }
                }
            }
            if ($script:preloadProc.HasExited) {
                $progBar.Value = 50
                $lblProgPct.Text = "50%"
                $lblProgStatus.Text = "Fase 2/2: Precalentando pipelines del driver (warm)..."
                $txtLog.AppendText("[$(Get-Date -Format 'HH:mm:ss')] Shaders listos. Iniciando warm de pipelines...`r`n")
                $script:preloadPhase = 2
                $psi = New-Object System.Diagnostics.ProcessStartInfo
                $psi.FileName = "powershell.exe"
                $psi.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"C:\Users\Mauricio\Desktop\LEONIDA\warm_fox.ps1`""
                $psi.UseShellExecute = $false
                $psi.CreateNoWindow = $false
                $script:preloadProc = [System.Diagnostics.Process]::Start($psi)
            }
        } elseif ($script:preloadPhase -eq 2) {
            if ($progBar.Value -lt 95) {
                $progBar.Value = [math]::Min(95, $progBar.Value + 1)
                $lblProgPct.Text = "$($progBar.Value)%"
            }
            if ($script:preloadProc.HasExited) {
                $progBar.Value = 100
                $lblProgPct.Text = "100%"
                $lblProgStatus.Text = "Precarga completa. Listo para lanzar."
                $txtLog.AppendText("[$(Get-Date -Format 'HH:mm:ss')] Precarga finalizada.`r`n")
                $script:preloadPhase = 0
                $script:preloadProc = $null
                $btnPreload.Enabled = $true
                $btnLaunch.Enabled = $true
            }
        }
    }

    # 2. Métricas de Debug (solo si la pestaña Debug está activa o visible)
    if ($tabs.SelectedTab -eq $tabDebug) {
        $fps = 0.0; $ms = 0.0; $draws = 0
        if (Test-Path $TeleFile) {
            try {
                $t = Get-Content $TeleFile -Raw | ConvertFrom-Json
                $fps = [double]$t.fps
                $ms  = [double]$t.ms
                $draws = [int]$t.draws
                if ($draws -gt 1000 -and -not $script:inWorldReset) {
                    $script:fpsSamples.Clear()
                    $script:inWorldReset = $true
                }
                if ($fps -gt 0.1) {
                    $script:fpsSamples.Add($fps)
                    if ($script:fpsSamples.Count -gt 1000) { $script:fpsSamples.RemoveAt(0) }
                }
            } catch {}
        }

        $avg = 0.0; $p1 = 0.0; $p01 = 0.0
        if ($script:fpsSamples.Count -gt 0) {
            $sorted = $script:fpsSamples.ToArray()
            [Array]::Sort($sorted)
            $sum = 0.0; foreach ($v in $sorted) { $sum += $v }
            $avg = $sum / $sorted.Length
            $i1  = [math]::Max(0, [int][math]::Floor($sorted.Length * 0.01))
            $i01 = [math]::Max(0, [int][math]::Floor($sorted.Length * 0.001))
            $p1  = $sorted[$i1]
            $p01 = $sorted[$i01]
        }

        # CPU y RAM
        $cpuPct = 0
        try { $cpuPct = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime } catch {}
        $os = Get-CimInstance Win32_OperatingSystem
        $ramUsedGB = [math]::Round(($os.TotalVisibleMemorySize - $os.FreePhysicalMemory) / 1MB, 1)
        $ramTotGB  = [math]::Round($os.TotalVisibleMemorySize / 1MB, 1)

        # VRAM via nvidia-smi
        $vramStr = "N/D"
        try {
            $nv = & nvidia-smi --query-gpu=memory.used,memory.total --format=csv,noheader,nounits 2>$null
            if ($nv) {
                $parts = $nv.Trim().Split(",")
                $vramStr = "{0} / {1} MB" -f $parts[0].Trim(), $parts[1].Trim()
            }
        } catch {}

        $lblMetrics.Text = (
            "FPS Actual : {0,6:N1} fps    Frame Time : {1,6:N1} ms`r`n" +
            "FPS AVG    : {2,6:N1} fps    Draws/frame: {3,6:N0}`r`n" +
            "FPS 1% Low : {4,6:N1} fps    FPS 0.1%   : {5,6:N1} fps`r`n" +
            "--------------------------------------------------`r`n" +
            "CPU Uso    : {6,5}%`r`n" +
            "RAM Uso    : {7,5:N1} / {8:N1} GB`r`n" +
            "VRAM Uso   : {9}"
        ) -f $fps, $ms, $avg, $draws, $p1, $p01, $cpuPct, $ramUsedGB, $ramTotGB, $vramStr
    }
})
$timer.Start()

[void]$form.ShowDialog()
$timer.Stop()
