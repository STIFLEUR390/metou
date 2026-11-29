# Metou — arcade kart racer

[![Rust](https://img.shields.io/badge/rust-1.100%2B-orange)](https://www.rust-lang.org/)
[![macroquad](https://img.shields.io/badge/macroquad-0.4-purple)](https://macroquad.rs/)
[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-blue)](LICENSE)

Metou is a Rust + [macroquad](https://macroquad.rs) arcade kart racer, started as a port of the
Godot 4 kart racer [GoKart](https://github.com/AgentiLoop/GoKart) and now growing its own
mechanics inspired by Mario Kart and Beach Buggy Racing. The port is the foundation: four
procedurally generated circuits, eight racers, Mario Kart 64–style items and physics, and
code-synthesized audio.

> **Status: early port with a shell.** Title/select, course intro, pause, settings, remapping and
> gamepad support are in place; the single-race loop is playable. Grand Prix v1, Time Trial
> records/ghosts, Battle, track hazards, presentation polish and online play are still being ported.
> See [TODO.md](TODO.md) and [MECHANICS.md](MECHANICS.md).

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
- **Front-end shell** — title screen with attract demo, select screen with a generated map
  preview, three-cut course intro, pause menu, settings/remapping and gamepad support.
- **Race flow** — 3-2-1-GO countdown, rocket start and false-start stall, ordered checkpoints,
  lap timing, live ranking, finish lock and a race results board.
- **Grand Prix v1** — four-track cup, 9/6/3/1 points, rank-out/retry, final standings and trophy mark.
- **3D assets** — Blender-built kart with spinning/steering wheels, nine item models, five scenery
  props and eight hazard vehicles/creatures; a minimal glTF loader and `--model-viewer`.
- **Time Trial v1** — a solo 100cc run with a triple mushroom, no item boxes; top-five times,
  best lap and a translucent best-run ghost are persisted.
- **HUD** — lap, race/lap time, speed, place, held item, countdown and finish banner.
- **Procedural sound** — every effect is synthesized as f32 samples and loaded as WAV bytes;
  `assets/go.wav` is the only prerendered clip. Music is not ported yet.
- **Deterministic QA paths** — fixed-step screenshot and self-test modes, with the self-test
  contract committed in `shots/selftest.json`.

Not ported yet: live 3D course/kart previews, results boards, the full Grand Prix cup, Time
Trial records and ghosts, Battle mode, online play, Lakitu, traffic, trains, moles, snowmen,
penguins, roadside scenery, the minimap, kart effects, music and the full original test suite.
The detailed list is in [TODO.md](TODO.md).

## Controls

| Key | Action |
| --- | --- |
| `W` / `↑` | Accelerate |
| `S` / `↓` | Brake / reverse |
| `A` `D` / `←` `→` | Steer |
| `Space` / `Shift` | Hop into a drift; release for a mini-turbo |
| `E` / `Enter` / `Ctrl` | Use the held item |
| `Q` / `Backspace` | Use the held item backwards |
| `Enter` | Confirm in menus / start a race |
| `Esc` | Pause in a race; back/resume in menus |
| Arrows / `WASD` | Navigate menus |
| Gamepad | Left stick steer, triggers accelerate/brake, South item, East drift, Start pause |

The select screen persists course, laps, CPU, engine, kart, mode and key bindings. Battle and
Online are visible but locked until their epics land.

## Build and run

Requirements: a recent stable Rust toolchain (tested with 1.100), a display server with
OpenGL and the ALSA development files that macroquad's audio backend links against
(`alsa-lib-devel` on Fedora, `libasound2-dev` on Debian/Ubuntu). There is no engine to install —
macroquad is a normal Cargo dependency.

```bash
cargo run                    # title screen, 1280x720 resizable window
cargo run --release          # release build (opt-level 2)
```

Run from the repository root: textures and sounds are resolved relative to the current working
directory.

Examples:

```bash
cargo run -- --time-trial --track 2 --engine 3 --laps 5 --no-audio   # skips the menu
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
| `--grand-prix` | off | Four-race Grand Prix cup |
| `--no-audio` | off | Disable audio |
| `--verbose` | off | Log settings, gamepad and race transitions to stderr |
| `--model-viewer` | off | Orbit the `assets/models/kart_medium.glb` model and exit with Esc |
| `--screenshot PATH` | — | Render 120 frames, export the last one, exit |
| `--self-test PATH` | — | Run the regression probe and write the JSON result |

Race flags make the game skip the title/select screens and start directly. Unknown flags are
ignored and malformed numbers fall back to defaults.

## Project layout

```
src/main.rs     app state machine, game loop, Game state, AI, rendering, HUD, CLI, self-test
src/menu.rs     title/select/controls/pause overlays
src/input.rs    keyboard + gilrs gamepad input and bindings
src/save.rs     settings, config path and JSON persistence
src/records.rs  time-trial records and ghost samples
src/model.rs    minimal glTF/GLB mesh loader for macroquad
src/logging.rs  verbose logging
src/ui.rs       scale, panels, centered text, map previews
src/kart.rs     kart physics and mode state machine
src/track.rs    track generator and spatial queries
src/tracks.rs   four-track catalog and layout builders
src/items.rs    item types, roulette, item holder, projectiles
src/audio.rs    sound synthesis and WAV playback
src/lib.rs      library surface for unit tests and benchmarks
assets/         textures, the GO! clip and `models/` (GLB + Blender source)
tools/blender/  reproducible Blender build scripts
shots/          committed screenshot and self-test evidence
```

`AGENTS.md` documents the architecture, conventions and known gaps for contributors and coding
agents.

## Testing and QA

Verification currently means:

```bash
cargo check
cargo test
cargo clippy --all-targets
cargo bench --no-run
cargo run -- --self-test shots/selftest.json
cargo run -- --screenshot shots/now.png
```

CI runs the check/test/clippy jobs and an Xvfb self-test/screenshot job. The self-test and
screenshot paths still create a window, so they need a display server (or Xvfb). The self-test
also writes `/tmp/opencode/selftest-frame.png` unconditionally; create that directory first if it
does not exist.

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
