# How The Spire works

The brief is `docs/BRIEF.md`. This file says how things are built, where they stand and what comes next.

## The pieces

| Crate | What it holds |
|---|---|
| `crates/sim` | Geometry, places, collision, portals, the player, loose things, fire, all the words. No graphics, no window, no clock of its own. |
| `crates/render` | The renderer, textures made in code, text and plates. |
| `crates/audio` | Sound synthesis and mixing. No sound device needed. |
| `crates/spire` | The program: window, menus, settings, saves, speakers, pictures. |

**One description, two results.** A place is a function that calls `solid(name, support, |g| ...)`. What it draws into `g` becomes both the picture and the collision. Things you can pass through have to be declared as such. `support` says whether a piece rests, hangs, is fixed or floats, and a test checks it.

**The simulation** runs 60 steps a second and gives the same result every time for the same input. A body is a capsule with its own "up", so a wall or ceiling can be the floor.

**Rules, not scripts.** A place lists its moving parts, and each part says what drives it: a flag, a weight on a plate, light falling on an eye, heat, or a push (`Drive`). Parts can ride on other parts. A `Rule` turns a state of the world into a flag and a line of text: this lit, that out, a part standing somewhere, something read (`When`). So no puzzle knows about any particular spell. Anything that burns carries fire, anything heavy presses, and any beam opens an eye. `Rule::keeps` makes the result permanent, which is how nothing already done can be undone by accident.

**The three disciplines.** Ignis looses embers and leads a small light about. Manus takes hold of loose things within reach of the eye, by force, so they still bump into the world. Vox is a note that spreads through a place at a set speed: `Tuned` things answer it, `Echo`es are heard by it, and sung writing shows for a while. What a player knows is kept with the save.

**Portals** join two areas by a rigid move. Collision, rays, light, embers and carried things pass through them. The renderer draws what is beyond into a stencil hole, up to a few deep, each area with its own sun, sky and fog. Where there is a roof beyond a doorway, a lid stands in it that only the sun meets (`Portal::lid`, set by itself from what is built there), so that no sun comes in through the wall of the room next door.

**Drawing order.** Lighting a pixel costs far more than finding out how near it is. In each view the shapes are laid down first, depth only, and then only what shows is lit. Ferns take part in that and grass does not (`Scatter::dense`): blades hide too little of each other to be worth drawing twice. The two passes must agree on depth to the last bit, which is what `@invariant` in `world.wgsl` is for.

**Letters in the world** are painted from one sheet (`Atlas::roomy`) that also has smaller, averaged copies, so that a distant plate fades into a grey line and does not break up into black crumbs. A crumb is what the dead-pixel check on Windows once took for a dead pixel.

**Extreme range** uses a reversed, infinite 32-bit depth buffer, so a candle and a tower 17 km tall share one frame. Far storeys are simpler copies.

**Light.** One sun per area with four shadow slices (the two far ones are kept between frames), and clustered small lights with cube shadows that are redrawn only when something near them moves. Indoors, a grid of probes (`probes.rs`) looks round each room once at loading and remembers what it saw. When a flame is lit those spots are lit again on a thread of their own, a few bounces deep, and the picture eases towards the answer. Stained glass colours the sun that comes through it, sunbeams are drawn as a pass of their own at half the width and height, and polished floors reflect what was on the screen a frame ago. HDR, ambient shading, bloom, filmic tone curve.

**Eyes.** `Env::exposure` says how wide eyes open in a place. `Frame::meter` narrows them when what is looked at is brightly lit, and the game lets them take about a second over it.

**Surfaces** are grown once, by the workshop tool in `tools/bake`, and kept in `crates/render/surfaces` as small packed files. The game unpacks them when it starts; it does not need the tool. Seven were grown with Matsynth, the rest come from recipes in `tools/bake/src/made.rs`.

**Shapes.** `gothic.rs` holds what the interiors are made of: mouldings run along paths, piers, vaults, tracery, capitals, stairs, rails. In a place, `solid` is seen and stood on. `ghost` is only seen. `rough` gives something intricate a plain shape to bump into. `shadowless` leaves out small things already in shade.

**Sound.** Every sound is synthesised at start-up. Wind, fire and echoes are made live.

**Saves** are written to a new file and swapped in, and the one before is kept. A damaged save is moved aside, reported, and never overwritten.

## Commands

```bash
cargo run --release -p spire
```
```bash
cargo test --workspace
```
```bash
tools/check.sh
```
```bash
SPIRE_TOUR=$PWD/out/tour cargo test -p spire whole_tower
```
```bash
cargo run -p spire -- shots approach out 1280x720 pass:0:r0,+1.64,470:0:14:80
```
```bash
cargo run -p spire -- weigh approach
```

`tools/check.sh` runs every test with the programs side by side and prints only what failed (about two minutes on four cores). `SPIRE_TOUR` has the scripted player go through the whole game and leaves pictures of what a player would have seen, words and all (about six minutes in software). The surfaces are baked again with `cargo run --release --manifest-path tools/bake/Cargo.toml`.

A view is `name:area:x,y,z:yaw:pitch[:fov[:roll]]`. `+1.64` measures height from the ground, `r0` measures across from the middle of the road, and `name@candle` brings the candle along. More can follow the name: `name@some-wick` lights it, `name@some-part=0.4` puts a part there, `name@some-flag` sets a flag. Worlds: `lab` and `approach` (the whole tower: the valley is area 0, then the hall, the Vestibule, lost property, the library, the laboratory, the chamber, four stretches of the ride and the landing), and for quicker building `vestibule`, `library`, `laboratory` and `chamber` by themselves. An F4 report has a `here:` line in the same form, so a place the player reports can be drawn.

