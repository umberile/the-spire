# TEMPORARY, with .github/workflows/hunt.yml. Starts the finished game over and over on Windows,
# goes in, turns round, and asks for a picture, as tools/windows_hands.ps1 does. Twice that never
# came. Says how long the first picture took the driver, and who was busy if it was never done.
param([Parameter(Mandatory)][string]$Exe, [string]$Warp = "", [int]$Tries = 8, [string]$What = "", [switch]$Trap, [string]$Only = "", [string]$Count = "")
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
# Who is busy, for a game that is stuck.
@'
.sympath srv*D:\symbols*https://msdl.microsoft.com/download/symbols
.reload /f d3d10warp.dll
!runaway
~*kn 12
lmvm d3d10warp
q
'@ | Set-Content "$tmp\who.txt"
# Every block of memory on a page of its own, and the first misuse of any caught in the act.
@'
.sympath srv*D:\symbols*https://msdl.microsoft.com/download/symbols
sxn eh
sxe -c ".echo CAUGHT; .exr -1; r; ub @rip L6; u @rip L3; .echo MEMORY; !heap -p -a @$exr_param1; .echo STACK; kn 30; .echo DRIVER; lmvm d3d10warp; q" av
bu d3d10warp!ShaderJIT::ReadPointerOperand+0x18d ".if (@rcx > @$t0) { r $t0 = @rcx; .printf \"NUMBERED %d\\n\", @rcx }; gc"
g
.echo ENDED
q
'@ | Set-Content "$tmp\trap.txt"
if ($Count) {
    Get-Content "$tmp\trap.txt" | Where-Object { $_ -notmatch '^sxe' } | Set-Content "$tmp\count.txt"
    foreach ($f in $Count -split ';') {
        $env:SPIRE_WORLD = (Resolve-Path "tools\hunt_wgsl\$f.wgsl").Path
        $data = Join-Path $tmp "count$f"; New-Item -ItemType Directory -Force $data | Out-Null
        '{"display":"Windowed","quality":0}' | Set-Content -Encoding ascii (Join-Path $data 'settings.json')
        $env:SPIRE_DATA = $data; $log = Join-Path $data 'logs\spire.log'; $t = Get-Date
        $p = Start-Process $cdb -PassThru -NoNewWindow -RedirectStandardOutput "$tmp\out.txt" -RedirectStandardError "$tmp\err.txt" -ArgumentList "-cf `"$tmp\count.txt`" `"$Exe`""
        $null = $p.Handle
        while (-not $p.HasExited -and ((Get-Date) - $t).TotalSeconds -lt 200 -and -not ((Test-Path $log) -and (Get-Content -Raw $log) -match 'the card had drawn it')) { Start-Sleep 1 }
        Start-Sleep 5
        $drawn = (Test-Path $log) -and (Get-Content -Raw $log) -match 'the card had drawn it'
        if (-not $p.HasExited) { Get-Process | Where-Object { $_.Path -eq $Exe } | Stop-Process -Force; Start-Sleep 3; if (-not $p.HasExited) { $p.Kill() } }
        $all = @(Get-Content "$tmp\out.txt" | Select-String '^(?:0:\d+> )?NUMBERED (\d+)' | ForEach-Object { [int]$_.Matches[0].Groups[1].Value })
        "COUNT ${f}: highest $(($all | Measure-Object -Maximum).Maximum), of $($all.Count) lines, first picture drawn=$drawn, $([int]((Get-Date) - $t).TotalSeconds) s, ready $(((Get-Content $log) -match 'drawing ready') -replace '.*ready in ')"
    }
    exit 0
}
if ($Trap) {
    $k = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\$(Split-Path $Exe -Leaf)"
    New-Item -Force $k | Out-Null
    Set-ItemProperty $k GlobalFlag 0x02000000 -Type DWord
    Set-ItemProperty $k PageHeapFlags 3 -Type DWord
    $caught = 0
    $each = if ($Only) { $Only -split ';' } else { @('') * $Tries }
    $Tries = $each.Count
    for ($n = 1; $n -le $Tries; $n++) {
        if ($Only) { $env:SPIRE_WORLD = (Resolve-Path "tools\hunt_wgsl\$($each[$n - 1]).wgsl").Path }
        $data = Join-Path $tmp "trap$n"; New-Item -ItemType Directory -Force $data | Out-Null
        '{"display":"Windowed","quality":0}' | Set-Content -Encoding ascii (Join-Path $data 'settings.json')
        $env:SPIRE_DATA = $data; $log = Join-Path $data 'logs\spire.log'; $t = Get-Date
        $p = Start-Process $cdb -PassThru -NoNewWindow -RedirectStandardOutput "$tmp\out.txt" -RedirectStandardError "$tmp\err.txt" -ArgumentList "-cf `"$tmp\trap.txt`" `"$Exe`""
        $null = $p.Handle
        while (-not $p.HasExited -and ((Get-Date) - $t).TotalSeconds -lt 420 -and -not ((Test-Path $log) -and (Get-Content -Raw $log) -match 'the card had drawn it')) { Start-Sleep 1 }
        Start-Sleep 5
        $drawn = (Test-Path $log) -and (Get-Content -Raw $log) -match 'the card had drawn it'
        if (-not $p.HasExited) { Get-Process | Where-Object { $_.Path -eq $Exe } | Stop-Process -Force; Start-Sleep 3; if (-not $p.HasExited) { $p.Kill() } }
        $said = Get-Content "$tmp\out.txt"
        "highest number the driver gave: $(@($said -match 'NUMBERED')[-1])"
        $hit = [bool]($said -match '^CAUGHT'); if ($hit) { $caught++ }
        "try ${n}: $($each[$n - 1]) caught=$hit, first picture drawn=$drawn, $([int]((Get-Date) - $t).TotalSeconds) s"
        if (-not $Only -and ($n -eq 1 -or ($hit -and $caught -le 2))) { $said | Where-Object { $_ -notmatch '^ModLoad|^\s*$|NatVis' } | Select-Object -Last 90 }
        if (Test-Path $log) { Get-Content $log | Select-Object -Last 6 }
    }
    "RESULT: ${What} under the trap: $caught of $Tries caught"
    exit 0
}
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
        foreach ($k in 1, 2, 3) {
            & $cdb -pv -p $game.Id -cf "$tmp\who.txt" 2>&1 | Where-Object { $_ -notmatch '^ModLoad|^\s*$|NatVis|Repositor|WARNING: White' } | Select-Object -Last 330 | ForEach-Object { "$_" }
            Start-Sleep 4; $game.Refresh(); "--- processor $([int]$game.TotalProcessorTime.TotalSeconds) s"
        }
    }
    if ($end -ne 'fine') { & $read }
    if (-not $game.HasExited) { $game.Kill(); $game.WaitForExit() }
}
"RESULT: ${What}: $bad of $Tries went wrong"
