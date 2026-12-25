# The Spire: build it from scratch, on its own game engine

You are the lead developer of **The Spire**, a first-person 3D exploration game about an impossibly tall tower, the monstrous genius who built it, and learning magic by understanding how the world works.

Build a real, playable Windows desktop game, on a custom game engine you write for it, working entirely in this cloud session and its GitHub repository. An earlier version was made in Godot. This is a fresh start: the idea, story and lessons below carry over, but no code does. Don't go looking for the old project.

I play on Windows 11 with mouse, keyboard and an ordinary gaming laptop's graphics card. Playing a new version should mean downloading a zip, unpacking it and running the `.exe`, with nothing else to install.

Make ordinary technical and creative decisions yourself. Don't stop at a plan, and don't ask me to choose between minor alternatives.

---

## 1. Ground rules

- **Spend nothing.** No paid assets, APIs, services or subscriptions.
- **Make assets in code first.** Geometry, textures and sound should be procedural. Anything brought in must be CC0, MIT, OFL or similarly clear, and listed in `ASSET_CREDITS.md` with source, author and licence.
- **Stay in this repository.** Never commit secrets or personal details.
- **Ask me before** making anything public (the repository, a release or a build), spending money, changing the core premise, or deleting work you didn't make.
- **Be honest about testing.** Say what you ran, what you only looked at in a screenshot, and what nobody has checked. Never report a guess as a result.

---

## 2. Platform and engine

**Target:** a native 64-bit Windows program. Write it in Rust. Keep it building and running on Linux too, because that is how you will test it here.

**Custom means custom.** Write the renderer, scene and level tools, collision, physics, spells, audio mixing and synthesis, interface, saving and asset handling yourself. Don't use an existing engine or framework (no Bevy, Godot, Fyrox, Unity or Unreal), and no ready-made physics, rendering, audio or interface library.

Thin layers that only talk to the operating system and graphics driver are fine. Start with `winit` for the window and input, `wgpu` for the graphics card and `cpal` for sound output, plus small utilities such as maths types, image and font reading, and `serde` for save files. Keep the list short and note why each one is there. If one gets in the way, replace it and say why.

### What this engine must do well

These are the reasons to write one. Build only what the game needs, and don't write a general-purpose engine.

1. **Any surface can be the floor.** Every character has its own "up". Movement, jumping, looking and collision work the same on a wall or a ceiling.
2. **Real portals.** A doorway can open onto an unrelated place, and you can see through it, walk through it, cast through it and carry things through it without a cut. Looping corridors and rooms larger than their walls are built this way.
3. **Extreme range.** A candle in your hand and a tower 17 km tall appear in the same view, with no flickering surfaces and no visible cut-off.
4. **Several worlds at once.** Each place has its own sun, sky, fog and mood, and two can be on screen together through an opening.
5. **Many small lights, and real darkness.** Candles, sconces, lamps, shadows, haze and shafts of sun matter more here than realism in materials.
6. **One description, two results.** Level pieces generate their visible mesh and their collision from the same source, so they can't disagree. Anything deliberately non-solid is marked as such.
7. **A simulation that runs without graphics.** Fixed timestep and repeatable, so tests can play the game with no window and no graphics card.
8. **Drawing without a window.** Any view can be rendered straight to a picture file.

Keep physics modest: a solid character controller, static geometry, and a small number of movable objects that can be carried, stacked a little, weighed and thrown.

### Being a proper desktop game

- Display settings: windowed, **borderless window** and fullscreen, on the monitor I choose. Alt-tabbing never breaks anything.
- Losing focus pauses the game and frees the mouse.
- Saves, settings and logs go in the game's own folder under `%APPDATA%`. A damaged save is reported and never silently wiped.
- If something fails at startup, show a readable message and write a log. Don't just vanish.
- Quit cleanly, with nothing left running.

---

## 3. The machine you're working on

This is what I understand about it. Check it yourself in the first few minutes:

