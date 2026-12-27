# TEMPORARY. What is Microsoft's software driver doing during the first picture?
param([Parameter(Mandatory)][string]$Exe)
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
Write-Host "CPU: $($cpu.Name), $($cpu.Manufacturer), $($cpu.NumberOfCores) cores, $($cpu.NumberOfLogicalProcessors) threads"
Add-Type 'using System.Runtime.InteropServices; public static class F { [DllImport("kernel32.dll")] public static extern bool IsProcessorFeaturePresent(uint f); }'
Write-Host ("AVX2 {0}, AVX512F {1}" -f [F]::IsProcessorFeaturePresent(40), [F]::IsProcessorFeaturePresent(41))
$views = 'a:0:-7.76,50.18,545.38:335.1:0.0', 'b:0:-7.76,50.18,545.38:335.1:0.0', 'c:0:-7.76,50.18,545.38:300:0.0'
$cdb = 'C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\cdb.exe'
Write-Host "debugger: $(Test-Path $cdb)"
$sym = 'srv*C:\sym*https://msdl.microsoft.com/download/symbols'

function Go([string]$say, [string]$exe, [string]$q, [bool]$look) {
    Write-Host "`n=== $say"
    $o = "$env:RUNNER_TEMP\o.txt"; $e = "$env:RUNNER_TEMP\e.txt"
    $t = Get-Date
    $p = Start-Process -FilePath $exe -ArgumentList (@('shots', 'approach', "$env:RUNNER_TEMP\pics", '922x653', $q) + $views) -PassThru -RedirectStandardOutput $o -RedirectStandardError $e -NoNewWindow
    $null = $p.Handle
    $seen = 0; $was = 0.0; $at = 0.0; $looks = 0; $line = ''
    while (-not $p.HasExited -and ((Get-Date) - $t).TotalSeconds -lt 400) {
        Start-Sleep -Milliseconds 1000
        $p.Refresh()
        $now = ((Get-Date) - $t).TotalSeconds
        try { $c = $p.TotalProcessorTime.TotalSeconds } catch { break }
        $line += '{0:n1} ' -f (($c - $was) / ($now - $at))
        $was = $c; $at = $now
        $all = @(Get-Content $o, $e -ErrorAction SilentlyContinue)
        while ($seen -lt $all.Count) { Write-Host ("{0,6:n1} s, processor {1,6:n1} s: {2}" -f $now, $c, $all[$seen]); $seen++ }
        # A look inside, a few times while the first picture is on its way.
        if ($look -and $looks -lt 5 -and ($all -match 'renderer ready') -and -not ($all -match 'a\.png')) {
            $looks++
            Write-Host "--- look $looks at $('{0:n1}' -f $now) s"
            & $cdb -pv -p $p.Id -y $sym -c '.lines -d; !runaway 1; ~*kc 14; q' 2>&1 | Where-Object { $_ -notmatch '^(NatVis|\*\*\*|Symbol|Executable|Windows|ModLoad|Copyright|Microsoft|\s*$)' } | Select-Object -First 260 | ForEach-Object { Write-Host "    $_" }
            Start-Sleep 4
        }
    }
    if (-not $p.HasExited) { $p.Kill(); Write-Host 'STOPPED after 400 s' }
    foreach ($l in @(Get-Content $o, $e | Select-Object -Skip $seen)) { Write-Host "   end: $l" }
    Write-Host "cores busy, second by second: $line"
}

Go 'the driver Windows has, quality 0' $Exe 'q0' $false
$new = "$env:RUNNER_TEMP\new"; New-Item -ItemType Directory -Force $new | Out-Null
Copy-Item $Exe "$new\spire.exe"
Copy-Item 'driver\build\native\bin\x64\d3d10warp.dll' $new
Go "Microsoft's newer driver, quality 0" "$new\spire.exe" 'q0' $false
Go 'the driver Windows has, looked into' $Exe 'q0' $true
