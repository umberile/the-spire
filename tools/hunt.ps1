# TEMPORARY, with .github/workflows/hunt.yml. Repeats the spire test program on Windows and says
# which file a crash happened in. -Trap puts every block of memory on a page of its own, so
# that using freed memory, or running past the end of a block, stops the program at once.
param([string]$What = "plain", [int]$Minutes = 22, [switch]$Trap, [int]$AtOnce = 1)
$ErrorActionPreference = "Stop"
$options = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options"
$dumps = Join-Path $env:RUNNER_TEMP "dumps"
$tmp = Join-Path $env:RUNNER_TEMP "hunt"
New-Item -ItemType Directory -Force $dumps, $tmp | Out-Null
$wer = "HKLM:\SOFTWARE\Microsoft\Windows\Windows Error Reporting\LocalDumps"
New-Item -Force $wer | Out-Null
Set-ItemProperty $wer DumpFolder $dumps
Set-ItemProperty $wer DumpType 2 -Type DWord
$cdb = @("${env:ProgramFiles(x86)}\Windows Kits\10\Debuggers\x64\cdb.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
"cpu: $((Get-CimInstance Win32_Processor | Select-Object -First 1).Name); debugger: $cdb"

function Trap-Memory([string]$name) {
    $k = Join-Path $options $name
    New-Item -Force $k | Out-Null
    Set-ItemProperty $k GlobalFlag 0x02000000 -Type DWord
    Set-ItemProperty $k PageHeapFlags 3 -Type DWord
}
function Say-Crash([datetime]$since) {
    Start-Sleep 5
    foreach ($e in @(Get-WinEvent -FilterHashtable @{ LogName = "Application"; Id = 1000; StartTime = $since } -ErrorAction SilentlyContinue)) {
        "CRASH EVENT: " + (($e.Message -split "\r?\n" | Select-Object -First 5) -join " | ")
    }
    foreach ($d in @(Get-ChildItem $dumps -Filter *.dmp)) {
        "dump: $($d.Name), $([int]($d.Length / 1MB)) MB"
        if ($cdb) {
            & $cdb -z $d.FullName -y "srv*$tmp\symbols*https://msdl.microsoft.com/download/symbols" -c ".ecxr; r; kn 40; !analyze -v; ~*kn 14; q" 2>&1 |
                Select-Object -Last 420 | ForEach-Object { "  $_" }
        }
        Remove-Item $d.FullName
    }
}
# Runs copies of a program side by side; gives back their exit codes.
function Run-Copies([string]$exe, [string]$dir, [int]$n) {
    $ps = @(1..$n | ForEach-Object {
        $p = Start-Process $exe -WorkingDirectory $dir -PassThru -NoNewWindow -RedirectStandardOutput "$tmp\out$_.txt" -RedirectStandardError "$tmp\err$_.txt"
        $null = $p.Handle
        $p
    })
    foreach ($p in $ps) {
        if (-not $p.WaitForExit(900000)) { $p.Kill(); "timeout" } else { $p.WaitForExit(); $p.ExitCode }
    }
}

# First prove that a fault would be seen: a program that reads memory it has given back.
@'
fn main() {
    let v = vec![7u8; 4096];
    let p = v.as_ptr();
    drop(v);
    println!("{}", unsafe { std::ptr::read_volatile(p.add(100)) });
}
'@ | Set-Content "$tmp\control.rs"
rustc --edition 2021 -C opt-level=0 "$tmp\control.rs" -o "$tmp\control.exe"
$from = Get-Date
$free = Run-Copies "$tmp\control.exe" $tmp 1
Trap-Memory "control.exe"
$trapped = Run-Copies "$tmp\control.exe" $tmp 1
"CONTROL: without the trap $free, with it $trapped"
Say-Crash $from | Select-Object -First 25
if ($trapped -ne -1073741819) { throw "The trap does not work here, so this would prove nothing." }

$exe = @(Get-ChildItem target\release -Recurse -Filter "spire-*.exe" | Where-Object { $_.Name -match "^spire-[0-9a-f]{16}\.exe$" } | Sort-Object LastWriteTime -Descending)[0]
"program: $($exe.Name), of $($exe.Length) bytes"
if ($Trap) { Trap-Memory $exe.Name }
$end = (Get-Date).AddMinutes($Minutes); $n = 0; $bad = 0
while ((Get-Date) -lt $end) {
    $from = Get-Date
    $codes = @(Run-Copies $exe.FullName (Resolve-Path crates\spire) $AtOnce)
    $took = [int]((Get-Date) - $from).TotalSeconds
    for ($i = 1; $i -le $codes.Count; $i++) {
        $n++
        $c = $codes[$i - 1]
        $last = (Select-String "^test result" "$tmp\out$i.txt" | Select-Object -Last 1).Line
        if ("$c" -eq "0" -and $last -match "ok\. (1[2-9])\s") { "try ${n}: fine, $took s" }
        else {
            $bad++
            "try ${n}: FAILED with $c after $took s"
            Get-Content "$tmp\out$i.txt" -Tail 60
            Get-Content "$tmp\err$i.txt" -Tail 120
        }
    }
    if ($bad -gt 0) { Say-Crash $from }
    if ($bad -ge 3) { break }
}
"RESULT: ${What}: $bad of $n failed"
