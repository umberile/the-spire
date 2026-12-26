# Plays the finished program on Windows with real key presses and mouse movement,
# and checks that it did what a player would expect.
# It waits for each thing to happen, up to a limit, because a machine without a graphics
# card may need a second or more for every picture, and the game slows its clock to match.
#   powershell -File tools/windows_hands.ps1 "path\to\The Spire.exe" out-folder
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Out)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Hands {
    [StructLayout(LayoutKind.Sequential)] struct Mouse { public int dx, dy; public uint data, flags, time; public IntPtr extra; }
    [StructLayout(LayoutKind.Sequential)] struct Keys { public ushort vk, scan; public uint flags, time; public IntPtr extra; }
    [StructLayout(LayoutKind.Explicit)] struct Both { [FieldOffset(0)] public Mouse m; [FieldOffset(0)] public Keys k; }
    [StructLayout(LayoutKind.Sequential)] struct Input { public uint type; public Both u; }
    [DllImport("user32.dll", SetLastError = true)] static extern uint SendInput(uint n, Input[] i, int size);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    static void Send(Input i) {
        if (SendInput(1, new[] { i }, Marshal.SizeOf(typeof(Input))) != 1) throw new Exception("SendInput refused: " + Marshal.GetLastWin32Error());
    }
    public static void Key(ushort scan, bool up) {
        var i = new Input { type = 1 };
        i.u.k = new Keys { scan = scan, flags = 8u | (up ? 2u : 0u) };
        Send(i);
    }
    public static void Move(int dx, int dy) {
        var i = new Input { type = 0 };
        i.u.m = new Mouse { dx = dx, dy = dy, flags = 1 };
        Send(i);
    }
}
'@
$data = Join-Path (Resolve-Path (New-Item -ItemType Directory -Force $Out)) 'data'
New-Item -ItemType Directory -Force $data | Out-Null
'{"display":"Windowed","quality":0}' | Set-Content -Encoding ascii (Join-Path $data 'settings.json')
$env:SPIRE_DATA = $data
$env:SPIRE_NO_BOX = '1'
$log = Join-Path $data 'logs\spire.log'
$beside = Split-Path -Parent (Resolve-Path $Exe)
$faults = @()

function Tap([int]$scan) { [Hands]::Key($scan, $false); Start-Sleep -Milliseconds 150; [Hands]::Key($scan, $true); Start-Sleep -Milliseconds 700 }
function Wait-For([scriptblock]$done, [int]$seconds) {
    $t = Get-Date
    while (((Get-Date) - $t).TotalSeconds -lt $seconds) { if (& $done) { return $true }; Start-Sleep -Milliseconds 100 }
    return $false
}
function In-Log([string]$what) { @(Select-String -Path $log -Pattern $what -SimpleMatch).Count }
function Since($t) { "{0:n1} s" -f ((Get-Date) - $t).TotalSeconds }
# F4 writes a report that says where the player stands and which way they look.
function Where-Am-I([string]$say) {
    $dir = Join-Path $data 'reports'
    $before = @(Get-ChildItem $dir -ErrorAction SilentlyContinue).Count
    Tap 0x3E
    if (-not (Wait-For { @(Get-ChildItem $dir -ErrorAction SilentlyContinue).Count -gt $before } 20)) { throw "F4 wrote no report ($say)" }
    Start-Sleep -Milliseconds 300
    $text = Get-Content -Raw (Get-ChildItem $dir | Sort-Object LastWriteTime, Name | Select-Object -Last 1).FullName
    if ($text -notmatch 'here:(\d+):(-?[\d.]+),(-?[\d.]+),(-?[\d.]+):(-?[\d.]+):(-?[\d.]+)') { throw "the report does not say where ($say)" }
    $p = [pscustomobject]@{ x = [double]$Matches[2]; y = [double]$Matches[3]; z = [double]$Matches[4]; yaw = [double]$Matches[5]; pitch = [double]$Matches[6] }
    Write-Host ("{0}: at {1:n2} {2:n2} {3:n2}, looking {4:n1} {5:n1}" -f $say, $p.x, $p.y, $p.z, $p.yaw, $p.pitch)
    return $p
}

