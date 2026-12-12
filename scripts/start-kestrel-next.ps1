# Kestrel-Next Portable Launcher
# Extracts and runs completely self-contained from its own directory (cache\, data\, logs\, mods\).

[CmdletBinding()]
param(
    [string]$GameDir = '',
    [string]$TitleExe = '',
    [ValidateSet('series-s', 'series-x')]
    [string]$Console = 'series-x',
    [switch]$SeriesS,
    [switch]$SeriesX,
    [switch]$DryRun,
    [switch]$Doctor,
    [switch]$NoRecomp,
    [switch]$GpuDebug,
    [switch]$Gamepad,
    [switch]$Vr,
    [ValidateSet('', 'immersive', 'screen')]
    [string]$VrMode = '',
    [ValidateSet('', 'depth', 'hybrid', 'alternate', 'pairs')]
    [string]$VrStereo = '',
    [string]$Resolution = '3840x2160',
    [ValidateSet('windowed', 'borderless', 'fullscreen')]
    [string]$DisplayMode = 'borderless',
    [string]$Language = 'en',
    [string]$Cores = 'fast',
    [string]$FramePriority = 'highest',
    [string]$PipelineHold = 'drawn',
    [string]$PipelineWaitMs = '',
    [string]$PreloadThreads = '12',
    [string]$DStorageWorkers = '8',
    [string]$DStorageStagingMb = '64',
    [string]$DStorageCacheGb = '24',
    [ValidateSet('auto', 'mnk', 'pad')]
    [string]$Controls = 'mnk',
    [ValidateSet('auto', 'playstation', 'keys', 'xbox')]
    [string]$Prompts = 'auto',
    [ValidateSet('auto', 'on', 'off')]
    [string]$Rt = 'auto',
    [string]$FsrVersion = '',
    [string]$FsrFgVersion = '',
    [string]$MouseSens = '',
    [switch]$ProfileCpu,
    [switch]$ProfileGpu,
    [ValidateSet('', '0', '1')]
    [string]$FastList = '',
    [ValidateSet('', '0', '1')]
    [string]$BarrierCoalesce = '',
    [ValidateSet('', '0', '1')]
    [string]$ShaderPack = '',
    [string]$LogFilter = 'info',
    [ValidateSet('', '0', '1')]
    [string]$FsrFgProxy = '',
    [ValidateSet('', '0', '1')]
    [string]$EvenPacing = '',
    [ValidateSet('', '0', '1', 'auto')]
    [string]$NoTearing = '',
    [ValidateSet('', '2', '3', '4', 'auto')]
    [string]$SwapBuffers = '',
    [ValidateSet('', 'legacy', 'adaptive')]
    [string]$PresentWaitMode = '',
    [ValidateSet('', 'K', 'M')]
    [string]$DlssPreset = '',
    [ValidateSet('auto', '0', '1')]
    [string]$CompactMemory = 'auto',
    [switch]$PacingTrace,
    [switch]$UploadGrace
)

$ErrorActionPreference = 'Stop'

# English on a fresh install. Pass the initial language as a CLI argument,
# not an environment lock: a saved F10 choice remains editable and wins.
if (-not $PSBoundParameters.ContainsKey('Language')) {
    if ($env:KN_LANGUAGE) { $Language = $env:KN_LANGUAGE }
    elseif ($env:LARP_LANGUAGE) { $Language = $env:LARP_LANGUAGE }
}

if ($SeriesS -and $SeriesX) {
    throw 'Cannot specify both -SeriesS and -SeriesX.'
}
$effectiveConsole = if ($SeriesX) { 'series-x' } elseif ($SeriesS) { 'series-s' } else { $Console }
$recompValue = if ($NoRecomp) { '0' } else { '1' }

$RuntimeRoot = $PSScriptRoot
if ((Split-Path -Leaf $RuntimeRoot) -ieq 'scripts' -and -not (Test-Path -LiteralPath (Join-Path $RuntimeRoot 'bin\kestrel-next.exe'))) {
    $ParentRoot = Split-Path -Parent $RuntimeRoot
    if (Test-Path -LiteralPath (Join-Path $ParentRoot 'bin\kestrel-next.exe')) {
        $RuntimeRoot = $ParentRoot
    }
}