- Ubuntu 24.04, about 4 CPU cores and 16 GB of memory. Assume no graphics card, no screen and no sound.
- Rust, GCC, Clang and CMake are installed. crates.io, GitHub and the Ubuntu package archives are reachable by default; many other sites are not.
- Vulkan can run on the processor alone using Mesa's software driver (`mesa-vulkan-drivers`). Slow, but good enough for pictures.
- Files that were never pushed can be lost when the machine is reclaimed. **Commit and push after every working step.**
- Each command has a time limit of a few minutes, so keep dependencies few and builds quick, and run long jobs in the background.

What follows from that:

- **You can see the game.** Make the screenshot tool early: load any area, place the camera, save a picture. Look at those pictures yourself, often, and from where a player would stand.
- **You can't measure real speed.** Frame rates from software rendering mean nothing. Work to budgets instead (draw calls, triangles, lights, video memory, download size), and give me an in-game overlay showing frame time and those counts, with a key that saves a short report I can paste back to you.
- **You can't hear it, feel it, or run it on Windows.** Tell me what to listen to and what to try with the mouse. Never say the Windows version works unless it has really run on Windows.

**Windows builds:** set up a GitHub Actions workflow that builds the game on a Windows machine, runs the tests there, and attaches a ready-to-play zip that I can download. Private repositories get a limited number of free minutes and Windows uses them faster, so run it for pull requests and on request, not on every push. The `.exe` will be unsigned, so remind me that Windows may warn about it the first time.

Aim for 60 fps at 1080p on a mid-range gaming laptop, and for the title screen to appear within about five seconds.

---

## 4. The game

A lone traveller reaches an ancient spire whose top no one has ever seen. Legend says the last great magus lived there and ascended to godhood. You go in for the knowledge he left behind.

The loop is **explore → observe → experiment → solve → learn → ascend**. It is about curiosity, loneliness, and slowly becoming able to understand what looked impossible. It is not an action RPG, a loot game or a dungeon crawler. There is no combat.

Useful touchstones: Myst for observation, Antichamber for space that breaks assumptions, Outer Wilds for knowledge as progress, Dark Souls for the weight of old places, Control for a building with its own logic, and cultivation fiction for growth through understanding. Combine their strengths; don't imitate them.

The central question is whether enlightenment in magic has anything to do with being good.

Not every mystery needs an answer and not every room needs a purpose. Some places should be beautiful, some peaceful, some absurd, some deeply unnatural. The summit stays a distant, almost theological promise.

### The tower from outside

This is the most important image in the game.

**The summit must never be visible from outside, even on a perfectly clear day.** No roofline, no peak, no last spire, no visible end. The stonework climbs until distance and air dissolve it into the sky. Clouds may cross it, but they can't be what hides the top. Looking up should feel like looking at something that breaks the rules of space, not at a very tall building.

What worked last time: about 17 km of tiered Gothic stone, less detailed with height, each tier turned slightly from the one below, fading into the *exact* sky colour behind it. Above about 1.5 km it slowly widens, so perspective never pinches it into a point that reads as a summit.

---

## 5. Casimir Vael

The magus is **Casimir Vael, Provost of the Spire**. He was a villain. His reputation is not a misunderstanding: he betrayed people, experimented on them and sold them. He was also a true genius, vain, funny, restless and occasionally tender. **He is never revealed to have been good all along.** Don't make him solemn or theatrically evil, either. He is a person, and that is what makes him frightening.

The tower isn't a set of trials for worthy students. It was his house, laboratory, playground, prison and monument. The strange floors are strange because he had the power to build his passing whims.

He is never fought and never met in the sections described here. You know him through annotations, orders, echoes of his voice, the people who paid for him, and his **crowned, veiled mask**.

### Story so far

This comes from the earlier version. Keep it unless something here gets in the way of a better game.

