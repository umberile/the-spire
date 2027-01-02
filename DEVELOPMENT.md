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

**The disciplines.** Ignis looses embers and leads a small light about. Manus takes hold of loose things within reach of the eye, by force, so they still bump into the world. Vox is a note that spreads through a place at a set speed: `Tuned` things answer it, `Echo`es are heard by it, and sung writing shows for a while. One note gets one answer in words, and nobody else speaks until it has been up long enough to read; `Tuned::faint` is what a thing says from too far off, and says where it is. `Tuned::astride` keeps a door that sings from closing on whoever stands in it. A learning scene holds each thought for as long as it takes to read (`pondering`), and nothing can be used meanwhile. `Penned` keeps a loose thing from the hand and from Manus until a flag is set, and `Damp` keeps a wick from fire. What a player knows is kept with the save. Gravitas looks along the eye for a plumb plate (`Piece::plumb`, or `Part::plumb` for one on something that moves) and makes that plate's face the traveller's floor; a right click stands them up again. Where a place has a drop with nothing under it, `Area::deep` puts a falling traveller back where they last stood firm. So does hanging in the air in one spot for two seconds. Nothing below `deep` ever counts as firm, and somebody put back who still finds no ground goes to the area's spawn.

**Places that change behind your back.** `Round` counts the times somebody has gone round a loop, one flag a lap. `Motion::Here` with `Drive::While(from, until)` has a thing there only between two flags, and `When::Unseen` waits until the traveller is near but looking the other way. The Lodging's corridor is one room joined to itself; only its trays, boots, pictures and numbers come and go. A `Sign` or a prompt can keep to the same two flags.

**Auditors** (`crates/sim/src/watch.rs`). An `Auditor` in a world has a round to walk, a `leash` it does not leave and a distance at which it can make somebody out. A `Watcher` is one of them now: how sure it is that there is somebody there (`sure`, 0 to 1), and what it is doing about it (`Mood`). It turns its head first, then all of itself, and only then comes. Being sure takes seconds, sooner if somebody runs, falls again out of sight, and nothing overhead counts, nor the first two seconds after somebody comes in at a door. It goes round what is in its way, takes no step higher than a hand, and gives up on a place it cannot get to. A sung note sends any that hear it back to their ledgers for a while (`LOOKING_UP`). When one takes the traveller's arm, `World::harbour` is where they end up, with everything they had done still done. When the city has its voice back (`VOICE`) they stand where they are for good.

**Silence.** `Zone::hush` says how completely nothing in a place is heard, until `VOICE` is set. The simulation still reports every sound; the mixer keeps it back. `Msg::Scene` has to reach the mixer before the sounds of the same tick, or whatever ends a silence is refused by it. The menus send `Msg::Menu`, which neither a silence nor a pause touches.

**A city with its voice back** (`crates/sim/src/harbour.rs`). `World::haunts` are the windows, ships and far-off bells that may be heard. Everybody talks at once for a while after the great bell begins, and then something stirs every nine seconds or so. What and when follows from the hour alone, so there is nothing to save and the same game always sounds the same. `Env::water` is the sea at the foot of a place.

**What sings in a wood** is in the same file. `World::wild` are birds, crickets, an owl: each keeps a clock of its own (`every`, `late`) between two flags, and asks nobody. `World::drones` go on and on: bees, a mill race. Where a dial has lost its blade it is no time at all, and none of them is heard.

**Places with an hour** (`crates/sim/src/dials.rs`). A `Dial` believes the nearest light: its shadow swings away from the flame, and the area's sky (`Area::day`, a function from an hour to an `Env`), its moon, colours and shadows go with it. Without a flame it goes back to its `rest`. A `Span` is a flag that is set while a dial says something from one hour to another and not otherwise, and `Drive::Hours` puts a moving part where a table of hours says. A dial without its `blade` has no hour, and nothing in its place moves. Once its `deaf` flag is set no flame is believed any more, which is how the evening comes. `Strikes` ring a clock when such a flag is set, `Fuel::Vigil` is a flame that nobody can put out, and `World::shy` and `World::bright` name lamps that only show by dark or by day.