$BinDir           = Join-Path $RuntimeRoot 'bin'
$ExePath          = Join-Path $BinDir 'kestrel-next.exe'
$UpdateExe        = Join-Path $BinDir 'kestrel-next.update.exe'
$ShaderReplaceDir = Join-Path $BinDir 'shader-replace'
$FsrDir           = Join-Path $BinDir 'fsr'
$DlssDir          = Join-Path $BinDir 'dlss'
$XessDir          = Join-Path $BinDir 'xess'
$CacheDir         = Join-Path $RuntimeRoot 'cache'
$TempDir          = Join-Path $CacheDir 'temp'
$DataDir          = Join-Path $RuntimeRoot 'data'
$LogsDir          = Join-Path $RuntimeRoot 'logs'
$ModsDir          = Join-Path $RuntimeRoot 'mods'
$ControlsIni      = Join-Path $RuntimeRoot 'controls.ini'
$GameDirFile      = Join-Path $RuntimeRoot 'game_dir.txt'

if (-not $Doctor) {
    foreach ($dir in $CacheDir, $TempDir, $DataDir, $LogsDir, $ModsDir) {
        New-Item -ItemType Directory -Path $dir -Force | Out-Null
    }
}

if ((Test-Path -LiteralPath $UpdateExe) -and -not (Get-Process -Name 'kestrel-next' -ErrorAction SilentlyContinue) -and -not $Doctor) {
    Move-Item -Force -LiteralPath $UpdateExe -Destination $ExePath
} elseif ($Doctor -and (Test-Path -LiteralPath $UpdateExe)) {
    $ExePath = $UpdateExe
}

if (-not (Test-Path -LiteralPath $ExePath)) {
    Write-Host "Missing runtime executable: $ExePath" -ForegroundColor Red
    exit 1
}

# Resolve game directory: parameter -> env -> game_dir.txt -> GUI folder picker
if (-not $GameDir -and $env:KN_GAME_DIR) {
    $GameDir = $env:KN_GAME_DIR
}
if (-not $GameDir -and (Test-Path -LiteralPath $GameDirFile)) {
    $GameDir = (Get-Content -LiteralPath $GameDirFile -Raw -Encoding UTF8).Trim()
}

if ($Doctor) {
    $env:KN_CACHE_DIR      = $CacheDir
    $env:KN_DATA_DIR       = $DataDir
    $env:KN_SHADER_REPLACE = $ShaderReplaceDir
    if ($GameDir)                       { $env:KN_GAME_DIR  = $GameDir }
    if (Test-Path -LiteralPath $FsrDir)  { $env:KN_FSR_PATH  = $FsrDir }
    if (Test-Path -LiteralPath $DlssDir) { $env:KN_DLSS_PATH = $DlssDir }
    if (Test-Path -LiteralPath $XessDir) { $env:KN_XESS_PATH = $XessDir }

    $docArgs = [System.Collections.Generic.List[string]]::new()
    if ($Language) {
        $docArgs.Add('--lang')
        $docArgs.Add($Language)
    }
    $docArgs.Add('doctor')
    if ($GameDir) {
        $docArgs.Add($GameDir)
    }
    $docArgs.Add('--console')
    $docArgs.Add($effectiveConsole)
    $ErrorActionPreference = 'Continue'
    & $ExePath @docArgs
    exit $LASTEXITCODE
}
if (-not $GameDir -or -not (Test-Path -LiteralPath $GameDir)) {
    Add-Type -AssemblyName System.Windows.Forms
    $dlg = New-Object System.Windows.Forms.FolderBrowserDialog
    $dlg.Description = 'Select your Xbox Series game folder (containing MicrosoftGame.Config or main .exe)'
    $dlg.ShowNewFolderButton = $false
    if ($dlg.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK -or -not $dlg.SelectedPath) {
        Write-Host 'No game directory selected. Exiting.' -ForegroundColor Yellow
        exit 1
    }
    $GameDir = $dlg.SelectedPath
    [System.IO.File]::WriteAllText($GameDirFile, $GameDir, [System.Text.UTF8Encoding]::new($false))
}

