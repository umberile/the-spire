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

**Portals** join two areas by a rigid move. Collision, rays, light, embers and carried things pass through them. The renderer draws what is beyond into a stencil hole, up to a few deep, each area with its own sun, sky and fog.

**Extreme range** uses a reversed, infinite 32-bit depth buffer, so a candle and a tower 17 km tall share one frame. Far storeys are simpler copies.

**Light.** One sun per area with four shadow slices (the two far ones are kept between frames), and clustered small lights with cube shadows that are redrawn only when something near them moves. HDR, ambient shading, bloom, filmic tone curve.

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
cargo run -p spire -- shots approach out 1280x720 pass:0:r0,+1.64,470:0:14:80
```
```bash
cargo run -p spire -- weigh approach
```

A view is `name:area:x,y,z:yaw:pitch[:fov[:roll]]`. `+1.64` measures height from the ground, `r0` measures across from the middle of the road, and `name@candle` brings the candle along. An F4 report has a `here:` line in the same form, so a place the player reports can be drawn.

Building the Windows zip on Linux (needs `mingw-w64` and the `x86_64-pc-windows-gnu` target):

```bash
cargo build --release -p spire --target x86_64-pc-windows-gnu --target-dir target/win && python3 tools/pack.py target/win/x86_64-pc-windows-gnu/release/spire.exe out/TheSpire-windows.zip
```

Settings for testing: `SPIRE_DATA` moves the data folder, `SPIRE_NO_BOX` stops message boxes, `SPIRE_NO_GPU` skips the picture checks where nothing can draw.

## What is checked by itself

- A scripted player finishes the test room and the Approach with key and mouse input only. Another reaches the door without reading anything.
- Everything rests, hangs or is fixed; nothing hovers over uneven ground; loose things lie still.
- Every opening is clear and wide enough; nobody can get out of an area; no ray sees the void.
- Prompts are on things you can see; carved words fit their stones and lie on them; every line in the game fits its plate at seven window sizes and three text sizes.
- Pictures from many viewpoints have no dead pixels and are never blank.
- While those pictures are drawn, the graphics library has nothing to complain of, and nor does the system's own checker where it is installed (`vulkan-validationlayers` on Ubuntu, the optional feature "Graphics Tools" on Windows). `SPIRE_CHECKED=1` makes the tests fail if it is missing, `SPIRE_DRIVER=1.0.23` if another driver is in use. The checkers only speak in builds with debug assertions. `wgpu` 31 loses what DirectX's checker says, so `oops::watch` listens to it directly.
- The hall is quieter than the pass, steps can be heard over wind, nothing clips.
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

- **Speed on a real graphics card has never been measured.** All drawing so far was in software. Frames stay near 1.2 million triangles and 300 draw calls at most in the views checked; walking into range of the camp fires redraws their shadows and can cost several million triangles for one frame.
- Real Windows has only been tried on GitHub's machines, which have no graphics card, screen or speakers: DirectX 12 in software, about 4 seconds a frame. Everything passes there. `wgpu` ignores a timeout on DirectX 12 and lets unfinished frames pile up once a frame takes over a second, which froze the game for half a minute at F12; `Screen::ready` allows only two, and the same machine now saves the picture in 9 seconds.
- **Without a graphics card, Windows draws with Microsoft's software driver, and that can crash.** The tests died once on GitHub's Windows machine with an access violation, and never again in 283 plain runs of the whole test program. With every block of memory on a page of its own ("page heap") they fail every time, in code the driver makes for itself while it fills triangles (`d3d10warp!PixelJITRasterizeTriangleT`, version 10.0.26100.33648, the one in Windows Server 2025). With version 1.0.23 of the same driver, from Microsoft's NuGet package, the same tests under the same trap never failed (0 of 12, against 12 of 12), so the fault is taken to be the driver's. That the first crash was this one is very likely, not proven: it left no record of where it happened. A working graphics card does not use this driver. A crash anywhere now says which file it was in, in the log and to the player.
- Nobody has listened to the sound. It has only been measured.
- Under Wine with software drawing, keys arrive many seconds late, because Wine only looks for them when the program is idle. Windows does not work that way.
- The program file has no icon of its own in Explorer; its window does.
- Grass is thin, the camp's people are still, and the standing colossi's sleeves look stretched.

## Next

Milestone 2, the Vestibule: a sunlit Gothic hall, the chained statue, learning Ignis, and the Warm Gate. Ignis already works as a general rule (embers, wicks, cords that burn), but it is only used in the test room.