**What has stopped** (`crates/sim/src/places/felling`). `World::stopped` lists things caught half-way: some moving parts, a flag, and the words for touching them. Touched by hand or by Manus (up to 26 m when nothing nearer is looked at), a stopped thing finishes at once; touched again it goes back, with whoever is on it. `held` names a flag that must be set first, and what is said until then. `needs` and `lets` say what else must be so, or not so, for it to move, and for it to finish. `under` and `behind` are where nobody may stand when it goes one way or the other, unless it is what they are standing on. `with` ties two together that only go at the same moment. `hears` makes it turn over at a raised voice, with everything else that does. `until` ends it for good. `World::throws` are parts that fling whoever is on the end of them, and `Motion::Along` a line is the flume, the slide and the ghost train. A `Seat` is a chair one can sit in: it turns the traveller to face what there is to see, lets them look about, and only then sets its `then`, so that nothing happens behind their back. Walking or using gets them up.

**Ground and woods** (`felling/wood.rs`). A `Lay` is one description of a piece of ground: how high it is, how far a spot is from anywhere a traveller can go, where it is rock and where nothing grows. `Lay::land` makes the ground of it, fine near the way and coarse far off, and one `Wood` grows on any of them. Bracken is set down afterwards on the ground as it came out (`settle`), and taken away where it would come up through something; `crates/sim/tests/growing.rs` checks that.

**Things that grow** (`felling/wood.rs`, `tree.rs`, `hedge.rs`). A `Grove` is one tree or one hedge many times over. What grows on it is a `Foliage`: a list of `Leaf`, each a flat card with a picture of a whole bough on it (`boughs` in the bake), bent and moving in the wind (`leaves.wgsl`), where there is any. Nothing is swapped for something plainer as one walks off. Past its `reach` a grove draws fewer and fewer of its boughs, in an order shuffled once, and each of those left grows a little to cover for them, so there is no distance at which a tree changes. In the shadows a fixed share is drawn, whoever is looking, or they would crawl. A bough is lit partly as its own round of leaves and partly as the whole crown (`Leaf::n`). `leaves_do_not_pop_as_one_walks` films three short walks and looks for a jump. A clipped hedge is a solid body with the picture of a dense face on it (`Mat::Hedge`) and short sprays on that. A grove can grow on a moving part (`Grove::on`), which is how a whole tree comes down. Leaves are not in the way of anybody.

**The ferry** (`places/felling/ferry.rs`) is one boat in two places, a moving part in each keeping step with the other, and what is aboard goes through the gate between them. `When::Aboard` is somebody standing in a part, which no plate can feel, and `Verb::Hail` calls it, from either shore or from on board. `Motion::Climb` is the only motion that takes a rider along.

**Bells.** A `Node` is something that swings and rings. A `Cradle` takes a loose thing on to its hook when it is held near enough, and its `keep` says where in the hook's own place that thing may be left lying, and `among` in which other places: anywhere else is out of reach, and it goes home. `World::great` are the ones that ring by themselves at the end.

**The sea overhead** is an ordinary flat surface with the mark `OVERHEAD`. From below it is a bright rippling ceiling, and it throws moving light on everything (`dappled` in `common.wgsl`). From above it is open water. `SWIM` bends a fish as it goes; `Shoal`s move them.

**Portals** join two areas by a rigid move. Collision, rays, light, embers and carried things pass through them. The renderer draws what is beyond into a stencil hole, up to a few deep, each area with its own sun, sky and fog. Where there is a roof beyond a doorway, a lid stands in it that only the sun meets (`Portal::lid`, set by itself from what is built there), so that no sun comes in through the wall of the room next door. Within a quarter of a metre the near edge of the view would cut the opening away and show what stands behind it, so there the hole is filled over the whole screen instead (`brink`). A doorway that leads back into its own area, like the seventh floor's, must not be seen at all: walls and mouldings run on a little past it, its edges are buried in them, and the bounced light on its two sides is averaged (`Field::same`).