# Resolve target Scarlett executable and TitleId from MicrosoftGame.Config or largest PE in $GameDir
$DetectedTitleId = ''
$cfgPath = Join-Path $GameDir 'MicrosoftGame.Config'
if (Test-Path -LiteralPath $cfgPath) {
    try {
        [xml]$xml = Get-Content -LiteralPath $cfgPath -Raw -Encoding UTF8
        $tidNode = $xml.SelectSingleNode('//TitleId')
        if ($tidNode -and $tidNode.InnerText) {
            $DetectedTitleId = $tidNode.InnerText.Trim().ToUpperInvariant()
        }
        if (-not $TitleExe) {
            $node = $xml.SelectNodes('//Executable') | Where-Object {
                $_.TargetDeviceFamily -eq 'Scarlett' -and $_.IsDevOnly -ne 'true' -and $_.Name
            } | Select-Object -First 1
            if ($node) {
                $candidate = Join-Path $GameDir $node.Name
                if (Test-Path -LiteralPath $candidate) {
                    $TitleExe = $candidate
                }
            }
        }
    } catch {}
}
if (-not $TitleExe) {
    $largest = Get-ChildItem -LiteralPath $GameDir -Filter '*.exe' -File -ErrorAction SilentlyContinue |
        Sort-Object Length -Descending | Select-Object -First 1
    if ($largest) {
        $TitleExe = $largest.FullName
    }
}

if (-not $TitleExe -or -not (Test-Path -LiteralPath $TitleExe)) {
    Write-Host "Could not locate a target executable inside: $GameDir" -ForegroundColor Red
    exit 1
}

# Detect discrete GPU vendor and true 64-bit physical VRAM (Win32_VideoController.AdapterRAM caps at 4 GiB)
$GpuVendor = 'unknown'
$MaxVramMb = 0
try {
    $gpus = @(Get-CimInstance -ClassName Win32_VideoController -ErrorAction SilentlyContinue)
    if ($gpus | Where-Object { $_.PNPDeviceID -match 'VEN_10DE' -or $_.AdapterCompatibility -match 'NVIDIA' }) {
        $GpuVendor = 'nvidia'
    } elseif ($gpus | Where-Object { $_.PNPDeviceID -match 'VEN_1002' -or $_.AdapterCompatibility -match 'AMD|Advanced Micro Devices' }) {
        $GpuVendor = 'amd'
    } elseif ($gpus | Where-Object { $_.PNPDeviceID -match 'VEN_8086' }) {
        $GpuVendor = 'intel'
    }
    $dispKeys = Get-ChildItem -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}' -ErrorAction SilentlyContinue |
        Where-Object { $_.PSChildName -match '^\d{4}$' }
    foreach ($dk in $dispKeys) {
        $props = Get-ItemProperty -LiteralPath $dk.PSPath -Name 'HardwareInformation.qwMemorySize' -ErrorAction SilentlyContinue
        if ($null -ne $props) {
            $qw = $props.'HardwareInformation.qwMemorySize'
            $bytes = 0L
            if ($qw -is [byte[]] -and $qw.Length -ge 8) {
                $bytes = [BitConverter]::ToInt64($qw, 0)
            } elseif ($null -ne $qw) {
                $bytes = [int64]$qw
            }
            $mb = [int]($bytes / 1MB)
            if ($mb -gt $MaxVramMb) { $MaxVramMb = $mb }
        }
    }
} catch {}

$IsLowVramGpu = ($MaxVramMb -gt 0 -and $MaxVramMb -le 9200)
if ($IsLowVramGpu) {
    if ($effectiveConsole -eq 'series-x' -and $env:KN_FORCE_SERIES_X -ne '1') {
        Write-Host "  [8GB VRAM Guard] Detected $MaxVramMb MB GPU: auto-switching from Series X to Series S profile to prevent VRAM overflow." -ForegroundColor Yellow
        $effectiveConsole = 'series-s'
    } else {
        Write-Host "  [8GB VRAM Guard] Detected $MaxVramMb MB GPU: dynamic VRAM watermark governor + auto stream-pool cap active." -ForegroundColor Green
    }
}

