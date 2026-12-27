# The Spire: working notes for later sessions

The full brief is `docs/BRIEF.md`. Read it first. How the engine works is in `DEVELOPMENT.md`.

## Ground rules
- Spend nothing. Assets are made in code; anything brought in is CC0/MIT/OFL and listed in `ASSET_CREDITS.md`.
- Never commit secrets or personal details. Stay in this repository.
- Ask before publishing anything, spending money, changing the premise, or deleting work you didn't make.
- Be honest about testing: say what ran, what was only looked at, what nobody checked. Never claim Windows works unless it ran on Windows.
- The repository is public, so GitHub's standard machines are free. The Windows and Linux workflows run on every push; start them by hand whenever useful, without asking. Still build and test here first, and read the result of every run.
- Claude merges the pull requests; the user doesn't. Merge into `main` only when every check is green on that exact commit and no known fault is unexplained, and say so when it's done. The next milestone still waits for the user to play this one.
- Custom means custom: no engine, physics, rendering, audio or UI libraries.
- Commit and push after every working step.

## Standing rules for places
Everything rests on something, hangs from something, or is meant to float. Every room is sealed. Every opening is clear. Every solid thing is solid. Text always fits. Silhouette first, surface detail second. Never answer the questions listed in the brief under "Leave these open".

A scripted player must finish each area with the real controls. Setting flags proves nothing.

## Commands
- Test everything: `tools/check.sh` (about five minutes; needs a Vulkan driver, software is fine).
- See what a player sees: `SPIRE_TOUR=$PWD/out/tour cargo test -p spire whole_tower` plays the whole game by script and takes pictures on the way (about six minutes). Do this after any change to light, words or the HUD.
- Draw a view to a file: `cargo run -p spire -- shots approach out 1280x720 name:0:r0,+1.64,470:0:14:80`. The format is explained in `DEVELOPMENT.md`.
- Play it with real keys: `python3 tools/linux_hands.py target/debug/spire out/hands`. Same steps and checks as `tools/windows_hands.ps1` on Windows; `--cores 2` makes a slow machine. Needs `pwsh`, Xvfb, openbox and xdotool.
- Windows zip from Linux: see `DEVELOPMENT.md`. Try the `.exe` under Wine with `TMPDIR` unset (Ubuntu's Wine crashes otherwise), and say "Wine", not "Windows".
- Look at new pictures before calling a place finished. Tests don't see ugliness.
