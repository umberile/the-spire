#!/usr/bin/env python3
"""Plays the game on Linux with the very script that plays it on Windows.

    python3 tools/linux_hands.py target/debug/spire out/hands [--size 1024x768] [--cores 0,1] [--quality 0]

Only the part that presses keys is swapped (xdotool for SendInput); every step and every
check comes from tools/windows_hands.ps1. Few cores or a big screen make a slow machine.
Needs PowerShell (`pwsh`), Xvfb, openbox and xdotool.
"""
import argparse, os, pathlib, shutil, subprocess, sys, time

HANDS = """class Hands {
    static [hashtable]$k = @{ 0x1C='Return'; 0x11='w'; 0x3E='F4'; 0x3F='F5'; 0x57='F11'; 0x58='F12'; 0x01='Escape' }
    static [void]Key([int]$s, [bool]$up) { $v = if ($up) { 'keyup' } else { 'keydown' }; & xdotool $v ([Hands]::k[$s]) }
    static [void]Move([int]$x, [int]$y) { & xdotool mousemove_relative -- $x $y }
    static [bool]SetForegroundWindow($w) { return $true }
    static [IntPtr]GetForegroundWindow() { return [IntPtr]::Zero }
}
function Close-It { & xdotool key alt+F4; return $true }
"""


def swap(text, old, new):
    if text.count(old) != 1:
        sys.exit(f"windows_hands.ps1 has changed: {old!r} is there {text.count(old)} times, not once")
    return text.replace(old, new)


def main():
    a = argparse.ArgumentParser()
    a.add_argument("exe", type=pathlib.Path)
    a.add_argument("out", type=pathlib.Path)
    a.add_argument("--size", default="1024x768")
    a.add_argument("--cores", help="only these cores, as taskset takes them")
    a.add_argument("--quality", default="0")
    a = a.parse_args()
    for need in "pwsh", "Xvfb", "openbox", "xdotool":
        if not shutil.which(need):
            sys.exit(f"{need} is not installed")
    out = a.out.resolve()
    if (out / "data").exists():
        sys.exit(f"{out} holds an earlier game; choose another folder")
    out.mkdir(parents=True, exist_ok=True)

    t = (pathlib.Path(__file__).parent / "windows_hands.ps1").read_text()
    start = t.index("Add-Type")
    t = t[:start] + HANDS + t[t.index("'@\n", start) + 3:]
    t = swap(t, "$game.CloseMainWindow()", "(Close-It)")
    t = swap(t, '"quality":0', f'"quality":{a.quality}')
    t = swap(t, "Split-Path -Parent (Resolve-Path $Exe)", f"'{a.exe.resolve().parent}'")
    t = swap(t, "Played on Windows", "Played on Linux")
    (out / "hands.ps1").write_text(t)
    game = out / "game.sh"
    pin = f"taskset -c {a.cores} " if a.cores else ""
    game.write_text(f"#!/bin/sh\nexec {pin}'{a.exe.resolve()}' 2>/dev/null\n")
    game.chmod(0o755)

    r, w = os.pipe()
    quiet = dict(stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    screen = subprocess.Popen(["Xvfb", "-displayfd", str(w), "-screen", "0", a.size + "x24"], pass_fds=[w], **quiet)
    env = dict(os.environ, DISPLAY=":" + os.read(r, 16).decode().strip(), POWERSHELL_TELEMETRY_OPTOUT="1")
    manager = subprocess.Popen(["openbox", "--sm-disable"], env=env, **quiet)
    try:
        time.sleep(0.5)
        return subprocess.call(["pwsh", "-NoProfile", "-File", out / "hands.ps1", "-Exe", game, "-Out", out], env=env)
    finally:
        manager.terminate()
        screen.terminate()


sys.exit(main())
