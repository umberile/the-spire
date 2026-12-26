# TEMPORARY, with .github/workflows/hunt.yml. Runs chosen spire tests on Windows under a debugger
# with every block of memory on a page of its own, and says who gave out and who gave back the
# memory a crash touched. -Warp puts a newer copy of Microsoft's software driver beside the
# program; -Layer turns on DirectX's own checking of how it is used, in place of the trap.
param([string]$What, [string]$Tests, [string]$Warp = "", [switch]$Layer, [int]$Tries = 3)
$ErrorActionPreference = "Stop"
$tmp = Join-Path $env:RUNNER_TEMP "hunt"
New-Item -ItemType Directory -Force $tmp | Out-Null
$cdb = "${env:ProgramFiles(x86)}\Windows Kits\10\Debuggers\x64\cdb.exe"
"cpu: $((Get-CimInstance Win32_Processor | Select-Object -First 1).Name)"

function Trap-Memory([string]$name) {
    $k = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\$name"
    New-Item -Force $k | Out-Null
    Set-ItemProperty $k GlobalFlag 0x02000000 -Type DWord
    Set-ItemProperty $k PageHeapFlags 3 -Type DWord
}
@'
.sympath srv*D:\symbols*https://msdl.microsoft.com/download/symbols
sxn eh
sxe -c ".echo CAUGHT; .exr -1; r; ub @rip L6; u @rip L3; .echo MEMORY; !heap -p -a @$exr_param1; !address @$exr_param1; .echo STACK; kn 40; .echo OTHERS; ~*kn 14; .echo DRIVER; lmvm d3d10warp; q" av
g
.echo ENDED
lmvm d3d10warp
q
'@ | Set-Content "$tmp\look.txt"
function Look([string]$exe, [string]$dir, [string]$arguments, [string]$out) {
    $p = Start-Process $cdb -WorkingDirectory $dir -PassThru -NoNewWindow -RedirectStandardOutput $out -RedirectStandardError "$out.err" -ArgumentList "-cf `"$tmp\look.txt`" `"$exe`" $arguments"
    $null = $p.Handle
    if (-not $p.WaitForExit(480000)) {
        Get-Process | Where-Object { $_.Path -eq $exe } | Stop-Process -Force
        Start-Sleep 5
        if (-not $p.HasExited) { $p.Kill() }
        "TOOK TOO LONG"
    }
}

# A program that reads memory it has given back: the debugger must name that as such.
@'
fn main() {
    let v = vec![7u8; 4096];
    let p = v.as_ptr();
    drop(v);
    println!("{}", unsafe { std::ptr::read_volatile(p.add(100)) });
}
'@ | Set-Content "$tmp\control.rs"
rustc --edition 2021 -g -C opt-level=0 "$tmp\control.rs" -o "$tmp\control.exe"
Trap-Memory "control.exe"
Look "$tmp\control.exe" $tmp "" "$tmp\control.txt"
$c = Get-Content "$tmp\control.txt" -Raw
"CONTROL: caught=$($c -match 'CAUGHT') freed=$($c -match 'free-ed allocation')"
if ($c -notmatch 'CAUGHT') { $c; throw "The trap does not work here, so this would prove nothing." }

$exe = @(Get-ChildItem target\release -Recurse -Filter "spire-*.exe" | Where-Object { $_.Name -match "^spire-[0-9a-f]{16}\.exe$" } | Sort-Object LastWriteTime -Descending)[0].FullName
if ($Warp) {
    Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.warp/$Warp/microsoft.direct3d.warp.$Warp.nupkg" -OutFile "$tmp\warp.zip"
    Expand-Archive "$tmp\warp.zip" "$tmp\warp" -Force
    $dll = @(Get-ChildItem "$tmp\warp" -Recurse -Filter d3d10warp.dll | Where-Object { $_.FullName -match "x64|amd64" })[0].FullName
    Copy-Item $dll (Split-Path $exe)
    "newer driver: $dll"
}
if ($Layer) { Add-WindowsCapability -Online -Name "Tools.Graphics.DirectX~~~~0.0.1.0" | Out-String; "layer: $(Test-Path C:\Windows\System32\d3d12SDKLayers.dll)" }
else { Trap-Memory (Split-Path $exe -Leaf) }

$bad = 0
for ($n = 1; $n -le $Tries; $n++) {
    $from = Get-Date
    Look $exe (Resolve-Path crates\spire) "$Tests --include-ignored --nocapture" "$tmp\out.txt"
    $took = [int]((Get-Date) - $from).TotalSeconds
    $t = Get-Content "$tmp\out.txt"
    if ($t -match "^CAUGHT") { $bad++; "try ${n}: CAUGHT after $took s" }
    elseif ($t -match "test result: ok") { "try ${n}: fine, $took s" }
    else { $bad++; "try ${n}: FAILED after $took s" }
    if ($n -eq 1 -or -not ($t -match "test result: ok")) { $t | Where-Object { $_ -notmatch "^ModLoad|^\s*$" } | Select-Object -Last 330 }
    if ($Layer) { "layer said:"; $t | Select-String "D3D12 (ERROR|WARNING|CORRUPTION)|DXGI (ERROR|WARNING)" | Group-Object { $_.Line -replace "0x[0-9A-Fa-f]+", "0x" } | Sort-Object Count -Descending | Select-Object -First 25 | ForEach-Object { "  $($_.Count) x $($_.Name)" } }
}
"RESULT: ${What}: $bad of $Tries went wrong"
