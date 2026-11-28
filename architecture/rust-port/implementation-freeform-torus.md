# Part Freeform Torus — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Torus** feature (`solid-model/freeform-torus`, Refs #3918) end-to-end on top of the Part Freeform environment (`Form1` lifecycle, contextual `Freeform` ribbon tab, `Finish Freeform` certified B-rep solid conversion, and `Edit Feature` reopening).

## Architecture

- **Model & Persistence (`crates/model`, `crates/persistence`):**
  - Added `FreeformTorusSpec`, `ResolvedFreeformTorus`, and `FreeformPrimitive::Torus` in `crates/model/src/feature/freeform_torus.rs` and `crates/model/src/feature/freeform.rs` with defaults Radius `50 mm` (`5.0 cm`), Ring `12 mm` (`1.2 cm`), Faces `8` and `4` (`MIN_TORUS_FACES = 3`, `MAX_TORUS_FACES = 64`), and `X`/`Y`/`Z` symmetry flags.
  - Disjoint persistence slot: **Program version 93** (`MAX_PROGRAM_VERSION = 93`), **Source version 83** when a `Freeform` recipe contains a `Torus` primitive (`FreeformRecipe::has_torus()`), while box-only recipes remain at Program v87 / Source v77.
  - Updated `crates/persistence/tests/package_work_planes.rs` boundary coverage to `93`/`94`.
- **Martensite B-rep Solid Evaluation (`crates/martensite`):**
  - Extended `crates/martensite/src/freeform.rs` to evaluate `ResolvedFreeformPrimitive::Torus` via `BRepPrimAPIMakeTorus::new(radius_cm, ring_cm)`, `BRepBuilderAPITransform` onto the resolved placement plane/center, `BRepCheckAnalyzer`, and analytic volume validation.
  - Updated `BlendNamedTopology::from_freeform_solid` in `crates/martensite/src/prism/named/blend/naming/derived.rs` to use tagged shell naming (`from_tagged_shell(..., "freeform", ...)`) so single-face periodic tori (two seam edges on one face) and multi-primitive compounds bind uniquely.
  - Added certified replay tests in `crates/martensite/tests/freeform_torus_replay.rs` verifying unfinished vs finished body creation, analytical closed-form torus volume (`2 * pi^2 * R * r^2`), and multi-primitive torus compounds.
- **Automation (`crates/automation`):**
  - Added `prepare_freeform_torus` in `crates/automation/src/freeform.rs` and re-exported it in `crates/automation/src/feature_reexports.rs`.
- **GUI & Freeform Environment (`crates/gui`):**
  - Added `freeform-torus.svg`, `IconGlyph::FreeformTorus`, and the `Torus` ribbon button under `3D Model > Create Freeform` and `Freeform > Create`.
  - Added dockable `Torus` Properties dialog (`crates/gui/src/freeform_torus_dialog/`) registered in `DockRegistry` with placement plane/center pills, `Radius` (`50 mm`), `Ring` (`12 mm`), `Radius Faces` (`8`), `Ring Faces` (`4`), `X`/`Y`/`Z Symmetry` checkboxes, and placement-gated `OK` / `Cancel`.
- **DesktopOwner, Catmull-Clark Preview, & Live Wayland BDD (`crates/head`):**
  - Added `crates/head/src/owner_freeform_torus_mesh.rs` generating a 2-level Catmull-Clark purple torus mesh, subdivision grid lines, and translucent blue X/Y/Z symmetry plane quads.
  - Added `crates/head/src/owner_freeform_torus.rs` managing torus plane/center picking, live preview overlay, `Form1` creation/appending, and Cancel cleanup while keeping Freeform open.
  - Wired all 4 canonical scenarios (30 steps) in `crates/head/tests/solid-model/freeform-torus/`.

## Verification

- `cargo test --locked -p oblikovati-model freeform`: 2 passed, 0 failed.
- `cargo test --locked -p oblikovati-persistence --test package_work_planes`: 10 passed, 0 failed (version boundary 93/94).
- `cargo test --locked -p oblikovati-martensite --test freeform_box_replay --test freeform_torus_replay`: 4 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: 6 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`: 49 passed, 0 failed.
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-torus`): **1 feature, 4 scenarios (4 passed), 30 steps (30 passed)**.
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo xtask docs`, and `cargo xtask script-docs-check`: all green.