Building the Windows zip on Linux (needs `mingw-w64` and the `x86_64-pc-windows-gnu` target):

```bash
cargo build --release -p spire --target x86_64-pc-windows-gnu --target-dir target/win && python3 tools/pack.py target/win/x86_64-pc-windows-gnu/release/spire.exe out/TheSpire-windows.zip
```

Settings for testing: `SPIRE_DATA` moves the data folder, `SPIRE_NO_BOX` stops message boxes, `SPIRE_NO_GPU` skips the picture checks where nothing can draw.

## What is checked by itself

- A scripted player finishes the test room and each area with key and mouse input only, and then the whole thing in one sitting, from the pass to the door on the First Landing. The scripts are in `crates/sim/tests/scripts`. The same key presses are then fed through the game itself, with its pages, saves and subtitles, and must give the same world to the last bit.
- The ride goes both ways, comes when called, and can be saved half-way.
- The small things off the path can be reached and read on foot.
- Book stands are turned towards somewhere a reader can stand.
- Everything rests, hangs or is fixed; nothing hovers over uneven ground; loose things lie still.
- No sun comes through the wall of the room next door; nothing cuts through a moving part, stops level with a wall or sticks out of its room.
- Every opening is clear and wide enough; nobody can get out of an area; no ray sees the void.
- Prompts are on things you can see; carved words fit their stones and lie on them; every line in the game fits its plate at seven window sizes and three text sizes.
- Pictures from many viewpoints have no dead pixels and are never blank.
- While those pictures are drawn, the graphics library has nothing to complain of, and nor does the system's own checker where it is installed (`vulkan-validationlayers` on Ubuntu, the optional feature "Graphics Tools" on Windows). `SPIRE_CHECKED=1` makes the tests fail if it is missing, `SPIRE_DRIVER=1.0.23` if another driver is in use. The checkers only speak in builds with debug assertions. `wgpu` 31 loses what DirectX's checker says, so `oops::watch` listens to it directly.
- The hall is quieter than the pass, steps can be heard over wind, nothing clips.
- The second footsteps in lost property (`Area::second`, in metres behind) stay behind, stay softer than your own, take one more step than you did, and stop at the door.
- Saves come back the same; damaged saves are kept and explained.

Two workflows run on every push. `windows.yml` builds the zip and plays the finished program with real key presses (`tools/windows_hands.ps1`), and beside that runs all the tests on Windows. `linux.yml` does the same on a clean Linux machine, with `tools/linux_hands.py`. The last report the game wrote is printed in the log. Both run the tests with the checkers on. On Windows the tests draw with a newer copy of Microsoft's software driver, for the reason under "Known problems"; the zip is played on the one Windows has. Nothing of Microsoft's is put in the zip.

## Why each library is here

| | |
|---|---|
| `winit` | windows, keys and mouse |
| `wgpu` | talks to Vulkan and DirectX 12 |
| `cpal` | hands samples to the sound device |
| `glam` | vectors and quaternions |
| `fontdue` | turns font outlines into pixels |
| `png` | writes pictures |
| `serde`, `serde_json` | saves and settings |
| `bytemuck`, `pollster`, `log` | bytes for the card, waiting for it, log lines |

## Known problems

- **Speed has been measured on one real machine only**, before the drawing order above: a GeForce RTX 4060 Laptop at 1920 x 1080, best quality, 37 minutes from the pass to the First Landing. It ran at 105 frames a second on average, with 2.1% of frames too slow for 60 and 975 MB in use. The library was slowest (81 on average); the worst views were the Vestibule from the library doorway (41 ms) and the wood the lift passes through (36 to 41 ms for a moment). Those views then lit every pixel 3 to 7 times over; they now light it about 1.4 to 2.3 times. **What that gains on a real card nobody has measured yet.** If it is slow, turn the quality down in the settings, and send the `performance` file from beside the program (`crates/spire/src/sitting.rs`): it has the time taken in every place by the processor and the card, the worst stutters with what had just happened, and a `here:` line for each, which `spire shots` can draw.
- Real Windows has only been tried on GitHub's machines, which have no graphics card, screen or speakers: DirectX 12 in software, about 4 seconds a frame. Everything passes there. `wgpu` ignores a timeout on DirectX 12 and lets unfinished frames pile up once a frame takes over a second, which froze the game for half a minute at F12; `Screen::ready` allows only two, and saving it there now takes between 6 and 56 seconds, depending on the machine GitHub hands out. The rest is still that pile of frames; it has never been seen with a graphics card.
- **Without a graphics card, Windows draws with Microsoft's software driver, and that can crash.** The tests died once on GitHub's Windows machine with an access violation, and never again in 283 plain runs of the whole test program. With every block of memory on a page of its own ("page heap") they fail every time, in code the driver makes for itself while it fills triangles (`d3d10warp!PixelJITRasterizeTriangleT`, version 10.0.26100.33648, the one in Windows Server 2025). With version 1.0.23 of the same driver, from Microsoft's NuGet package, the same tests under the same trap never failed (0 of 12, against 12 of 12), so the fault is taken to be the driver's. That the first crash was this one is very likely, not proven: it left no record of where it happened. A working graphics card does not use this driver. A crash anywhere now says which file it was in, in the log and to the player.
- Nobody has listened to the sound. It has only been measured.
- Under Wine with software drawing, keys arrive many seconds late, because Wine only looks for them when the program is idle. Windows does not work that way.
- The program file has no icon of its own in Explorer; its window does.
- Grass is thin close to, and the camp's people are still.

## Next

Milestone 5, the Lodging: room 712, the corridor that loops, the Atrium, and Gravitas. It waits until this much has been played.
