# Metou — arcade kart racer

[![Rust](https://img.shields.io/badge/rust-1.100%2B-orange)](https://www.rust-lang.org/)
[![macroquad](https://img.shields.io/badge/macroquad-0.4-purple)](https://macroquad.rs/)
[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-blue)](LICENSE)

Metou is a Rust + [macroquad](https://macroquad.rs) arcade kart racer, started as a port of the
Godot 4 kart racer [GoKart](https://github.com/AgentiLoop/GoKart) and now growing its own
mechanics inspired by Mario Kart and Beach Buggy Racing. The port is the foundation: four
procedurally generated circuits, eight racers, Mario Kart 64–style items and physics, and
code-synthesized audio.

> **Status: early port.** The single-race loop is playable. Menus, most game modes, track
> hazards, presentation polish and online play are still being ported. See [TODO.md](TODO.md)
> for the parity backlog and [MECHANICS.md](MECHANICS.md) for the new Metou mechanics.

![Green Hills starting grid](shots/now.png)

*Current build: the starting grid on Green Hills.*

## Features

- **Four procedural circuits** — Green Hills, Sunset Speedway, Frosty Peaks and Dusty Canyon.
  Catmull-Rom control points are resampled into a closed track at 3 m spacing, with boost pads,
  item-box rows, water, ice, ramps and per-track colours.
- **Arcade kart physics** — acceleration, braking, eased steering, off-road grip, walls,
  kart-to-kart bumps, drift hop and mini-turbos, mushrooms/pad boosts, star, Boo, shrink,
  stall, slipstream and rubber-banded AI.
- **14 items** — mushrooms (single, triple, golden), bananas and bunches, green/red/blue
  shells, triple shells, star, lightning, fake item box and Boo, with a rank-weighted roulette.
- **Seven AI opponents** — pure-pursuit steering, corner-speed limiting, stuck recovery,
  item use and difficulty-scaled rubber-banding.
- **Race flow** — 3-2-1-GO countdown, rocket start and false-start stall, ordered checkpoints,
  lap timing, live ranking and finish detection.
- **Time Trial** — a solo run with a triple mushroom; saved records and ghosts are not ported yet.
- **HUD** — lap, race/lap time, speed, place, held item, countdown and finish banner.
- **Procedural sound** — every effect is synthesized as f32 samples and loaded as WAV bytes;
  `assets/go.wav` is the only prerendered clip. Music is not ported yet.
- **Deterministic QA paths** — fixed-step screenshot and self-test modes, with the self-test
  contract committed in `shots/selftest.json`.

Not ported yet: title/select/attract screens, course intro, pause menu, results boards, the full
Grand Prix cup, Time Trial records and ghosts, Battle mode, online play, Lakitu, traffic, trains,
moles, snowmen, penguins, roadside scenery, the minimap, kart effects, music and the original
GDScript test suite. The detailed list is in [TODO.md](TODO.md).

## Controls

| Key | Action |
| --- | --- |
| `W` / `↑` | Accelerate |
| `S` / `↓` | Brake / reverse |
| `A` `D` / `←` `→` | Steer |
| `Space` / `Shift` | Hop into a drift; release for a mini-turbo |
| `E` / `Enter` / `Ctrl` | Use the held item |
| `Q` / `Backspace` | Use the held item backwards |

Pause and Esc are **not implemented** in the current build; close the window to quit.

## Build and run

Requirements: a recent stable Rust toolchain (tested with 1.100) and a display server with
OpenGL. There is no engine to install — macroquad is a normal Cargo dependency.

```bash
cargo run                    # debug build, 1280x720 resizable window
cargo run --release          # release build (opt-level 2)
```

Run from the repository root: textures and sounds are resolved relative to the current working
directory.

Examples:

```bash
cargo run -- --time-trial --track 2 --engine 3 --laps 5 --no-audio
cargo run -- --screenshot shots/now.png       # render 120 fixed-dt frames, write a PNG, exit
cargo run -- --self-test shots/selftest.json  # run assertions, write JSON + a frame, exit
```

### CLI options

| Flag | Default | Meaning |
| --- | --- | --- |
| `--track N` | `0` | Track index, wrapping modulo 4 |
| `--engine N` | `2` | `0` 50cc, `1` 100cc, `2` 150cc, `3` Extra (mirrored) |
| `--difficulty N` | `1` | `0` Easy, `1` Medium, `2` Hard |
| `--laps N` | `3` | Lap count |
| `--weight N` | `1` | `0` Light, `1` Medium, `2` Heavy |
| `--time-trial` | off | Solo Time Trial |
| `--no-audio` | off | Disable audio |
| `--screenshot PATH` | — | Render 120 frames, export the last one, exit |
| `--self-test PATH` | — | Run the regression probe and write the JSON result |

Unknown flags are ignored and malformed numbers fall back to defaults.

## Project layout

```
src/main.rs     game loop, Game state, AI, race flow, rendering, HUD, CLI, self-test
src/kart.rs     kart physics and mode state machine
src/track.rs    track generator and spatial queries
src/tracks.rs   four-track catalog and layout builders
src/items.rs    item types, roulette, item holder, projectiles
src/audio.rs    sound synthesis and WAV playback
assets/         textures and the GO! clip
shots/          committed screenshot and self-test evidence
```

`AGENTS.md` documents the architecture, conventions and known gaps for contributors and coding
agents.

## Testing and QA

There is no `cargo test` suite yet. Verification currently means:

```bash
cargo check
cargo run -- --self-test shots/selftest.json
cargo run -- --screenshot shots/now.png
```

The self-test and screenshot paths still create a window, so they need a display server (or
Xvfb-like virtual display). The self-test also writes `/tmp/opencode/selftest-frame.png`
unconditionally; create that directory first if it does not exist.

## Roadmap

[TODO.md](TODO.md) lists the remaining parity work, grouped by milestone, with the crates that
are likely needed for persistence, audio, particles, netplay, testing and tooling.
[MECHANICS.md](MECHANICS.md) covers the new Metou mechanics, with quick wins and later work.

## License

Noncommercial and personal use is permitted under the
[PolyForm Noncommercial License 1.0.0](LICENSE). Commercial use, commercial versions and
redistribution for commercial purposes require a separate license, including royalty terms;
contact the maintainer through [GitHub](https://github.com/STIFLEUR390).

Metou is a derivative of the original Godot game **GoKart** by AgentiLoop.ai, also released
under the PolyForm Noncommercial License 1.0.0. The upstream attribution is reproduced in
[NOTICE](NOTICE). The original Godot project and its packed game data are not bundled here.

## Credits

- Original game, design and GDScript implementation: [AgentiLoop.ai](https://AgentiLoop.ai).
- Metou / Rust port: [STIFLEUR390](https://github.com/STIFLEUR390).
- [macroquad](https://github.com/not-fl3/macroquad) by Fedor Logachev and contributors.
