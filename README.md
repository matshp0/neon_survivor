# NEON SURVIVOR // 3D

3D top-down arena survival game built with **Rust** and **Bevy 0.15**. All 3D ship/enemy/boss meshes, glowing wireframe edges, UI icons, and retro-synth WAV sound effects are generated procedurally in code (only fonts are external assets).

- **Game Design Document:** [GDD.md](GDD.md)
- **Author:** Matvii Shpyruk (ІМ-34, KPI)

## Features
- **8 procedural 3D player ships** selectable in the 3D menu carousel, 4×2 Ship Gallery, or hot-swapped mid-run with `C`.
- **6 auto-firing weapons** with 9 levels and 3-tier visual & mechanical evolutions (**Standard** Lv.1–4 → **Overdrive** Lv.5–8 → **Apex** Lv.9) + **5 passive upgrades**.
- **6 rotating 90s enemy waves** (2–3 active archetypes at once, directional fronts, scaling up to 450 enemies).
- **5 escalating bosses** every 3 minutes (*Warden Monolith* → *Apex Lancer* → *Prism Harbinger* → *Crucible Citadel* → *Omega Dreadnought*, followed by endless `MK-2+` cycling).
- **Procedural 22 kHz WAV audio** (15 synthesized retro-synth SFX with rate limiting).
- **8 headless integration tests** covering ECS scheduling, UI state transitions, weapon evolutions, directional spawns, and combat invariants.

## Controls
- `WASD` / Arrow keys — Move
- `Space` / `Left Shift` — Neon Dash (brief invulnerability)
- `C` — Switch 3D ship model mid-run
- `1` / `2` / `3` or Mouse — Pick upgrade on level-up
- `Esc` / `P` — Pause

## Run & Test
```bash
# Run the game
cargo run --release

# Run all 8 headless integration tests
cargo test
```