$began = Get-Date
$game = Start-Process -FilePath $Exe -PassThru
$null = $game.Handle # so that the exit code can be read later
try {
    $up = Wait-For { $game.HasExited -or ((Test-Path $log) -and ((Get-Content -Raw $log) -match 'first picture')) } 60
    if ($game.HasExited) { throw "the game closed by itself while starting, with code $($game.ExitCode)" }
    if (-not $up) { throw 'no title after a minute' }
    Write-Host ("title after {0:n1} s" -f ((Get-Date) - $began).TotalSeconds)
    Start-Sleep 2
    $game.Refresh()
    if ([Hands]::GetForegroundWindow() -ne $game.MainWindowHandle) {
        Write-Host 'the window was not in front by itself; bringing it there'
        [Hands]::SetForegroundWindow($game.MainWindowHandle) | Out-Null
        Start-Sleep 1
    }
    Tap 0x1C # Return: Begin
    Start-Sleep 4
    $a = Where-Am-I 'arrived'
    $t = Get-Date
    [Hands]::Key(0x11, $false)
    try {
        do {
            Start-Sleep -Milliseconds 2000
            $b = Where-Am-I 'holding W'
            $went = [math]::Sqrt([math]::Pow($a.x - $b.x, 2) + [math]::Pow($a.z - $b.z, 2))
        } while ($went -lt 2 -and ((Get-Date) - $t).TotalSeconds -lt 60)
    } finally { [Hands]::Key(0x11, $true) }
    Write-Host ("walked {0:n2} m in {1}" -f $went, (Since $t))
    if ($went -lt 2) { $faults += "holding W for a minute moved the player only $went m" }
    Start-Sleep 1
    $b = Where-Am-I 'let go of W'
    for ($i = 0; $i -lt 10; $i++) { [Hands]::Move(20, 0); Start-Sleep -Milliseconds 30 }
    Start-Sleep -Milliseconds 500
    $c = Where-Am-I 'moved the mouse 200 to the right'
    $turn = (($b.yaw - $c.yaw + 540) % 360) - 180
    if ($turn -lt 5) { $faults += "moving the mouse right turned the view by $turn degrees" }
    $t = Get-Date
    Tap 0x58 # F12: a picture
    $saved = Wait-For { Get-ChildItem (Join-Path $data 'pictures\*.png') -ErrorAction SilentlyContinue | Where-Object Length -gt 0 } 60
    if ($saved) { Write-Host "F12 saved a picture in $(Since $t)" } else { $faults += 'F12 saved no picture in a minute' }
    foreach ($to in 'Borderless', 'Windowed') { # F11 there and back
        $t = Get-Date
        $n = In-Log "display: $to"
        Tap 0x57
        if (Wait-For { (In-Log "display: $to") -gt $n } 30) { Write-Host "F11 to $to in $(Since $t)" } else { $faults += "F11 did not change to $to" }
        Start-Sleep 2
    }
    Tap 0x01 # Escape: pause
    Tap 0x3F # F5 does nothing here; the menu must not mind
    $d = Where-Am-I 'paused, after full screen and back'
    if ([math]::Abs($d.z - $c.z) -gt 1) { $faults += 'the player drifted' }
    $t = Get-Date
    if (-not $game.CloseMainWindow()) { $faults += 'the window did not take the request to close' }
    if ($game.WaitForExit(15000)) {
        Write-Host ("closed in {0:n1} s with code {1}" -f ((Get-Date) - $t).TotalSeconds, $game.ExitCode)
        if ($game.ExitCode -ne 0) { $faults += "it left with code $($game.ExitCode)" }
    } else { $faults += 'still running 15 s after its window was closed' }
    foreach ($f in 'settings.json', 'save-approach.json', 'pictures\*.png') { if (-not (Test-Path (Join-Path $data $f))) { $faults += "there is no $f" } }
    # The performance log: beside the program, finished, and with some play in it.
    $said = @(Select-String -Path $log -Pattern 'performance log: (.+)$')
    if (-not $said) { $faults += 'no performance log was begun' } else {
        $pace = $said[-1].Matches[0].Groups[1].Value.Trim()
        if ((Split-Path -Parent $pace) -ne $beside) { $faults += "the performance log is not beside the program: $pace" }
        $text = Get-Content -Raw $pace
        if ($text -notmatch 'Left cleanly after' -or $text -notmatch '(?m)^approach ') { $faults += 'the performance log is not finished' }
        Copy-Item $pace (Join-Path $Out 'performance.txt')
        Write-Host "`n--- the performance log`n$text"
    }
} catch { $faults += "$_" } finally {
    if (-not $game.HasExited) { $game.Kill() }
    Write-Host "`n--- the game's own log"
    if (Test-Path $log) { Get-Content $log | Write-Host }
    Write-Host "`n--- its last report"
    $last = Get-ChildItem (Join-Path $data 'reports') -ErrorAction SilentlyContinue | Sort-Object LastWriteTime, Name | Select-Object -Last 1
    if ($last) { foreach ($l in Get-Content $last.FullName) { if ($l -eq 'Log:') { break }; Write-Host $l } }
}
if ($faults) { Write-Host "`nFAULTS:"; $faults | ForEach-Object { Write-Host "  $_" }; exit 1 }
Write-Host "`nPlayed on Windows with real keys and mouse: all as expected."
