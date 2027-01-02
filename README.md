# The Spire

A first-person game about climbing a tower. It is written in Rust on its own engine: the renderer, collision, physics, sound and interface are all in this repository.

**What there is so far:** the valley below the tower, the first floor, the Lodging, and the first two of the seven cities. You walk down to the door, learn three disciplines in the Vestibule and the Scholar's Wing (fire, the unseen hand, and the voice), and wake the lift. At the top is a painted door, number 712, and behind it a hotel where everything has been got ready for you and the corridor comes back to where it began. There you learn a fourth: which way is down. Past its last door is the Drowned Exchange, a harbour with the sea for a sky, where nothing has made a sound since the city sold its voice, and where tall bronze gentlemen will see you out if they catch you looking. It has three bells. A boat goes from the top of it to the Greenwood, a beech wood in autumn that sold its evenings and has been in the middle of the same gale ever since. Everything there was stopped half-way through something: a wave, a tree, a landslide, a bolt of lightning, a fair. Touch it and it finishes; touch it again and it goes back. It ends, for now, at the bottom of a well. A scripted player who knows every answer gets there in about thirty minutes; people take longer. There is also a test room that shows the engine's harder tricks, and *The Greenwood* has a line of its own on the title menu, with a save of its own, for going straight there.

![The library](docs/pictures/5-the-library.jpg)

![The Atrium of the Lodging](docs/pictures/11-the-atrium.jpg)

![The harbour of the Drowned Exchange](docs/pictures/13-the-drowned-exchange.jpg)

![The town in the Greenwood, at four in the afternoon](docs/pictures/14-the-greenwood.jpg)

## Play on Windows

Get `TheSpire-windows` from the newest run of the [Windows workflow](../../actions/workflows/windows.yml), unpack it, and double-click **The Spire.exe**.

The program isn't signed, so Windows may say "Windows protected your PC" the first time. Choose **More info**, then **Run anyway**.

If the picture is wrong or it won't start, try `"The Spire.exe" --graphics=dx12`. It normally uses Vulkan first and DirectX 12 second.

## Controls

| | |
|---|---|
| W A S D, mouse | walk, look |
| Shift, Space, Ctrl or C | run, jump, crouch |
| E | read, take, set down, use |
| Left button | use the discipline in hand: loose an ember, take hold or let go, sing, make the slate you look at your floor |
| Right button or F | its other use: call and send a light, push, ask what things answer to, stand upright again. Throws what you carry in your hands |
| 1 2 3 4, or Q | choose a discipline, once you know more than one |
| Wheel | nearer and farther, while the unseen hand holds something |
| J or Tab | journal of everything you have read |
| Esc or P | pause, settings |
| F5 | save (it also saves by itself as you go) |
| F11 or Alt+Enter | window or full screen |
| F3 | frame time and counts |
| F4 | write a short report and copy it, ready to paste |
| F12 | save a picture |

Each time you play, the game writes a file called `performance`, with the date and time, beside `The Spire.exe`. It says how smoothly the game ran in each place, and where it was slowest. It names your graphics card and settings, nothing about you, and it is never sent anywhere: that is up to you. If the game may not write there, the file goes with the saves.

Saves, settings, logs, reports and pictures are in `%APPDATA%\TheSpire` (on Linux, `~/.local/share/the-spire`).

## Build it

Rust 1.100 or newer. On Linux you also need `libasound2-dev`, `libxkbcommon-x11-0` and a Vulkan driver.

```bash
cargo run --release -p spire
```

How it works is in [DEVELOPMENT.md](DEVELOPMENT.md). What was brought in from elsewhere is in [ASSET_CREDITS.md](ASSET_CREDITS.md).