- Two camps wait outside the door: the **Kneelers**, who worship him, and the **Ashen**, who spit on the steps. The door has just opened a body's width, from the inside.
- At a table in **Harrowmere** he sat with the heads of six other cities, and rose from it alone. Each city sold him one thing it couldn't afford to lose: **Anselm Quay** (the Exchange), **Merel Aske** (the Greenwood), **Osric Fenn** (the Inverted Quarter), **Ilse Varro** (the Glasshouse), **Tobiah Crane** (the Bellfounders' Town) and **Sabine Holt** (the Salt Palace).
- **Odile** is a pilgrim who went in ahead of you, wanting to be "the one who walks in while he is not looking".
- Someone called **M.** once left him.
- Clocks stop at **7:12**. Your room number is **712**.

### His voice, for reference

> **Hanne Corrow, of Harrowmere.** Seeks instruction in astronomy.
> *Her father testified against me at the Accord. Accept the daughter. Give her the best room. It will grieve him more than any refusal.*

> *"Higher. Always higher. If the ceiling refuses me, I will teach it to be a floor."*

> *Safety from the sea in perpetuity: delivered. They are quite safe. Nothing will ever drown here again. — C.V.*

Write everything at that level: short, specific, dry, with the horror left for the reader to notice. Tell the story through notes, ledgers, rules, letters and rooms. No lectures.

### Leave these open

Never answer them, in the game or in your notes: what he found at the top, whether he is still there, how he ascended, his worst betrayal, who M. is, who he is waiting for, and what the other spire is.

---

## 6. Look and sound

- **Outside:** storm-dusk. A low amber sun under a slate sky; a ruined pilgrim valley with a broken road, graves, toppled statues, dead trees and aqueducts. Pale, rain-streaked, scorched Gothic stone. Colossal hooded figures flank bronze doors worked with a sun-disc. The place should show his menace as well as his scale. It shouldn't look clean.
- **The school:** a cathedral-sized library and laboratory. Dark wood, candlelight, brass globes and orreries, blue and gold banners, cold sun falling through tall windows, papers on the floor.
- **The hotel:** red carpet with a gold lattice, warm sconces, dark panelling, brass numbers, and stairs crossing a huge misty well at wrong angles.
- **His emblem:** a tall gilt crown over a smooth mask with dark eye slits, a green veil on either side, rust-red streaks running down like tears.
- **Contrast matters.** Some rooms are sunlit, some dim, some brilliant, some eerily ordinary. Don't make everything dark, and don't cover things in glowing runes.
- **Sound:** quiet. Wind, footsteps, settling stone, machinery, the faint ring of old magic, and real silence. Music is rare. No voice acting; echoes are text with sound.
- **Interface:** minimal, and always readable. Text sits on soft dark plates so it stays legible against bright sky and pale stone.

If the repository has a `references/` folder, those pictures are for mood only. Never use them as textures, backdrops or skyboxes, and don't copy them exactly.

---

## 7. Magic

You begin knowing nothing. Each discipline is taught by a text you read and a circle you sit in. Growth means understanding more, not hitting harder. A novice makes fire; a master understands the relationships that produce fire.

| Discipline | Main use | Second use |
|---|---|---|
| **Ignis** (flame and light) | Loose an ember that kindles what it strikes | A small light that follows you, or goes where you send it |
| **Manus** (telekinesis) | Lift, carry and set down loose objects | Push or throw; nudge a mechanism |
| **Vox** (resonance) | A pulse that reveals hidden writing, sounds tuned things and wakes echoes of old speech | Sense what kind of magic nearby objects answer to |
| **Gravitas** (the plumb line) | Aim at a *plumb plate* (dark slate with a brass compass rose) and that surface becomes your floor | Return to the ordinary down |

Later disciplines grow out of these: time, matter, space, chance, cause.

Spells send a general influence (heat, light, force, resonance, gravity) and objects decide how to answer it. Never script a spell for one particular puzzle prop. Fire spreads along anything that burns, weight is weight whatever supplies it, and light counts wherever it comes from. Magic should be fun to use when there is no puzzle. No mana bar.