# Auto-apply NVIDIA 2048 MiB driver shader heap once (prevents 0x887A0005 Device Lost on 60k+ pipelines)
if ($GpuVendor -eq 'nvidia' -and -not $DryRun) {
    $NvMarker = Join-Path $DataDir '.nv-shader-heap-2048'
    if (-not (Test-Path -LiteralPath $NvMarker)) {
        try {
            $nvOut = & $ExePath nv-profile --mb 2048 2>&1
            if ($LASTEXITCODE -eq 0) {
                [System.IO.File]::WriteAllText($NvMarker, '2048', [System.Text.UTF8Encoding]::new($false))
                Write-Host '  [NVIDIA] Configured 2048 MiB driver shader heap (prevents 0x887A0005 crashes).' -ForegroundColor Green
            }
        } catch {}
    }
}

# Seed editable F10 settings for this GPU and console profile on first launch.
if ($DetectedTitleId) {
    $TitleDataDir = Join-Path $DataDir $DetectedTitleId
    New-Item -ItemType Directory -Path $TitleDataDir -Force | Out-Null
    $SettingsIni = Join-Path $TitleDataDir 'settings.ini'
    $defaultRt = if ($Rt -ne 'auto') { $Rt } elseif ($effectiveConsole -eq 'series-x') { 'on' } else { 'off' }
    if (-not (Test-Path -LiteralPath $SettingsIni)) {
        $seedRes = $Resolution
        if (-not $PSBoundParameters.ContainsKey('Resolution')) {
            try {
                if (-not ('KnNativeDisplay' -as [type])) {
                    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class KnNativeDisplay {
    [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr hWnd, IntPtr hDC);
    [DllImport("gdi32.dll")]  public static extern int GetDeviceCaps(IntPtr hdc, int nIndex);
}
'@ -ErrorAction SilentlyContinue
                }
                $hdc = [KnNativeDisplay]::GetDC([IntPtr]::Zero)
                if ($hdc -ne [IntPtr]::Zero) {
                    $pw = [KnNativeDisplay]::GetDeviceCaps($hdc, 118)
                    $ph = [KnNativeDisplay]::GetDeviceCaps($hdc, 117)
                    [void][KnNativeDisplay]::ReleaseDC([IntPtr]::Zero, $hdc)
                    $exact = "${pw}x${ph}"
                    if ($exact -in @('3840x2160', '2560x1440', '1920x1080', '1664x936', '1280x720')) {
                        $seedRes = $exact
                    } elseif ($ph -ge 2000) {
                        $seedRes = '3840x2160'
                    } elseif ($ph -ge 1350) {
                        $seedRes = '2560x1440'
                    } elseif ($ph -ge 1000) {
                        $seedRes = '1920x1080'
                    }
                }
            } catch {}
        }
        $hasDlssDll   = Test-Path -LiteralPath (Join-Path $DlssDir 'nvngx_dlss.dll')
        $hasDlssFgDll = Test-Path -LiteralPath (Join-Path $DlssDir 'nvngx_dlssg.dll')
        $upMode       = 'quality'
        if ($GpuVendor -eq 'nvidia' -and $hasDlssDll) {
            $fgGen  = if ($hasDlssFgDll) { 'frame_generator = dlss' } else { 'frame_generator = default' }
            $seedIni = @(
                '[picture]',
                "resolution = $seedRes",
                'frame_rate = uncap',
                'borderless = on',
                'upscaler = dlss',
                "upscaler_mode = $upMode",
                'upscaler_sharpening = 0.2',
                'frame_generation = off',
                $fgGen,
                "ray_tracing = $defaultRt",
                'reflex = on',
                'texture_detail = auto',
                'stream_budget = auto',
                'motion_blur = off',
                'darner_mouse = on',
                ''
            ) -join "`n"
        } else {
            $seedIni = @(
                '[picture]',
                "resolution = $seedRes",
                'frame_rate = uncap',
                'borderless = on',
                'upscaler = fsr',
                "upscaler_mode = $upMode",
                'upscaler_sharpening = 0.2',
                'frame_generation = off',
                'frame_generator = fsr',
                "ray_tracing = $defaultRt",
                'texture_detail = auto',
                'stream_budget = auto',
                'motion_blur = off',
                'darner_mouse = on',
                ''
            ) -join "`n"
        }
        [System.IO.File]::WriteAllText($SettingsIni, $seedIni, [System.Text.UTF8Encoding]::new($false))
    }
}

