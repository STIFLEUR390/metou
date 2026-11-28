# Metou — mechanics research

Metou starts from the GoKart port. The next layer adds mechanics inspired by **Mario Kart** and
**Beach Buggy Racing 1 (BBR1)**. This file separates what can ship quickly by reusing the current
systems from what needs new modes, content or a progression layer.

The parity work in [TODO.md](TODO.md) still comes first: menus, Grand Prix, Time Trial ghosts,
Battle and the missing track hazards are the foundation the new mechanics will sit on.

## What the code already gives us

| Building block | Where | Reuse for |
| --- | --- | --- |
| Item boxes and per-kart roulette | `src/items.rs`, `Game.items` | BBR power-up spheres, coins, fake pickups |
| Projectiles and hit tests | `Projectile`, `ProjKind` | mines, oil slicks, fireballs, seeker missiles |
| Timed kart states | `KartPhysics` (`boost_time`, `star_time`, `ghost_time`, `shrink_time`, `stall_time`) | shield, low gravity, big tires, confusion |
| Ramps and airborne physics | `Kart.airborne`, `ramp_lift`, `KartPhysics` | jump tricks and landing boosts |
| Drift, mini-turbo, slipstream, rocket start | `KartPhysics`, `Game::update` | keep as-is; they are already Mario Kart–style |
| Track fractions and placement | `TrackData`, `TrackLayout` | coin lines, oil patches, mine rows |
| Ranking and lap tracking | `Ranking`, `LapTracker` | championship points, trick/coin scoring |
| Deterministic RNG | `Game.rng`, `ItemHolder::rng_state` | reproducible pickups and AI variation |

## Quick wins (recommended first)

These reuse an existing system. Effort is a rough size, not a commitment.

| # | Mechanic | Inspiration | Effort | Implementation sketch |
| --- | --- | --- | --- | --- |
| 1 | **Coins** | Mario Kart | S | Add `Coin { pos, active }` rows to `TrackData`; collect within a radius; +1 % top speed per coin up to 10; drop 3–5 on a hit; show a counter in the HUD. |
| 2 | **Trick / jump boost** | Mario Kart Wii / 8 | S | On ramp takeoff (`was_on_ramp && speed > 0`), accept a hop/item press in a short window; on landing call `apply_boost(0.8, 1, false)` and play a trick sound. Reuse the existing `jump` event. |
| 3 | **Boost power-up** | BBR | XS | New item variant that calls the existing `apply_boost`; no new physics. |
| 4 | **Basic shield** | BBR | S | Add `shield_time` to `KartPhysics`; consume the shield instead of spinning on one hit; draw a translucent sphere. |
| 5 | **Oil slick** | BBR | S | Stationary `ProjKind::OilSlick` with a radius; on contact, spin or heavy-slip the kart. Reuse banana collision + a wider trigger. |
| 6 | **Mine / Dyn-O-Mite** | BBR | S | Stationary `ProjKind::Mine` with a blast radius; reuse projectile collision; optional chain reaction later. |
| 7 | **Fireball / firework** | BBR | S | Forward `ProjKind::Fireball`; reuse the shell hit path with a different model and speed. |
| 8 | **Homing seeker** | BBR (Tiki Seeker / Hydra) | S–M | Reuse the red-shell homing logic with a new visual and target rule; multi-shot is a later variant. |
| 9 | **Fake power-up** | BBR | XS | Reuse `FakeItemBox` with a different pickup model/name; spin out on contact. |
| 10 | **Low gravity** | BBR | S | Add a `gravity_scale` timer; multiply `kart_gravity()` in the integration step; show a HUD state. |
| 11 | **Big tires** | BBR | S | Timed `size_scale`, off-road `surface_scale` and grip bonus; the kart already has `body_scale`/`size_scale`. |
| 12 | **Confusion** | BBR | S | Invert the player's steer input for a few seconds; AI can ignore it or use a reduced effect. |
| 13 | **Spiked tires** | BBR | M | Contact damage/defence and a bump modifier; needs a clear rule for who wins a side collision. |
| 14 | **Power-up levels** | BBR | M | A small data table of per-item multipliers/charges; no core change, but it needs save data and UI. |
| 15 | **Vehicle stat presets** | BBR | M | Data-driven speed/accel/grip multipliers on top of the existing class tables; the upgrade UI comes later. |

### Suggested order

1. Coins and the HUD counter.
2. Trick/jump boost on the existing ramps.
3. Boost, shield, oil slick and mine (the four that make the item loop feel new).
4. Fireball, homing seeker and fake power-up.
5. Low gravity, big tires, confusion.
6. Spiked tires, power-up levels and vehicle presets once saves and menus exist.

### Definition of done for each quick win

- A self-test step or assertion covers the new state change.
- The HUD or a visual effect tells the player what happened.
- AI has at least a basic reaction (avoid, use, or ignore deliberately).
- A sound effect is emitted through the existing `events` list.
- The README/TODO are updated if the control scheme changes.

## Later (needs modes, content or progression)

### Mario Kart

- **Anti-gravity** and **glider/underwater** sections: new track geometry, camera and physics
  modes; not a quick add.
- **Bullet Bill** auto-drive and **team races**: new AI/camera/ranking rules.
- **Full battle modes** (balloons, shine thief, coin battle) and arena content.
- **Trick animation sets** per character/kart; the boost is quick, the animation library is not.
- **Grand Prix cups, ghosts and online** are already tracked in `TODO.md`; finish those first.

### Beach Buggy Racing 1

- **Career/championship structure** with a sequence of events and persistent unlocks.
- **Boss races and rival drivers** with special behaviours.
- **Vehicle collection and upgrade economy** (coins, levels, stat tuning).
- **Multi-route tracks and shortcuts** ("secret ways out" in BBR1): the generator needs
  alternate spline branches and AI route choice.
- **Dynamic hazards and the full power-up roster**: Police Chase, Tornado, Earthquake, Death Bat,
  Ball and Chain, Remote Control, Chicken Crate, Mystery Crate, Spring, Angry Bull, Hydra
  multi-shot, Big Bang. Each needs its own state, AI response and visual language.
- **Stunt/arena content**: separate level design, camera and scoring.

## IP and naming

Mechanics and rules can be studied, but do not copy names, artwork, logos, sounds or track
layouts from Nintendo or Vector Unit. Metou should use original names, models and UI. Verify the
legal position for the target markets before a commercial release.

The BBR wiki aggregates the series; check which power-ups are actually present in BBR1 before
committing to a specific one.

## Sources consulted

- Beach Buggy Racing Wiki, *Powerups*: 27 power-ups, 8 available by default, acquired from pink
  "power-up spheres" into a right-hand slot.
  <https://beachbuggyracing.fandom.com/wiki/Powerups>
- Super Mario Wiki, *Coin*: coins raise top speed (and weight in some titles) and are lost on
  hits. <https://www.mariowiki.com/Coin>
- Super Mario Wiki, *Jump Boost*: a trick after a ramp gives a boost on landing, introduced in
  Mario Kart Wii. <https://www.mariowiki.com/Jump_Boost>
- Vector Unit, *Beach Buggy Racing* product page (power-ups, championship structure,
  multi-route tracks): <https://www.vectorunit.com/beach-buggy-racing>
- App Store listing for *Beach Buggy Racing*:
  <https://apps.apple.com/us/app/beach-buggy-racing/id882119723>