---

## 8. Puzzle and danger rules

- Puzzles follow from consistent rules, never from guessing what the designer meant. Allow more than one solution where you can, and make failed attempts informative.
- Nothing can be lost or locked out for good. Important objects return home if dropped into nowhere, and solved puzzles stay solved.
- **Danger is rare** and belongs to particular floors. Most floors have none. Where it exists there is one kind, it is seen before it matters, care avoids it, and a discipline answers it.
- **No deaths and no game-over screens.** Failure sets you back a short way with a line of narration, and progress is kept.
- **No horror,** except possibly one late floor. Elsewhere, unease comes from things being wrong, not from threat. No jump scares.
- Each floor introduces an idea safely, uses it in combination with older ones, then ends with something that changes the floor and a view of what comes next.

---

## 9. The shape of the climb

Architecture starts out sensible and slowly stops being so: first a scholar's house, then places too large for the tower, then space that breaks its own rules, then something close to abstraction. A plain bedroom in the wrong place can be stronger than another glowing void.

| Section | What it is |
|---|---|
| **Prologue** | The Approach, the Vestibule, the Scholar's Wing, the Ascension Chamber |
| **The Lodging** | A grand hotel inside the tower. You return to it between sections, and it changes a little each time |
| **I. The Bargained Cities** | Seven floors, each a city he bought and kept like a room |
| **II. The Provost's House** | His workshops, his study, the table at Harrowmere rebuilt |
| **III. The Unlit Stair** | The one floor that may be frightening |
| **IV. The Other Spire** | The tower seen hanging point-down from the sky. Unexplained |

The seven cities are one section, not the whole tower. Each lost what it sold: the **Drowned Exchange** its voice, the **Greenwood** its time (always the same afternoon), the **Inverted Quarter** its ground, the **Glasshouse** its shadows, the **Bellfounders' Town** its rest, the **Salt Palace** its memory, **Harrowmere** its name.

Don't build all of this. Section 10 is the scope for now.

---

## 10. What to build, in order

These layouts worked before. Improve on them freely, but keep what each place is for.

**Milestone 0: the engine's spine.** One test room that proves the hard parts together: walk around, step through a portal into a differently lit place, walk up onto the ceiling, carry a crate, light a candle, and see a 17 km tower through the window. Include saving, the headless simulation tests, the screenshot tool and the performance overlay.

**Milestone 1: the Approach.** A valley you walk through towards the tower: the pilgrims' camp, the ruined road, the graves of those who waited, a toppled colossus, a roofless chapel, the monumental door standing ajar. Letters and inscriptions to find. This milestone is about scale and mood.

**Milestone 2: the Vestibule.** A sunlit Gothic hall with a chained statue. Learn Ignis. The Warm Gate needs three braziers: one in plain sight, one out of reach until fire is sent up a cord, one in a dark room behind a burnable tapestry.

**Milestone 3: the Scholar's Wing.** A library and laboratory. Seven lamps stand before a door, but the star chart shows one of the seven scratched out, so light only six. Learn Manus; raise a gate by loading weight onto its plate. Learn Vox; kindle a lamp and turn mirrors until its beam reaches the Eye.

**Milestone 4: the Ascension Chamber.** Restore the engine with all three disciplines ("Three fires to wake it. Three stones to steady it. One voice to tell it where."), then ride it much higher than the tower's outside allows. The ride is a minute or so of spectacle, and you can look around throughout: a sunlit forest where a wall should be, a hotel corridor whose lights go out one by one, an upside-down bedroom adrift in stars, a passage through cloud. It ends at the First Landing, over a sea of cloud with floating islands and another spire hanging point-down from the sky. There is one ordinary painted door there: 712. Its handle is warm.

