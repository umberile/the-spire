#!/usr/bin/env python3
"""Make the ready-to-play zip: python3 tools/pack.py <path to spire.exe> <out.zip>"""
import json, pathlib, re, subprocess, sys, zipfile

root = pathlib.Path(__file__).resolve().parent.parent
exe, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])

README = """THE SPIRE

Unpack the whole folder anywhere, then double-click "The Spire.exe".

Windows may say "Windows protected your PC" the first time, because the program
is not signed by a paid certificate. Choose "More info", then "Run anyway".

Walk W A S D       Look mouse        Run Shift       Jump Space      Crouch Ctrl or C
Use the discipline in hand: left button      Its second use, or throw: right button or F
Choose a discipline: 1 to 4, Q or the wheel. Controls, in the menu, says what each one does.
Use or read E      Journal J         Pause Esc       Save F5         Window/full screen F11
Counts F3          Report F4 (copied, ready to paste)                Picture F12

Saves, settings, logs, reports and pictures are kept in %APPDATA%\\TheSpire.
Each time you play, a file called performance is written beside the program. It says how
smoothly the game ran, and is never sent anywhere.
If it will not start, try running it with  --graphics=dx12  and look in the logs folder there.
"""


def libraries():
    """Everybody whose code is inside the program, with their licences."""
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"],
        cwd=root, check=True, capture_output=True).stdout)
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    packages = {p["id"]: p for p in meta["packages"]}
    # Only what is built into the program: no build scripts, no test helpers.
    todo, seen = [i for i in meta["workspace_members"]], set()
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    texts, users, bare = {}, {}, []
    for p in sorted((packages[i] for i in seen if packages[i]["source"]), key=lambda p: p["name"]):
        name = f'{p["name"]} {p["version"]} ({p["license"]})'
        home = pathlib.Path(p["manifest_path"]).parent
        files = [f for f in sorted(home.iterdir()) if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE"))]
        for f in files:
            text = f.read_text("utf8", "replace").replace("\r\n", "\n").strip()
            key = " ".join(text.split())
            texts[key] = text
            users.setdefault(key, []).append(name)
        if not files:
            bare.append(f'{name}, by {re.sub(r" *<[^>]*>", "", ", ".join(p["authors"])) or "its authors"}, {p["repository"]}')
    parts = ["Open source libraries inside The Spire, and their licences.\n"]
    if bare:
        parts.append("These name their licence but carry no copy of it:\n  " + "\n  ".join(bare) + "\n")
    for key, text in texts.items():
        parts.append("=" * 78 + "\n" + "\n".join(users[key]) + "\n" + "-" * 78 + "\n" + text + "\n")
    return "\n".join(parts), sum(1 for i in seen if packages[i]["source"])


libs, count = libraries()
out.parent.mkdir(parents=True, exist_ok=True)
crlf = lambda s: s.replace("\r\n", "\n").replace("\n", "\r\n")
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    z.write(exe, "The Spire/The Spire.exe")
    z.writestr("The Spire/Read me first.txt", crlf(README))
    z.writestr("The Spire/licences/EB Garamond (OFL).txt", crlf((root / "assets/fonts/OFL.txt").read_text("utf8")))
    z.writestr("The Spire/licences/Libraries.txt", crlf(libs))
    z.writestr("The Spire/licences/Asset credits.txt", crlf((root / "ASSET_CREDITS.md").read_text("utf8")))
print(f"{out}: {out.stat().st_size / 1e6:.1f} MB, {count} libraries credited")
