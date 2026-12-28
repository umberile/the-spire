# TEMPORARY, with .github/workflows/hunt.yml. Starts the finished game over and over on Windows,
# goes in, turns round, and asks for a picture, as tools/windows_hands.ps1 does. Twice that never
# came. Says how long the first picture took the driver, and who was busy if it was never done.
param([Parameter(Mandatory)][string]$Exe, [string]$Warp = "", [int]$Tries = 8, [string]$What = "")
$ErrorActionPreference = 'Stop'
$here = Get-Content -Raw (Join-Path $PSScriptRoot 'windows_hands.ps1')
Add-Type -TypeDefinition ([regex]::Match($here, "(?s)@'\r?\n(.*?)\r?\n'@").Groups[1].Value)
$tmp = Join-Path $env:RUNNER_TEMP 'hunt'; New-Item -ItemType Directory -Force $tmp | Out-Null
$cdb = "${env:ProgramFiles(x86)}\Windows Kits\10\Debuggers\x64\cdb.exe"
"cpu: $((Get-CimInstance Win32_Processor | Select-Object -First 1).Name), debugger: $(Test-Path $cdb)"
$Exe = (Resolve-Path $Exe).Path
if ($Warp) {
    Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.warp/$Warp/microsoft.direct3d.warp.$Warp.nupkg" -OutFile "$tmp\warp.zip"
    if ((Get-FileHash "$tmp\warp.zip" -Algorithm SHA256).Hash -ne '700769c2beeea43561f0a0e4337532fbd712be37db8a005ab72f17823f34f3f5') { throw 'not the driver that was asked for' }
    Expand-Archive "$tmp\warp.zip" "$tmp\warp" -Force
    Copy-Item "$tmp\warp\build\native\bin\x64\d3d10warp.dll" (Split-Path $Exe)
}
$env:SPIRE_NO_BOX = '1'
function Tap([int]$scan) { [Hands]::Key($scan, $false); Start-Sleep -Milliseconds 150; [Hands]::Key($scan, $true); Start-Sleep -Milliseconds 700 }
$bad = 0
for ($n = 1; $n -le $Tries; $n++) {
    $data = Join-Path $tmp "data$n"; New-Item -ItemType Directory -Force $data | Out-Null
    '{"display":"Windowed","quality":0}' | Set-Content -Encoding ascii (Join-Path $data 'settings.json')
    $env:SPIRE_DATA = $data
    $log = Join-Path $data 'logs\spire.log'
    $read = { if (Test-Path $log) { Get-Content -Raw $log } else { '' } }
    $game = Start-Process -FilePath $Exe -PassThru; $null = $game.Handle
    $t = Get-Date
    while (-not $game.HasExited -and (& $read) -notmatch 'first picture' -and ((Get-Date) - $t).TotalSeconds -lt 100) { Start-Sleep -Milliseconds 200 }
    $end = 'fine'
    if (-not $game.HasExited) {
        Start-Sleep 2
        $game.Refresh(); [Hands]::SetForegroundWindow($game.MainWindowHandle) | Out-Null
        Tap 0x1C; Start-Sleep 4; Tap 0x3E
        [Hands]::Key(0x11, $false); Start-Sleep 3; [Hands]::Key(0x11, $true)
        for ($i = 0; $i -lt 10; $i++) { [Hands]::Move(20, 0); Start-Sleep -Milliseconds 30 }
        Start-Sleep 1; Tap 0x58
        $t = Get-Date
        $done = { ((& $read) -match 'the card had drawn it') -and (Get-ChildItem (Join-Path $data 'pictures\*.png') -ErrorAction SilentlyContinue | Where-Object Length -gt 0) }
        while (-not $game.HasExited -and -not (& $done) -and ((Get-Date) - $t).TotalSeconds -lt 110) { Start-Sleep -Milliseconds 300 }
        if (-not $game.HasExited -and -not (& $done)) { $end = 'HUNG' }
    }
    if ($game.HasExited) { $end = "CLOSED with $($game.ExitCode)" }
    $say = [regex]::Matches((& $read), '(first picture|the card had drawn it) after ([\d.]+)') | ForEach-Object { $_.Groups[2].Value }
    $dll = if (-not $game.HasExited) { ($game.Modules | Where-Object ModuleName -eq 'd3d10warp.dll').FileVersionInfo.FileVersion }
    "try ${n}: $end; handed over and drawn at: $($say -join ', ') s; processor $([int]$game.TotalProcessorTime.TotalSeconds) s; driver $dll"
    if ($end -ne 'fine') { $bad++ }
    if ($end -eq 'HUNG') {
        foreach ($k in 1, 2) {
            & $cdb -pv -p $game.Id -c ".sympath srv*D:\symbols*https://msdl.microsoft.com/download/symbols; !runaway; ~*kc 14; q" 2>&1 | Where-Object { $_ -notmatch '^ModLoad|^\s*$|^\*' } | Select-Object -Last 260 | ForEach-Object { "$_" }
            Start-Sleep 5; $game.Refresh(); "--- processor $([int]$game.TotalProcessorTime.TotalSeconds) s"
        }
    }
    if ($end -ne 'fine') { & $read }
    if (-not $game.HasExited) { $game.Kill(); $game.WaitForExit() }
}
"RESULT: ${What}: $bad of $Tries went wrong"