**Milestone 5: the Lodging.** Specific, immaculate and lived-in: turned-down beds, hot soup, a waltz behind a door, everything ready for you. **Liminal, but not generic backrooms.** You wake into Room 712. The corridor outside loops, changing slightly each time round, until Vox finds the staff's hidden door where a lamp is missing. A service stair leads to the Atrium: a well of galleries and wrong-angled stairs, reception with its ledger and seven keys, a table laid for seven, and a chapel with pews on the walls and the font on the ceiling, where you learn Gravitas. The door to the first city is on a gallery built upside down under the roof.

**Milestone 6: the Drowned Exchange.** An old merchant port on a dry seabed. The sea still hangs overhead as a rippling silver ceiling, and fish drift through the streets. Nothing makes a sound, not even your feet. Free and ring three bells: burn the net off the first, carry the second back to its frame, walk a ceiling to the third. Then the vault opens and you read the Charter of Sale. The great bell rings by itself and the city hears it.
It is patrolled by **Auditors**: robed bronze figures over three metres tall, wearing his crowned mask with lamplight behind the eyes. They notice you slowly and visibly, turning to follow you before they act, and they politely escort trespassers back to the harbour. A Vox pulse sends them back to their ledgers for a few seconds.

Throughout: walk, sprint, jump, crouch, interact, choose and cast disciplines; autosave and manual save; a journal of what you've found; and a pause menu with settings for display mode, mouse sensitivity, inverted look, field of view, head bob, volume, graphics quality, text size and how dark the plates behind text are.

---

## 11. Mistakes from last time

I found every one of these by playing. Write automatic checks for as many as you can, and look for the rest in screenshots.

- Ruins, steps and statues floating above uneven ground.
- Walls missing at the edges of rooms, showing the void.
- A gap in a doorway you could squeeze through, into nothing.
- Pillars and benches standing in front of doors, stairs and wall lamps. Pillars you could walk through.
- Doors that didn't meet their hinges, and black holes above door frames.
- Panels and brackets sinking into walls or ground. A floor missing under a door between two areas, and a stray slab cutting across a staircase.
- An "examine" prompt that appeared nowhere near the thing it described.
- Signs too long for their plates, clipping into the wall, or left floating when their door opened.
- A chandelier rope attached to nothing. Flat panels behind statues.
- A puzzle in a room too dark to understand, and one that couldn't be solved at all.
- Subtitles unreadable against bright scenery.
- Statues that were hard to recognise. An old city that looked modern. Important buildings that were plain blocks.

So, as standing rules: everything rests on something, hangs from something or is meant to float. Every room is sealed. Every opening is clear. Every solid thing is solid. Text always fits. Important buildings and figures get a recognisable silhouette first and surface detail second.

**Test each area by playing it.** A scripted player must finish it using the real controls: walking, aiming, casting and carrying. Setting puzzle flags directly proves nothing.

---

## 12. How to work

1. Check the machine, then confirm two things before building on them: that you can render a lit 3D scene without a window and save a picture of it, and that the same code compiles for Windows. If either fails, tell me what you found and what you suggest.
2. Write a short `CLAUDE.md` holding the ground rules, the commands and the standing rules above, so later sessions keep to them. This prompt belongs at `docs/BRIEF.md`; save it there if it isn't already.
3. Keep `README.md` (how to run, controls), `DEVELOPMENT.md` (how it works, current state, known problems, next steps) and `ASSET_CREDITS.md` short and true.
4. Work in small steps that leave the game running. Get something playable early and improve it. Don't write empty placeholder systems, and don't let scenery crowd out interaction.
5. Give me an easy way to play each milestone: a link to the Windows zip, and one line on how to run it.

**For this first session, do Milestones 0 and 1, then open a pull request and stop so I can play it.** Include the Windows zip, screenshots, what you tested and how, what you couldn't check, and what you'd like me to try. Later milestones go one at a time, the same way.

Your first priority: get me walking through that valley at dusk, looking up at a tower that never ends, on a game engine that is ours.
