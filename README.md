# The Spire

A first-person game about climbing a tower. It is written in Rust on its own engine: the renderer, collision, physics, sound and interface are all in this repository.

**What there is so far:** the valley below the tower (the Approach), from the pass to the porter's desk inside the door, and a test room that shows the engine's harder tricks. The climb itself comes next.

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
| Left button | loose an ember (once you know how; for now, in the test room) |
| Right button or F | throw what you carry |
| J or Tab | journal of everything you have read |
| Esc or P | pause, settings |
| F5 | save (it also saves by itself as you go) |
| F11 or Alt+Enter | window or full screen |
| F3 | frame time and counts |
| F4 | write a short report and copy it, ready to paste |
| F12 | save a picture |

Saves, settings, logs, reports and pictures are in `%APPDATA%\TheSpire` (on Linux, `~/.local/share/the-spire`).

## Build it

Rust 1.100 or newer. On Linux you also need `libasound2-dev`, `libxkbcommon-x11-0` and a Vulkan driver.

```bash
cargo run --release -p spire
```

How it works is in [DEVELOPMENT.md](DEVELOPMENT.md). What was brought in from elsewhere is in [ASSET_CREDITS.md](ASSET_CREDITS.md).