Get-ChildItem Env:KN_*, Env:LARP_LANGUAGE, Env:DARNER_*, Env:VICTORY_*, Env:KESTREL_* -ErrorAction SilentlyContinue |
    Where-Object { $_.Name -notmatch '^KN_AMBIENT(?:_|$)' } | ForEach-Object {
        Remove-Item -LiteralPath ("Env:" + $_.Name) -ErrorAction SilentlyContinue
    }

$effectiveControls = if (($Gamepad -or $Vr) -and -not $PSBoundParameters.ContainsKey('Controls')) { 'auto' } else { $Controls }
$effectivePrompts  = if (($Gamepad -or $Vr) -and -not $PSBoundParameters.ContainsKey('Prompts'))  { 'auto' } else { $Prompts }

$envVars = [ordered]@{
    KN_GAME_DIR            = $GameDir
    KN_CACHE_DIR           = $CacheDir
    KN_DATA_DIR            = $DataDir
    KN_SHADER_REPLACE      = $ShaderReplaceDir
    KN_DISPLAY_MODE        = $DisplayMode
    KN_PIPELINE_HOLD       = $PipelineHold
    KN_PRELOAD_THREADS     = $PreloadThreads
    KN_DSTORAGE_WORKERS    = $DStorageWorkers
    KN_DSTORAGE_STAGING_MB = $DStorageStagingMb
    KN_DSTORAGE_CACHE_GB   = $DStorageCacheGb
    KN_CORES               = $Cores
    KN_FRAME_PRIORITY      = $FramePriority
    KN_RECOMP              = $recompValue
    KN_CONTROLS            = $effectiveControls
    KN_PROMPTS             = $effectivePrompts
    KN_LOG                 = $LogFilter
}
if ($FsrVersion)                         { $envVars['KN_FSR_VERSION']      = $FsrVersion }
if ($FsrFgVersion)                       { $envVars['KN_FSR_FG_VERSION']   = $FsrFgVersion }
# Explicit overrides only: keep default launches independent of inherited KN_* settings.
if ($FsrFgProxy -ne '')                  { $envVars['KN_FSR_FG_PROXY']     = $FsrFgProxy }
if ($EvenPacing -ne '')                  { $envVars['KN_EVEN_PACING']      = $EvenPacing }
if ($NoTearing -ne '')                   { $envVars['KN_NO_TEARING']       = $NoTearing }
if ($SwapBuffers -ne '')                 { $envVars['KN_SWAP_BUFFERS']     = $SwapBuffers }
if ($PresentWaitMode)                    { $envVars['KN_PRESENT_WAIT_MODE'] = $PresentWaitMode }
if ($DlssPreset)                         { $envVars['KN_DLSS_PRESET']       = $DlssPreset }
if ($PacingTrace)                        { $envVars['KN_PACING_TRACE']      = '1' }
if ($UploadGrace)                        { $envVars['KN_UPLOAD_GRACE']      = '1' }
if ($CompactMemory -ne 'auto')           { $envVars['KN_COMPACT_MEMORY']    = $CompactMemory }
if ($CompactMemory -eq '1')              { $envVars['KN_LOW_RAM']           = '1' }
if ($PipelineWaitMs)                     { $envVars['KN_PIPELINE_WAIT_MS'] = $PipelineWaitMs }
if ($Rt -eq 'on')                        { $envVars['KN_RT']               = '1' }
elseif ($Rt -eq 'off')                   { $envVars['KN_RT']               = '0' }
if ($GpuDebug)                           { $envVars['KN_D3D12_DRED']       = '1' }
if (Test-Path -LiteralPath $FsrDir)      { $envVars['KN_FSR_PATH']         = $FsrDir }
if (Test-Path -LiteralPath $DlssDir)     { $envVars['KN_DLSS_PATH']        = $DlssDir }
if (Test-Path -LiteralPath $XessDir)     { $envVars['KN_XESS_PATH']        = $XessDir }
if (Test-Path -LiteralPath $ControlsIni) { $envVars['KN_CONTROLS_INI']     = $ControlsIni }
if ($MouseSens)                          { $envVars['KN_MOUSE_SENS']       = $MouseSens }
if ($PSBoundParameters.ContainsKey('Resolution') -and $Resolution) {
    $envVars['KN_RESOLUTION'] = $Resolution
}
if ($Vr) {
    $envVars['KN_VR'] = '1'
    $OpenXrLoader = Join-Path $BinDir 'openxr_loader.dll'
    if (-not (Test-Path -LiteralPath $OpenXrLoader)) {
        Write-Host "  [VR] Note: $OpenXrLoader was not found; place openxr_loader.dll in bin\ for OpenXR headset output." -ForegroundColor Yellow
    }
}
if ($VrMode)                             { $envVars['KN_VR_MODE']          = $VrMode }
if ($VrStereo)                           { $envVars['KN_VR_STEREO']        = $VrStereo }
if ($ProfileCpu) {
    $envVars['KN_THREAD_CPU']    = '1'
    $envVars['KN_THREAD_SAMPLE'] = '1'
}
if ($ProfileGpu) {
    $envVars['KN_CARD_TIMES'] = '1'
}
if ($FastList -ne '')                    { $envVars['KN_FAST_LIST']            = $FastList }
if ($BarrierCoalesce -ne '')             { $envVars['KN_OPT_BARRIER_COALESCE'] = $BarrierCoalesce }
if ($ShaderPack -ne '')                  { $envVars['KN_OPT_SHADER_PACK']      = $ShaderPack }