**Drawing order.** Lighting a pixel costs far more than finding out how near it is. In each view the shapes are laid down first, depth only, and then only what shows is lit. Ferns take part in that and grass does not (`Scatter::dense`): blades hide too little of each other to be worth drawing twice. The two passes must agree on depth to the last bit, which is what `@invariant` in `world.wgsl` is for.

**Letters in the world** darken what they are on, by `Sign::ink`. For pale writing on something dark the ink is above one, and lightens it. They are painted from one sheet (`Atlas::roomy`) that also has smaller, averaged copies, so that a distant plate fades into a grey line and does not break up into black crumbs. A crumb is what the dead-pixel check on Windows once took for a dead pixel.

**Words on pages** are typed plainly and set by `Ui::text`: quotation marks curl, figures stand level (Garamond's own 1 looks like a capital I; `Ui::old_figures` keeps it for letters and books), and small letters are drawn to a quarter of a pixel, so measure with `Ui::width` and `Ui::wrap` and not with `Fonts`. Bold has neither curled marks nor level figures.

**Extreme range** uses a reversed, infinite 32-bit depth buffer, so a candle and a tower 17 km tall share one frame. Far storeys are simpler copies.

**Light.** One sun per area with four shadow slices (`sun_shadow` in `common.wgsl`: the edge of a shadow is sharp at its foot and softer the higher up what throws it, and each slice runs into the next over its last seventh, so there is no line across the ground where they meet), and clustered small lights with cube shadows. A small light is as broad as it is bright (`breadth` in `scene.rs`), so a lamp does not burn the wall beside it white; one under a silk shade (`Fuel::Shaded`) shines up and down more than out, and wax and silk glow when something burns just behind them. Fittings cast no shadow of themselves. All of these are kept from one picture to the next. A slice is drawn again when the eye leaves the middle of it. When only something near by moves, what stays put is copied from a second set (`still_map`) and the moving things alone are drawn over it. Each of two places joined by a doorway keeps its own slices, so stepping through begins neither again. A lamp's six sides one by one, only if something moved that way and only if somebody is looking there. Frosted glass (`CLEAR`) throws no shadow. What is rough shades its own shine where the eye or a light comes along it (`brdf`), or thin things such as roof tiles turn to white grit against a low sun. Indoors, a grid of probes (`probes.rs`) looks round each room once at loading and remembers what it saw. When a flame is lit those spots are lit again on a thread of their own, a few bounces deep, and the picture eases towards the answer. Stained glass colours the sun that comes through it, sunbeams are drawn as a pass of their own at half the width and height, and polished floors reflect what was on the screen a frame ago. Medium quality leaves the reflections out and draws at 0.85 of the size; a first start on a card without memory of its own begins there. HDR, ambient shading, bloom, filmic tone curve.

**Eyes.** `Env::exposure` says how wide eyes open in a place. `Frame::meter` narrows them when what is looked at is brightly lit, and the game lets them take about a second over it.

**Surfaces** are grown once, by the workshop tool in `tools/bake`, and kept in `crates/render/surfaces` as small packed files. The game unpacks them when it starts; it does not need the tool. Seven were grown with Matsynth, three are photographs from Poly Haven, and the rest come from recipes in `tools/bake/src/made.rs`. To bake a photograph again, fetch its 1k PNGs (diffuse, displacement, roughness) into `tools/bake/photos` as `NAME_diff.png`, `NAME_disp.png` and `NAME_rough.png`; `ASSET_CREDITS.md` has the addresses. Its cloth and plaster were tried against ours in December and looked no better in a room. `GRAIN` in `textures.rs` says how much fine grain is added to each material close to the eye; painted and polished things take almost none.

**Shapes.** `gothic.rs` holds what the interiors are made of: mouldings run along paths, piers, vaults, tracery, capitals, stairs, rails. In a place, `solid` is seen and stood on. `ghost` is only seen. `rough` gives something intricate a plain shape to bump into: a traveller is tried against every triangle within reach, sixty times a second, and a person has a hundred thousand of them (`nothing_is_too_fine_to_walk_past` counts). Somebody who never stirs is a `Statue`, drawn more plainly from further off (`World::plainer`), with a shadow that is laid down once. `shadowless` leaves out small things already in shade. Figures are sculpted (`sdf.rs`): `inlay` cuts the triangles along a border between two materials, which would otherwise be a saw's edge, and `agree` mends normals taken from the wrong side of a sharp crease, which show as black teeth. `plainer.rs` makes the copies seen from far off; writing (`Mat::Ash`) is left out of those.

**Sound.** Every sound is synthesised at start-up, on a thread of its own, and once for each sample rate, so that changing headphones does not stop the picture. Wind, fire and echoes are made live.

**Saves** are written to a new file and swapped in, and the one before is kept. A damaged save is moved aside, reported, and never overwritten. The last firm footing is saved beside the traveller, with its area by name, so a game left in mid-fall is put back like any other; `Sim::load` moves nobody. Being put back keeps the way one was looking, and a key still held from before does not walk on.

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
cargo run -p spire -- film felling out/film 640x360 30 a:0:0,+1.66,16:0:2 b:0:0,+1.66,14:0:2
```
```bash
cargo run -p spire -- weigh approach
```

`tools/check.sh` runs every test with the programs side by side and prints only what failed (about twelve minutes on four cores). Most of them build the whole tower, a gigabyte each, so five run at once and no more. `SPIRE_TOUR` has the scripted player go through the whole game and leaves pictures of what a player would have seen, words and all (about ten minutes in software). The surfaces are baked again with `cargo run --release --manifest-path tools/bake/Cargo.toml`.

`film` draws a walk from each view to the next, so many pictures to a stretch and a sixtieth of a second apart, with everything kept from one to the next as in play. Shimmer, popping and shadows that jump are only to be seen like that.

A view is `name:area:x,y,z:yaw:pitch[:fov[:roll]]`. `+1.64` measures height from the ground, `r0` measures across from the middle of the road, and `name@candle` brings the candle along. More can follow the name: `name@some-wick` lights it, `name@some-part=0.4` puts a part there, `name@some-flag` sets a flag (write `~` for a colon in it). What one view sets is still set in the next. A roll of 180 stands you under a ceiling, 90 or -90 on a wall. Worlds: `lab` and `approach` (the whole tower: the valley is area 0, 1 the hall, 2 the Vestibule, 3 lost property, 4 the library, 5 the laboratory, 6 the chamber, 7 to 9 the ride, 10 the landing, 11 room 712 by night and 12 by day, 13 the seventh floor, 14 the service stair, 15 the Atrium, 16 the chapel, 17 the harbour and street of the Exchange, 18 the bonded store, 19 the Custom House, 20 the Exchange itself, 21 the top of its tower, and 22 to 33 the Greenwood in the order given next), and for quicker building `valley`, `vestibule`, `library`, `laboratory`, `chamber`, `rooms`, `corridor`, `service`, `atrium`, `chapel`, `porch` (the whole of the Exchange), `felling` (the Greenwood: 0 the clearing, 1 the Haul, 2 the Slip, 3 the Bald Crown, 4 the old level, 5 the mill, 6 the town, 7 Mrs Aske's, 8 the fair and the brow, 9 the ghost train, 10 the street under the well, 11 the landing) and `crossing` (those two joined) by themselves. `name@some-dial=18.4` sets the hour of a place, and `@evening` with it lights the evening: `landing`, `glade`, `haul`, `slip`, `crown`, `mill`, `town`, `house`, `fair`. `SPIRE_PLACES=porch cargo test -p spire-sim --test places` runs the general checks on one of them alone; four of them look for other places by name and fail there. An F4 report has a `here:` line in the same form, so a place the player reports can be drawn.

Building the Windows zip on Linux (needs `mingw-w64` and the `x86_64-pc-windows-gnu` target):

```bash
cargo build --release -p spire --target x86_64-pc-windows-gnu --target-dir target/win && python3 tools/pack.py target/win/x86_64-pc-windows-gnu/release/spire.exe out/TheSpire-windows.zip
```

Settings for testing: `SPIRE_DATA` moves the data folder, `SPIRE_NO_BOX` stops message boxes, `SPIRE_NO_GPU` skips the picture checks where nothing can draw.

## What is checked by itself

- A scripted player finishes the test room and each area with key and mouse input only, and then the whole thing in one sitting, from the pass to the bottom of the well in the Greenwood. The Lodging is also finished by a second way up, let go of over the Well, and saved while standing on a wall. The scripts are in `crates/sim/tests/scripts`. The same key presses are then fed through the game itself, with its pages, saves and subtitles, and must give the same world to the last bit.
- Nobody is trapped (`falling.rs`): falls, turns and letting go, saved and loaded on the way down, and leaping about at random all over the tower. `SPIRE_FUZZ=20` on the same test does twenty times as much. What burned or waited goes on after a load (`left_off.rs`), the tide bell comes home from the roofs (`tide_bell.rs`), and the eye never moves all at once (`eye.rs`).
- The ride goes both ways, comes when called, and can be saved half-way.
- The small things off the path can be reached and read on foot.
- Book stands are turned towards somewhere a reader can stand.
- Everything rests, hangs or is fixed; nothing hovers over uneven ground; loose things lie still.
- No sun comes through the wall of the room next door; nothing cuts through a moving part, stops level with a wall or sticks out of its room.
- Every opening is clear and wide enough; nobody can get out of an area; no ray sees the void.
- No two different surfaces share a plane, where they would flicker through each other.
- Every tree near a way through has a trunk to walk into, whatever its leaves are made of.
- Two millimetres before a doorway and two after it the picture is the same, and the seventh floor's ceiling shows no line where it is joined to itself. `SPIRE_PLACES=felling` looks at one part alone, and `SPIRE_FAULTS=folder` keeps both pictures wherever they differ.
- A door offers itself wherever on it one looks, and what is written on the back of a wall only from the back.
- Prompts are on things you can see; carved words fit their stones, lie on them and are written in ink that shows; every line in the game fits its plate at seven window sizes and three text sizes.
- Pictures from many viewpoints have no dead pixels and are never blank.
- While those pictures are drawn, the graphics library has nothing to complain of, and nor does the system's own checker where it is installed (`vulkan-validationlayers` on Ubuntu, the optional feature "Graphics Tools" on Windows). `SPIRE_CHECKED=1` makes the tests fail if it is missing, `SPIRE_DRIVER=1.0.23` if another driver is in use. The checkers only speak in builds with debug assertions. `wgpu` 31 loses what DirectX's checker says, so `oops::watch` listens to it directly.
- The hall is quieter than the pass, steps can be heard over wind, nothing clips.
- The second footsteps in lost property (`Area::second`, in metres behind) stay behind, stay softer than your own, take one more step than you did, and stop at the door.
- An Auditor gives a warning before it comes and time to do something about it, takes nobody's progress, and never looks at the ceiling. Nothing in the Exchange can be heard before its bell rings, and everything can afterwards.
- The Auditors get round every stop they have, never stand on the furniture, and find their way back to work from wherever they were led. The hall can be crossed whenever you come in, by anybody who sings when one comes over. The three bells can be had in all six orders, and not through the bars of a cage, the lid of a tin or a floor.
- A slow thing says that it has stopped once, however slowly it gets there.
- Nobody falls for ever, however wildly Gravitas is used. What hangs on a moving thing, or comes and goes, touches what it hangs on or stands on.
- Shadows kept from earlier pictures are the ones that would be drawn afresh, after walking, turning and moving things about. So are those of a street where somebody is always walking, and what stays put there is not drawn twice; nor are both sides of a doorway begun again on the way through.
- Whatever moves goes on by even steps on a screen faster than the simulation (`crates/render/tests/between_ticks.rs`).
- Escape and then Enter goes on with the game, wherever the page is; the line lit in the journal is the one that opens; what E does is written on the screen while something is being said (`crates/spire/src/menu_tests.rs`). Text can be made larger without the arrow moving from under the pointer, and is then larger on every page; with `SPIRE_TOUR` set the test of the Controls page takes a picture of it.
- Saves come back the same; damaged saves are kept and explained. The copy from the save before is offered until it is used, and never written over. A game saved before the Lodging was built (`crates/sim/tests/saves`) goes on into it. When a milestone is merged, keep a save from its end there too.

Two workflows run on every push. `windows.yml` builds the zip and plays the finished program with real key presses (`tools/windows_hands.ps1`), and beside that runs all the tests on Windows, on three machines: the game played through on one, its pictures on another, everything else on the third. The tests there are built without `lto`, which took a quarter of an hour over thirty small programs; the zip is built with it. `linux.yml` does the same on a clean Linux machine, with `tools/linux_hands.py`. The last report the game wrote is printed in the log. Both run the tests with the checkers on. On Windows the tests draw with a newer copy of Microsoft's software driver, for the reason under "Known problems"; the zip is played on the one Windows has. Nothing of Microsoft's is put in the zip.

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

- **Speed has been measured on one real machine only**, a GeForce RTX 4060 Laptop at 1920 x 1080, best quality, on a 144 Hz screen, over two sittings on 27 December 2026, both after the review. The Atrium ran at 140 frames a second (131 before the review), the Exchange's street at 102 to 113, with 84 in the slowest half minute, its hall at 125 to 134, the Custom House at 119, the store at 134 to 141 and the top of the tower at 144; 1315 MB in use. By the vault about twenty frames took 33 to 52 ms: its door has his mask on it, and every step and glance tried forty thousand triangles of that. It has a plain shape to bump into now, and `nothing_that_moves_is_too_fine_to_bump_into` counts the rest. The longest frames of all, 80 to 170 ms, came with the game paused, on the way to or from another window. Handing the tower to the card holds the title screen up for 2.3 s. **The four frames running at 27 to 28 ms that the Atrium once drew did not come back in 37 seconds there, and what caused them is still not known.** The valley, the Vestibule, the library, the laboratory and the ride have not been measured since the review; the Vestibule once ran at 92, with 3.2% too slow. If a place is slow, turn the quality down in the settings, and send the `performance` file from beside the program (`crates/spire/src/sitting.rs`): it has the time taken in every place by the processor and the card, the worst stutters with what had just happened, and a `here:` line for each, which `spire shots` can draw. `cargo test -p spire-sim --test whole -- --nocapture` prints how long the world's own step takes in every place.
- Real Windows has been tried on GitHub's machines, which have no graphics card, screen or speakers (DirectX 12 in software, several seconds a frame), and by the user on Vulkan. Nobody has tried DirectX 12 on a real card.
- **Starting without a graphics card is slow.** Microsoft's software driver copies about 7 million elements a second on AMD processors, whatever their size, and a buffer goes one byte at a time: the tower's 600 MB took 75 to 81 seconds, and F12 or the first picture waited for it. On Intel the same took 12. The likely reason is that `wgpu` asks for upload memory that is not cached. `Gpu::load_wide` now sends buffers by way of a texture, 16 bytes to the element: 15 to 19 seconds on six AMD machines, 1 of them for the valley where it was 12 to 13. Textures still go the slow way. A graphics card does not use this path. `wgpu` also ignores a timeout on DirectX 12 and lets unfinished frames pile up once a frame takes over a second, so `Screen::ready` allows only two.
- **Without a graphics card, Windows draws with Microsoft's software driver, and that has a limit it does not check.** Version 10.0.26100.33648, the one in Windows Server 2025, numbers the parts of a shader as it makes it into code of its own, in a table with room for 4,096. Past the end it takes whatever lies there for a number. Mostly that does no harm; now and then the game closed as it started, or waited for ever for its first picture, with one of the driver's threads going round and round in the code it had made (`PixelJITProcessor::ExecuteJIT`). Only the shader nearly everything is drawn with was too long, and it had been for some floors: it ran past the end at 4,578 before the Greenwood, and with the Greenwood it came to 5,752 and went wrong in 21 starts of 66. It is now 3,444, with nothing changed in the picture: whatever is long is called from one place instead of several, the whole sky is no longer worked out for things too near to fade into it, and water has a shader of its own. In 56 starts since, none went wrong. `no_shader_outgrows_the_software_driver` keeps it so, by a count of its own that needs no Windows. The most it allows is 12,300; the longest was 12,290, and since January 2027 it is 9,207. The picture is the same: 75 views over the whole tower to the last bit, and of 400 pictures from the game played by script 395, the other five with one dot each that is one step of 255 off. In the software renderer it costs 4 to 10% more processor time than before, by six places: every loop that stands for two calls costs it a little, and no one of them is to blame; on a real graphics card nobody has measured it. To see where the length goes, every function with its size and how many copies there are of it: `SPIRE_SHADER=fs_clip cargo test -p spire-render --test shaders where -- --nocapture`. Calling a thing twice costs its whole length again, so a loop round one call is the first thing to try. Three things came out of doing that:
  - A `continue` in the loop over a dot's lights hung Mesa's software driver (llvmpipe 25.2.8) for good wherever a lamp stood out of reach, with nothing at all changing from one turn to the next. Any one of them was enough. Plain `if`s do the same and come to an end, so there are none in that loop. What in Mesa goes wrong was not found.
  - The march into the sea of cloud stays in two loops. In one it is the same sum, but it is rounded differently, and distant railings glinted in other places.
  - What a picture shows depends a little on the ones before it, by way of its reflections. To compare two shaders, draw the same views in the same order with both.
  - Nor is a machine as fast in one minute as in the next, by more than such a change makes. Time two shaders side by side at the same moment, on two cores each, and swap the cores.
  - How it was found, should it be wanted again: with every block of memory on a page of its own (`GlobalFlag` 0x02000000 and `PageHeapFlags` 3 under "Image File Execution Options") the first step past the end stops the game every time, under `cdb`, in `d3d10warp!ShaderJIT::ReadPointerOperand+0x18d`. The number is in `rcx` there, so a breakpoint on it tells how far a shader gets. Version 1.0.23 of the driver, from Microsoft's NuGet package, was never caught (0 of 18), and the tests on Windows still draw with that one.
  - Under the same trap that version of the driver is still caught, now a little later: the code it has made reads one place past the end of a block while it fills a triangle (`PixelJITRasterizeTriangleT`). The tests were caught there too before the Greenwood. The next bytes in memory are nearly always there to be read, so it has not been seen to do harm outside the trap; the tests died once in December with an access violation that left no record of where, and it may have been this or the table.
  - A working graphics card does not use this driver. A crash anywhere says which file it was in, in the log and to the player.
- **The Greenwood is a new floor and has never been measured on a real graphics card.** The heaviest view found, from the landing, has about 3.8 million triangles in some 1400 draws with 780 MB in use. The old one ran at 100 to 121 frames a second on the RTX 4060 Laptop with 6.7 million. But leaves with holes in them cost by the area they cover, and only a real card can say what. If it is slower, the `performance` file will say where.
- Nobody has listened to the sound. It has only been measured.
- Under Wine with software drawing, keys arrive many seconds late, because Wine only looks for them when the program is idle. Windows does not work that way.
- The program file has no icon of its own in Explorer; its window does.
- Grass is thin close to, and the camp's people are still.

## Next

The whole game was reviewed for quality and faults after the Exchange was merged, and what was found has been put right, apart from what is under "Known problems".

The Greenwood is the second of the seven cities and the first floor out of doors. `docs/GREENWOOD.md` says what happened there, what its one rule is and what is in it. It takes the place of a first one, with sundials, which bored the user. It ends under the well, at the gate of the Inverted Quarter, and a game saved there is in `crates/sim/tests/saves/greenwood-gate.json`: it must go on into the next floor. That is the Inverted Quarter (section 8 of the brief), which is not to be begun until the user has played this one. The Lodging stays as it is; from the Exchange on, floors get longer and more layered, and their puzzles use the disciplines together, not one at a time.

Floors the brief does not have are in `docs/FLOOR_IDEAS.md`. Four are approved, the Tribulation Yard, the Long Breakfast, the Baths and the Allotments, to be built once the brief's own floors are finished. New ideas go there for the user to choose from; none is to be built before that.
