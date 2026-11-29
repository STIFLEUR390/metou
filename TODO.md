# Metou — Roadmap

This file tracks the work needed to reach parity with the original Godot 4 project
(`GoKart 0.0.2`) and then grow Metou's own mechanics. The current Rust build is a playable
single-race slice; the original is a complete game with menus, cups, battle mode, ghosts,
hazards and online play. New mechanics are analysed in [MECHANICS.md](MECHANICS.md).

Upstream references below are GDScript filenames in the original Godot project. Keep the
existing `// <upstream>.gd` comments when porting so behaviour stays traceable.

## Current baseline

- Front-end shell: title/attract, select, course intro, pause, settings/remap, gamepad.
- Four tracks, eight racers (seven AI), 50/100/150cc and mirrored Extra class.
- Arcade physics: drift/mini-turbo, boost, star, Boo, shrink, stall, slipstream, bumps,
  off-road, ice grip, ramps, water rescue.
- Items: 14 types, rank-weighted roulette, banana/fake-box/shell projectiles.
- Race flow: countdown, rocket/false start, checkpoints, lap timing, ranking, finish.
- Time Trial: solo 100cc run, triple mushroom, no item boxes, saved top-five/best lap and ghost replay (v1).
- HUD: lap, time, speed, place, item, countdown, finish.
- Procedural sound effects; one prerendered `go.wav`.
- CI, unit tests, benchmark harness, fixed-step screenshot and self-test probes.

## M1 — Product shell

- [x] **Title screen and attract demo (v1)** (`scripts/menu.gd`, `scripts/attract.gd`):
      logo, PRESS ENTER, CPU demo laps behind it. Remaining: camera hopping and 15 s course rotation.
- [x] **Select screen (v1)**: course list, generated map preview, blurb, laps, CPU,
      engine, kart, mode and controls rows. Remaining: live 3D course picture and kart portrait.
- [x] **Course intro** (`scripts/course_intro.gd`): three fly-over cuts, name card, HUD hidden
      until the intro ends, Enter/throttle skip.
- [x] **Pause menu** (`scripts/pause_menu.gd`): freeze the simulation and clock, CONTINUE /
      RETRY / COURSE CHANGE / QUIT, Esc resume.
- [x] **Race results board (v1)** (`scripts/race_results.gd`, HUD): race rows, times,
      highlighted player, Enter retry. Remaining: GP/TT/Battle variants, animation and trophy.
- [x] **Mode selection and routing (v1)**: Single Race, Grand Prix and Time Trial start;
      Battle and Online are selectable but explicitly locked until their epics land.
- [x] **Input parity (v1)**: menu cursor, gilrs gamepad, dead zones and keyboard remapping.
- [x] **Responsive UI (v1)**: UI scale, 4x MSAA and scaled HUD/menu.
- [x] **Persist settings**: player name, last mode/class/track, audio volumes and controls in
      the platform config dir.

### In-race presentation (v1)

- [x] Race HUD panels, place/speed, minimap, item window and drawn item icons.
- [x] 3D start gate and countdown lamps; false-start text.
- [x] Finish input lock and results board.
- [ ] Lakitu LAP/FINAL/REVERSE 3D signs (tracked in M7).
- [ ] GP/TT/Battle results variants and animated rows.

## M2 — Game modes

### Grand Prix

- [x] Advance the cup through all four tracks instead of one race.
- [x] Award Mario Kart 64 points (9 / 6 / 3 / 1) after each race.
- [x] Keep standings in `totals` / `race_index`; render the race points and final cup table.
- [x] Implement rank-out: 5th or worse scores nothing and retries the same race.
- [ ] Carry finishing order into the next race's grid; player starts 8th only in race 1. (`order` still unused)
- [x] Trophy presentation and cup completion state (v1 text/mark).

### Time Trial

- [x] Save the five best times and best lap per track (`scripts/time_trial.gd`).
- [x] Record position/heading samples for the fastest run (`scripts/ghost_recording.gd`).
- [x] Replay the ghost as a translucent, non-colliding box (`scripts/ghost_kart.gd`); a real kart model is later.
- [x] Disable item boxes and opponent karts in Time Trial; keep the triple mushroom and 100cc.
- [x] Load the ghost on the next attempt. Remaining: live split deltas.

### Battle

- [ ] Three arenas: Big Donut, Block Fort, Skyscraper (`scripts/arena_data.gd`, `arena.gd`).
- [ ] Three balloons per kart, balloon pop rules, fall/hit/star/bump interactions
      (`scripts/battle.gd`, `balloons.gd`).
- [ ] Mini Bomb Kart after losing all balloons, including its ram/explosion rule.
- [ ] Battle-only item pool and arena item boxes.
- [ ] Battle AI: hunt boxes, chase targets, navigate arena walls and hazards
      (`scripts/battle_ai.gd`).
- [ ] Battle results verdict and menu route (`scripts/battle_main.gd`).

### Online