foreach ($k in $envVars.Keys) {
    Set-Item -LiteralPath ("Env:" + $k) -Value $envVars[$k]
}
$env:TEMP = $TempDir
$env:TMP  = $TempDir

$cliArgs = [System.Collections.Generic.List[string]]::new()
if ($Language) {
    $cliArgs.Add('--lang')
    $cliArgs.Add($Language)
}
$cliArgs.Add('run')
if ($Vr) {
    $cliArgs.Add('--vr')
}
$cliArgs.Add($TitleExe)
$cliArgs.Add('--console')
$cliArgs.Add($effectiveConsole)
if (-not $DryRun) {
    $cliArgs.Add('--execute')
}

$stamp = (Get-Date).ToString('yyyyMMdd-HHmmss')
if ($DryRun) {
    $dryLog = Join-Path $LogsDir "dryrun-$stamp.log"
    $ErrorActionPreference = 'Continue'
    & $ExePath @cliArgs 2>&1 | ForEach-Object { "$_" } | Tee-Object -FilePath $dryLog
    exit $LASTEXITCODE
}

$errLog = Join-Path $LogsDir "play-$stamp.log"
$outLog = Join-Path $LogsDir "stdout-$stamp.log"
$quotedArgs = ($cliArgs | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }) -join ' '

$vrTag   = if ($Vr) { ', VR=ON' } else { '' }
$profTag = if ($ProfileCpu) { ', PROFILE_CPU=ON' } else { '' }
$gpuTag  = if ($ProfileGpu) { ', PROFILE_GPU=ON' } else { '' }
$listTag = if ($FastList -ne '') { ", FAST_LIST=$FastList" } else { '' }
$barTag  = if ($BarrierCoalesce -ne '') { ", BARRIER_COALESCE=$BarrierCoalesce" } else { '' }
$shdTag  = if ($ShaderPack -ne '') { ", SHADER_PACK=$ShaderPack" } else { '' }
Write-Host ''
Write-Host "  Starting Kestrel-Next ($effectiveConsole, RECOMP=$recompValue$vrTag$profTag$gpuTag$listTag$barTag$shdTag)..." -ForegroundColor Cyan
Write-Host "  Hotkeys: F10 = Settings (Mouse/Keys) | F9 = Perf HUD | V / F7 = Camera & Cockpit | F8 = Veh Cam Center | F6 = Mouse Lock | [ / ] = Sens | Alt+Enter = Borderless"
if ($Vr) {
    Write-Host "  VR Keys: F11 = Recenter Headset View | Ctrl+F11 = Toggle Immersive 6DoF / 3D Cinema Screen | F10 = Live VR Settings" -ForegroundColor Green
}
Write-Host "  Log    : $errLog"
Write-Host ''

$proc = Start-Process -FilePath $ExePath -ArgumentList $quotedArgs `
    -WorkingDirectory $RuntimeRoot `
    -RedirectStandardOutput $outLog `
    -RedirectStandardError $errLog `
    -WindowStyle Normal -PassThru
$proc.WaitForExit()
exit $proc.ExitCode
