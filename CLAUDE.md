# The Spire: working notes for later sessions

The full brief is `docs/BRIEF.md`. Read it first. How the engine works is in `DEVELOPMENT.md`.

## Ground rules
- Claude spends nothing and makes its assets in code; anything it brings in is CC0/MIT/OFL and listed in `ASSET_CREDITS.md`. This binds Claude, not Codex: the user is connecting Codex to this repository to work on the sound effects, by whatever means they agree with it.
- Never commit secrets or personal details. Stay in this repository.
- Ask before publishing anything, spending money, changing the premise, or deleting work you didn't make.
- Be honest about testing: say what ran, what was only looked at, what nobody checked. Never claim Windows works unless it ran on Windows.
- The repository is public, so GitHub's standard machines are free. The Windows and Linux workflows run on every push; start them by hand whenever useful, without asking. Still build and test here first, and read the result of every run.
- Claude merges the pull requests; the user doesn't. Merge into `main` only when every check is green on that exact commit and no known fault is unexplained, and say so when it's done. The next milestone still waits for the user to play this one.
- Custom means custom: no engine, physics, rendering, audio or UI libraries.
- Commit and push after every working step.

## Standing rules for places
Everything rests on something, hangs from something, or is meant to float. Every room is sealed. Every opening is clear. Every solid thing is solid. Text always fits. Silhouette first, surface detail second. Never answer the questions listed in the brief under "Leave these open".

Each floor is longer than the one before, has more puzzles, and is more layered, and its puzzles need the earlier disciplines used together. Count both before designing the next one: minutes for the scripted player, and puzzles. This starts with the Drowned Exchange (5.7 minutes, nine puzzles); the Greenwood has 10.1 and seventeen. The Lodging stays as it is: the user likes it as "a strange intermediary floor".

A scripted player must finish each area with the real controls. Setting flags proves nothing.

## What the user has changed since the brief
- **Eeriness is welcome.** The brief says no horror outside one late floor; places may now be uncanny, lonely or quietly wrong for the mood of it. Still no jump scares and no deaths.
- **Who Vael is:** someone who has seen and conquered every world, and kept things from them. A villain still, and never solemn about it.
- **Easter eggs come from fantasy fiction all over the world,** not only cultivation novels. The user's example is Guts's sword from *Berserk*, forgotten in one of his storerooms. Recognisable to whoever knows it and an odd object to whoever doesn't: no names, no quoted lines, no copied emblems.
- **More to read.** Books to take down and open with a page or two worth reading, loose letters, notes in margins. The user named a private study as the place for it, and the brief puts his in the Provost's House. Until then every new floor gets a few. Same writing as before: short, specific, dry, in somebody's own voice, and never an answer to what the brief leaves open.
- **Somebody to meet, rarely.** A living person every once in a while, floors apart, so that it is an event. The brief's loneliness stays the rule, there is no voice acting, and Vael himself is still never met. The first is the tide clerk of the Exchange; nobody is met in the Greenwood. The user turned down a first model of them as low quality: anybody living is seen at arm's length, so look at face, hands and clothes from there before showing them.
- **One loading screen is fair, after the Greenwood,** "to reset the load". The user had asked for none at all, and that still holds everywhere else. It goes between the Greenwood and the floor above it, and there the game lets go of everything below, instead of carrying the whole tower in memory and in what it draws. To be built with the next floor. Think of: saves made below it, going back down, and what of the lower floors is still heard or seen above.
- **The Greenwood is to be replaced by a different one** (January 2027). It was the first floor that bored the user: "the sun dials are neat on paper but not fun in game", and the look goes too. It stays the floor between the Exchange and the Inverted Quarter. What was learnt: no waiting for a puzzle to answer, no doing the same step over and over, and no whole floor built on a rule nobody has played. Build one clearing with two or three puzzles first, and let the user play that. The user picked the Felling, in `docs/FLOOR_IDEAS.md`. The clearing is built: the world `felling`, "The clearing" on the title menu, with a save of its own. Nothing more of it until the user has played it. The old floor stays in the game until the new one takes its place.
- **A liminal floor is wanted,** and approved: the Baths, in `docs/FLOOR_IDEAS.md`.
- **An outdoor floor is wanted,** eventually, that makes a player wonder whether they are in the tower at all. Approved: the Allotments, in the same file.

## Commands
- Test everything: `tools/check.sh` (about twelve minutes; needs a Vulkan driver, software is fine).
- Check one floor's places quickly: `SPIRE_PLACES=porch cargo test -p spire-sim --test places` (a few checks need the whole tower and fail there; run the lot before pushing).
- See what a player sees: `SPIRE_TOUR=$PWD/out/tour cargo test -p spire whole_tower` plays the whole game by script and takes pictures on the way (about ten minutes). Do this after any change to light, words or the HUD.
- The same for the clearing alone, in two minutes: `SPIRE_TOUR=$PWD/out/clearing cargo test -p spire the_clearing_is_played`. `SPIRE_TOUR_FROM=3000` leaves out the pictures before that step.
- Draw a view to a file: `cargo run -p spire -- shots approach out 1280x720 name:0:r0,+1.64,470:0:14:80`. The format is explained in `DEVELOPMENT.md`.
- Play it with real keys: `python3 tools/linux_hands.py target/debug/spire out/hands`. Same steps and checks as `tools/windows_hands.ps1` on Windows; `--cores 2` makes a slow machine. Needs `pwsh`, Xvfb, openbox and xdotool.
- Windows zip from Linux: see `DEVELOPMENT.md`. Try the `.exe` under Wine with `TMPDIR` unset (Ubuntu's Wine crashes otherwise), and say "Wine", not "Windows".
- Look at new pictures before calling a place finished. Tests don't see ugliness.