- [ ] Lobby protocol and room codes (`website/src/lobby.js`).
- [ ] WebSocket signaling and WebRTC full mesh (`scripts/net.gd`, `online_lobby.gd`).
- [ ] Host/READY/GO handshake and synchronised countdown.
- [ ] Send local kart state at ~30 Hz; interpolate remote karts 0.1 s in the past.
- [ ] Replicate items and hit decisions; let each client own its own hits.
- [ ] Name tags above karts and lobby roster.
- [ ] Finish-time reporting, disconnect/leave messages and results board.
- [ ] Public STUN configuration; document the no-TURN limitation.
- [ ] Cross-platform smoke tests for Linux, macOS and Windows builds.

## M3 — Track and environment parity

- [ ] **Traffic on Sunset Speedway** (`scripts/traffic.gd`, `highway.gd`): cars, buses,
      trucks and tankers in two lanes, 50cc/150cc speeds, oncoming traffic in Extra, AI
      lane weaving, collision launch, minimap dots.
- [ ] **Train and railway on Dusty Canyon** (`scripts/train.gd`, `railway.gd`): rail loop,
      two level crossings, two trains, flashing crossbucks, bell, AI wait, collision launch,
      minimap rail.
- [ ] **Monty Moles on Green Hills** (`scripts/moles.gd`, `molehills.gd`): timed pop-up
      groups, shell knock-away, Star bowl-over, AI gap choice, minimap dots.
- [ ] **Snowmen on Frosty Peaks** (`scripts/snowmen.gd`, `snowfield.gd`): thirteen snowmen,
      burst/regrow, shell smash, AI row weaving, minimap dots.
- [ ] **Penguins on Frosty Peaks** (`scripts/penguins.gd`, `rookery.gd`): edge-to-edge
      waddle/slide loops, push-spin hit, shell bowl-over, AI edge avoidance, minimap dots.
- [ ] **Roadside scenery** (`scripts/scenery.gd`, `scenery_props.gd`): per-track prop sets,
      deterministic placement, mirroring, MultiMesh batching, attract/course-picture use.
- [ ] **Ice visuals**: pale glossy ice ribbon over the existing grip/slide physics
      (`scripts/track.gd`).
- [ ] **Minimap** (`scripts/minimap.gd`): route, player dot, start tick, hazards, rail.
- [ ] **Track dressing parity**: start gate/banner, walls, water edges, boosts, item-box rows.
- [ ] **Mirror-mode audit**: every pad, hazard, wall, prop and camera offset flipped exactly.

## M4 — Gameplay parity

- [ ] **Lakitu** (`scripts/lakitu.gd`): start signal lamps, LAP/FINAL LAP sign, checkered
      flag, wrong-way REVERSE sign, rescue lift/carry/drop animation and sounds.
- [ ] **AI parity** (`scripts/ai_driver.gd`): hazard dodging, wait at crossings, full
      corner-speed model, item use both forward and backward, target selection.
- [ ] **Item edge cases**: golden mushroom timing, banana-bunch trail, orbiting triple shells,
      shell blocking, blue-shell blast, lightning bolt visuals, Boo theft animation.
- [ ] **Backward item use for AI**: shells at tailgaters, bananas/fake boxes at rivals ahead.
- [ ] **Bump parity**: mass ratios, closing speed, cooldown, speed retention and shove.
- [ ] **Start polish**: rocket-start window feedback, false-start smoke/burnout audio.
- [ ] **Kart model** (`scripts/kart_model.gd`): steering front wheels, spinning wheels,
      class-dependent size, body pitch on ramps/landing.
- [ ] **Visual effects** (`scripts/kart_effects.gd`): drift sparks/smoke colours, boost flames,
      tire trails, speed lines, landing dust, star/ghost/shrink visual states.
- [ ] **3D signs** (`scripts/ui_style.gd`): START/FINISH boards and Lakitu signs in the shared
      gold/cream style.
- [ ] **Remove or wire dead scaffolding**: `cam_target`, `sfx_on`, `lakitu_*` timers,
      `item_boxes_respawn`, `grand_prix` field.

## M5 — Presentation and audio

- [ ] **Engine loop** with pitch following speed; tire screech while drifting.
- [ ] **Positional AI engine hum** (`scripts/ai_engine_audio.gd`).
- [ ] **Course music** (`scripts/music.gd`): one loop per track, battle loop, start at GO.
- [ ] **Music states**: Final Lap jingle and faster tempo, Star theme, finish fanfare by place.
- [ ] **Menu audio** (`scripts/menu_audio.gd`): title/select tunes, cursor ticks, enter chime,
      cross-fades.
- [ ] **Missing SFX**: crossing bell, train crash, burnout, explosion, lightning, splash,
      item block clink, results ticks.
- [ ] **Item icons** (`scripts/item_icon.gd`): all 14 drawn without textures.
- [ ] **HUD restyle** (`scripts/ui_style.gd`): rounded font, gold/cream text, drop shadows,
      item window, countdown/finish signs, no black outlines.
- [ ] **Shaders**: logo gradient and any track/sky effects from `shaders/`.
- [ ] **Camera work**: attract camera, course fly-over, battle camera, finish orbit.

