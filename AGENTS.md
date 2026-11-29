# Repository Guidelines

## Project Overview

Metou is a Rust + [macroquad](https://macroquad.rs) arcade kart racer, started as a port of the Godot
4.7.2 game **GoKart 0.0.2** and now growing its own mechanics. One binary, no engine: 4 tracks, 8 racers
(7 AI), Grand Prix and Time Trial, 14 items, drift mini-turbos, slipstream, rubber-banding, and
procedurally synthesized sound. Ported constants stay faithful to the original GDScript and comments
name the upstream script (`// kart_physics.gd`, `// items.gd`, …); new Metou mechanics may diverge and
are tracked in `MECHANICS.md`. `README.md` is the user-facing intro, this file covers contributor/agent
internals, and `TODO.md` is the parity backlog.

## Architecture & Data Flow

Everything mutable lives in one `Game` struct (`src/main.rs`). The front-end state machine is in `main.rs` + `menu.rs`; per frame:

```mermaid
flowchart LR
  IN["InputHub::poll()<br/>KartInput"] --> UP["Game::update(dt, input, play_sfx)"]
  AI["AiDriver::decide()<br/>×7"] --> UP
  UP --> SURF["TrackData queries<br/>nearest_index / is_on_road / in_water / pad_at"]
  SURF --> STEP["KartPhysics::step() → yaw<br/>events set as ev_* flags"]
  STEP --> INT["integrate Kart.pos<br/>walls, ramps, bumps, rescue"]
  INT --> ITEMS["item boxes → ItemHolder::update<br/>usable items → Projectile"]
  ITEMS --> RANK["Ranking::progress/order<br/>rubber band, finish"]
  RANK --> REN["Game::render() 3D"]
  RANK --> HUD["Game::hud() 2D"]
```

- **`src/main.rs`** owns the loop, CLI, race state, AI, item use, ranking, rendering and HUD. It knows every other module.
- **`src/kart.rs`** is a self-contained physics/mode state machine. `KartPhysics::step(delta, throttle, brake, steer, drift) -> yaw`
  (`kart.rs:184`) mutates speed/drift/boost/timers and sets **event flags** (`ev_drift_started`, `ev_boost_started`, …).
  `Game::update` turns those flags into an `events` list in its kart pass (`main.rs:329-341`), then plays it once at
  the end (`main.rs:433`) when `play_sfx` is true. Add a new effect by adding a flag, setting it where the state
  changes, and consuming it in `update` — never call audio from `KartPhysics`.
- **`src/track.rs`** generates closed circuits: Catmull-Rom control points → uniform resample at `spacing = 3.0` m
  (`TrackData::new`, `track.rs:91`) → `points`/`tangents`, boost pads, item-box rows, hazards, water/ice spans, ramps.
  All placement specs are **fractions of lap length** (`[0.42, -3.0]` = 42 % along, 3 m right of center).
- **`src/tracks.rs`** is a static catalog: 4 `TrackInfo` entries plus per-track `TrackLayout` builders.
- **`src/items.rs`** holds the `ItemType` enum (15 variants), rank-weighted `roll`, `ItemHolder` (roulette/charges/golden),
  and `Projectile` (banana, fake box, green/red/blue shells).
- **`src/audio.rs`** synthesizes every effect as f32 samples → hand-built WAV bytes → `load_sound_from_bytes`.
  `assets/go.wav` is the only prerendered clip.

**Coordinate & unit conventions** (do not mix): world is the XZ plane, +Y up, meters and seconds. Heading
`0` faces `-Z`; `forward = (-sin h, 0, -cos h)`, `right = (-t.z, 0, t.x)`. HUD multiplies m/s by 3.6.
Lap positions are `(lap * count + nearest_index)`; `Ranking::progress` accepts a fractional index in `[-0.5, 0.5]`.
Unfinished racers use `finish_time < 0`.

**Determinism**: no `rand` crate. Fixed xorshift PRNGs — `Game::rng = 0x12345678`, `ItemHolder::rng_state = 1000 + slot`.
Capture and self-test paths use a fixed `dt = 1/60`; the interactive loop clamps `get_frame_time()` to 50 ms.
Keep new gameplay randomness on these stateful generators; never use `macroquad::rand`.

## Key Directories

| Path | Purpose |
| --- | --- |
| `src/` | Game code: `main.rs` (loop/state machine), `menu.rs`, `input.rs`, `save.rs`, `records.rs`, `model.rs`, `logging.rs`, `ui.rs`, plus the six simulation modules and `lib.rs` for tests/benches. |
| `assets/` | Runtime textures/audio plus `models/` (GLB + Blender source + concept reference). Missing textures fail silently (`.ok()`); a missing GLB falls back to the box kart. `tests/assets.rs` enforces geometry, scale and orientation for every shipped GLB. |
| `tools/blender/` | Reproducible `build_*.py` scripts; run through Blender MCP or `blender --background --python`. |
| `shots/` | Committed visual/behavior evidence: `now.png` (screenshot), `selftest.json` (self-test contract). |
| `target/` | Cargo output. **Ignored by git**; never commit build artifacts. |

## Development Commands

```bash
cargo check                                  # baseline: 0 errors, 0 warnings
cargo test                                   # unit tests (save/track/kart/items/ranking)
cargo clippy --all-targets                   # warnings are allowed; CI runs this
cargo bench --no-run                         # compile the criterion bench
cargo build                                  # debug binary at target/debug/metou
cargo run                                    # title screen, 1280×720 resizable window
cargo run --release                          # opt-level 2
cargo run -- --time-trial --track 2 --engine 3 --laps 5 --no-audio
cargo run -- --screenshot shots/now.png      # render 120 fixed-dt frames, export PNG, exit
cargo run -- --self-test shots/selftest.json # run assertions, write JSON + /tmp/opencode/selftest-frame.png
cargo run -- --model-viewer                # inspect assets/models/*.glb
```

CLI flags (`parse_cli`): `--screenshot PATH`, `--self-test PATH`, `--time-trial`, `--grand-prix`,
`--track N` (wraps modulo the track count, currently 4), `--engine N` (0=50cc, 1=100cc, 2=150cc, 3=Extra/mirrored),
`--difficulty N` (0=Easy, 1=Medium, 2=Hard), `--laps N`, `--weight N` (0=LIGHT, 1=MEDIUM, 2=HEAVY), `--no-audio`,
`--verbose`. Race flags set `direct = true` and skip the title/select screens. Defaults are `--track 0 --engine 2
--difficulty 1 --laps 3 --weight 1`. Unknown flags are ignored; malformed numbers fall back to defaults.

Gotchas:
- A real display server is required (miniquad GL). Both `--screenshot` and `--self-test` still create a window and
  call `get_screen_data()`.
- `run_self_test` writes `/tmp/opencode/selftest-frame.png` **unconditionally**; create that directory or the export
  fails silently (`let _ =`).
- `Game::new` is always called with `with_graphics = true`; the `false` branch exists but is unreachable.
- Interactive settings live in the platform config dir (`~/.config/metou/settings.json` on Linux) and are saved on
  start/remap. `--screenshot`/`--self-test` bypass the menu and use fixed CLI settings.
- Audio is skipped automatically in capture/self-test mode (`!capture_mode && !no_audio`).

## Code Conventions & Common Patterns

- **Dense, non-idiomatic style is intentional**: multiple statements per line, `let`-chains, `use macroquad::prelude::*`.
  Edition 2021, stable Rust 1.100.0. Match the surrounding density; do not reformat.
- **Module pattern**: simulation modules (`track`, `tracks`, `kart`, `items`, `audio`) plus shell modules (`save`,
  `logging`, `input`, `ui`, `menu`) declared in `main.rs`; cross-module imports use `crate::…`. Only `main.rs`
  orchestrates `Game`; leaf modules never reference it. `lib.rs` exposes the simulation modules for tests/benches.
- **Naming**: `SCREAMING_SNAKE_CASE` for tuned constants ported from GDScript (`MUSHROOM_BOOST_TIME`, `AI_SPECS`,
  `GRID_SLOTS`); `PascalCase` types; predicates `is_*` / `is_*_active`; mutators `apply_*`; projectile factories
  `Projectile::make_*`; geometry `*_at(i)`, `*_of(i)`; per-frame event flags prefixed `ev_`.
- **Port traceability**: keep the `// <upstream>.gd` comments. Public tuning constants belong in the module header with
  the source named; local constants live inside `impl` blocks (e.g. `AiDriver::STUCK_TIME`).
- **Error handling**: the frame loop is infallible by design — optional assets via `.ok()`, parse failures via
  `unwrap_or(default)`, ordering via `partial_cmp(...).unwrap_or(Equal)`. Settings I/O returns `SaveError` at the
  boundary (`save.rs`) and is logged; the only `expect` left is the self-test JSON write. Do not introduce `Result`
  plumbing into the frame loop.
- **State ownership**: each behavior owns its timers (`RaceStart`, `LapTracker`, `ItemHolder`, `KartPhysics`).
  `Game::update` is a long imperative sequence of passes: inputs → surfaces → per-kart physics → bumps → boxes → items →
  projectiles → draft → rubber band → ranking → finish. Add new mechanics as a pass in that order, not inside render.
- **Borrow discipline**: clone cheap handles (`k.driver.clone()`, `self.karts[0].clone()`) instead of restructuring;
  `render`/`hud` take `&self` plus a kart snapshot.
- **Rendering**: road and ground `Mesh` are built once (`build_road_mesh`, `build_ground_mesh`) and drawn with
  `draw_mesh`; karts are boxes/spheres (`draw_box_rot`/`draw_cylinder_rot` are simplified wrappers that ignore heading);
  HUD uses `set_default_camera()` + `draw_text` with `measure_text` for centering. No sprite batching/atlas layer.
- **Math helpers are duplicated per module on purpose** (`lerp`/`move_toward` in `kart.rs:241-244`, `lerp` in
  `audio.rs:25`, `main.rs` for vectors). Keep them local; do not centralize into a `util` module without a real need.
- **Two `angle` idioms**: `wrapf` + `lerp_angle` for steering/headings; `atan2(-dx, -dz)` to convert direction → heading.

## Known Port Gaps

See `TODO.md` for the full parity backlog. Grand Prix v1 now advances four tracks, awards 9/6/3/1,
rank-outs/retries and shows the cup table; grid carry-over (`order`) and trophy art remain.
`lakitu_*` timers and `item_boxes_respawn` are unused. `Game::render`'s `cam_target` and `hud`'s
`sfx_on` args are unused.

## Runtime/Tooling Preferences

- **Toolchain**: stable Rust / Cargo only; no `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, Makefile or
  justfile. CI lives in `.github/workflows/ci.yml` and runs check/test/clippy + an Xvfb self-test job. `cargo fmt` is
  not part of the workflow — do not reformat the codebase.
- **Dependencies**: `macroquad`, `miniquad`, `serde`, `serde_json`, `directories`, `gilrs`, `gltf`; `criterion` is
  a dev dependency. Adding another dependency is a design change: prefer the std/macroquad primitives already in use.
- **`macroquad` API only** for platform/IO (`load_texture`, `load_sound_from_bytes`, `get_screen_data`, `export_png`).
  Keep the code portable to macroquad's other targets; no OS-specific `cfg` code exists today.
- **Git hygiene**: the public history contains source, assets, `shots/` and docs only. `.gitignore` excludes
  `/target/`, `/tools/gdre*` and `/original.pck`. Never run `git add -A` / `git add .`; stage explicit paths,
  and never commit build artifacts or reference binaries.
- **Warning baseline is 0.** `dead_code` is allowed at both crate roots because ported API and parity constants
  (`items.rs` lock ranges, `kart.rs` pitch helpers, `RaceStart` fields) are kept ahead of their mechanics; delete an
  item if it stops being part of the port. `cargo check` must stay at 0 errors and 0 warnings.
- **Runtime assets are resolved relative to the process CWD**, so run from the repo root (`cargo run` does this).

## Task Tracking (Kaneo)

Work is tracked in the self-hosted Kaneo MCP (`tools.kaneo.*`).

- Workspace: **Aplix** — `GAiYlKA3Nr2yEh3Ea40IY0f0tvK4rjQ0`
- Project: **Metou** — `svcichvnqjeublkbbudhmosd` (slug `MET`)
- Columns: `to-do`, `in-progress`, `in-review`, `done`
- Epics: `M0`–`M15`. Create a task with `create_task`, then attach it to its epic with
  `create_task_relation({ relationType: "subtask" })`. Do not duplicate an existing ticket;
  search/list first.
- Keep statuses current: move a ticket to `in-progress` when starting, `in-review` when code is
  ready, `done` only after tests/self-test pass. Update the epic when all its children are done.

| Epic | Ticket | Task ID |
| --- | --- | --- |
| M0 Foundations | MET-3 | `qog13ulfjdptxyn0ep6ji0s7` |
| M1 Product shell | MET-11 | `ea2z3c5oz8u073lecl6wv956` |
| M2 Race flow/HUD | MET-20 | `bwt66p33h2qvhvccw985mvib` |
| M3 Grand Prix | MET-28 | `sgrzolh237vmdvy13q6c61tz` |
| M4 Time Trial | MET-35 | `xf7z3bmhzyrmsz0qvw6ec93u` |
| M5 Battle | MET-43 | `qj6gi9srs27f1r40f5sgwrvs` |
| M6 Hazards | MET-52 | `p5s9n8g5dicyy9pfuquczr8b` |
| M7 AI/gameplay | MET-63 | `yjlsj42pe8wj1xwz6mzmnkdj` |
| M8 Items/combat | MET-73 | `jrus86k10jx919anxy44pmnv` |
| M9 Quick wins | MET-83 | `x9mx84asbqsnpvlfew2oge3l` |
| M10 Long-term | MET-100 | `wzka4zcrod52v64m2a3l9a8y` |
| M11 Audio | MET-111 | `ko3q9vzi74l80lg1tsynfyca` |
| M12 Visuals | MET-120 | `o062l687b1u40769hnmx84pp` |
| M13 Online | MET-130 | `p1pwitpyiy48mkotnexkukic` |
| M14 QA/perf | MET-139 | `kd4b8obatvxfk7uznkj2n08p` |
| M15 Release | MET-148 | `yu0qxmejko6vv47k957f7je4` |

## Testing & QA

- **Unit tests exist** for settings, track resampling, kart physics, items and ranking (`cargo test`). CI runs them
  plus the runtime probes below. There is no integration suite yet; do not overstate coverage.
- **Self-test** (`run_self_test`) is the regression harness: it runs 220 frames of countdown, 120 frames of throttle,
  force-gives a mushroom, asserts a boost/speed increase, checks the settings JSON round-trip, then renders one frame
  and writes the step JSON. The contract is `{"version":1,"steps":[{step,passed,detail}]}` with steps `move`, `act`,
  `hud`, `save`.
  Run `cargo run -- --self-test shots/selftest.json` and diff against the committed file.
- **Screenshot QA**: `cargo run -- --screenshot shots/now.png` renders exactly 120 frames at `1/60` s with audio off.
  Use it to prove rendering changes; compare `shots/now.png`.
- **Manual smoke test**: drive with `W/S` (or ↑/↓), `A/D` (or ←/→), `Space`/`Shift` drift, `E`/`Enter`/`Ctrl` item,
  `Q`/`Backspace` item backwards. Check the HUD lap/time/speed/place/item and the countdown → GO transition.
  Esc opens the pause menu (CONTINUE / RETRY / COURSE CHANGE / QUIT); Esc again resumes. The title/select screens
  use arrows/WASD to navigate and Enter to confirm.
- **When changing behavior**, keep determinism: fixed seeds, fixed `dt` in capture paths, and no wall-clock input in
  `Game::update`. New assertions should extend the step schema in `shots/selftest.json` rather than replacing it.