## M6 — Engineering and quality

- [ ] **Port the GDScript test suite** from the original `tests/` directory, starting with
      physics, items, ranking, lap tracking, Grand Prix and AI.
- [ ] **Unit tests** for `KartPhysics`, `TrackData`, `Ranking`, `LapTracker`, `ItemHolder`,
      `Projectile` and the CLI parser.
- [ ] **Property tests** for track resampling, ranking monotonicity and checkpoint ordering.
- [ ] **Snapshot tests** for generated tracks/meshes and self-test JSON.
- [ ] **CI** (GitHub Actions): `cargo check`, `cargo test`, clippy, release build; headless
      Xvfb job for the screenshot/self-test probes.
- [ ] **Headless/offscreen mode** so QA does not require a real display server.
- [ ] **Benchmarks** for track generation, AI decisions and projectile collision.
- [ ] **Profiling pass** on an 8-kart race; establish a frame-time budget.
- [ ] **Logging and diagnostics** behind a verbosity flag; no logging in the hot loop by default.
- [ ] **Error handling at I/O boundaries** only: settings, records, ghosts, screenshots.
- [ ] **Module split** as the port grows: menu, race, battle, net, save, render.
- [ ] **Release packaging** for Linux, macOS and Windows; embed or ship assets correctly.
- [ ] **Documentation**: controls, CLI, save locations, architecture and screenshots.
- [ ] **Asset provenance/licensing audit** before distributing binaries.

## Libraries to consider

The current core deliberately has only two dependencies (`macroquad`, `miniquad`) and a
deterministic xorshift RNG. Keep the simulation core dependency-free; add crates at the edges
where they remove real work.

| Need | Crate | Why | When |
| --- | --- | --- | --- |
| Save files, settings, records, ghost metadata | `serde` + `serde_json` or `ron` | Typed, versionable formats; the self-test JSON can stay hand-built | M1 |
| Cross-platform user-data directory | `directories` | Correct save path for Linux/macOS/Windows | M1 |
| Gamepad support | `gilrs` | Macroquad's gamepad support is limited; SDL-compatible mappings | M1 |
| Music, mixing, ducking, spatial audio | `kira` | Course loops, Star ducking, positional AI engines; `macroquad::audio` is one-shot oriented | M5 |
| Particle effects | `macroquad-particles` | Drift smoke, boost flames, dust, sparks without a custom system | M5 |
| Compact ghost/replay payloads | `postcard` or `bincode` | Smaller and faster than JSON for per-frame samples; needs `serde` | M2 |
| WebRTC peer-to-peer mesh | `matchbox_socket` | Matches the original full-mesh design; handles signaling and data channels | M6 |
| Lobby WebSocket | `tokio-tungstenite` (or the transport shipped by `matchbox`) | Room join and SDP/ICE exchange | M6 |
| Async runtime (only if needed) | `tokio` | Networking and timers; keep the game loop synchronous and poll the socket | M6 |
| Structured logging | `tracing` + `tracing-subscriber` | Diagnose race/AI/net issues without `println!` spam | M6 |
| CLI parsing | `clap` | Replace the hand-written parser once flags grow | Optional |
| Error types at boundaries | `thiserror` (and `anyhow` in the binary) | Readable config/save/net errors without touching the frame loop | Optional |
| Seeded gameplay/visual randomness | `rand` + `rand_chacha` | Reproducible seeds and better distributions than the hand-rolled xorshift | Only if needed |
| Benchmarks | `criterion` (dev) | Track generation, AI, collision, ranking | M6 |
| Property tests | `proptest` (dev) | Invariants for ranking, laps, resampling, geometry | M6 |
| Snapshot tests | `insta` (dev) | Track layouts, meshes and self-test output | M6 |

Already available transitively through `macroquad`: `glam` (math), `image` (PNG decoding),
`fontdue` (font rasterization). Do not add direct duplicates unless a concrete API gap appears.

### Notes

- Keep gameplay determinism: fixed `dt` in capture/self-test paths, fixed seeds, no wall-clock
  input in `Game::update`.
- Prefer the standard library or an existing macroquad primitive before adding a crate.
- Avoid an ECS or a second renderer: the port is intentionally a small, direct macroquad game.
- Network code should be feature-gated and must never block the render loop.
- Any new dependency is a design decision; record why it was added.


## 3D assets

- [x] Minimal glTF loader and `--model-viewer`.
- [x] Kart model + generated concept sheet + editable Blender source.
- [x] First five item models + generated item concept sheet.
- [x] Item boxes/bananas/green shells/fake boxes use the new models.
- [x] Separate wheel/steering nodes and spin/steer animation.
- [x] Model the remaining item variants (red/blue shells, star, lightning, Boo).
- [x] Model the first five track props (tree, rock, barn, cactus, lamp).
- [x] Place deterministic scenery outside the walls on all four tracks.
- [x] Model and place the remaining hazards (traffic, train, moles, snowmen, penguins).
- [x] Add scale/orientation/material checks to CI (`tests/assets.rs`).
