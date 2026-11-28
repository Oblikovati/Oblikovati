# Part Freeform Plane — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Plane** feature (`solid-model/freeform-plane`, Refs #3918) end-to-end on top of the Part Freeform environment, producing a certified planar B-rep surface body (`Srf1`) on `Finish Freeform`.

## Architecture

- **Model & Persistence (`crates/model`, `crates/persistence`):**
  - Extended `FreeformPrimitive` in `crates/model/src/feature/freeform.rs` with `Plane(FreeformPlaneSpec)` (`75 mm` length, `50 mm` width, `2 x 2` faces, `Length`/`Width` symmetry flags) and `ResolvedFreeformPrimitive::Plane(ResolvedFreeformPlane)`.
  - Disjoint persistence slot: **Program version 95** (`MAX_PROGRAM_VERSION = 95`), **Source version 85** whenever a `FreeformRecipe` contains a `Plane` primitive (`FreeformRecipe::has_plane()`), preserving `v87`/`v77` for Box-only recipes.
  - Updated `crates/persistence/tests/package_work_planes.rs` version boundary to `95`/`96`.
- **Martensite B-rep Surface Evaluation (`crates/martensite`):**
  - `crates/martensite/src/freeform.rs` builds a certified planar surface shell (`BRepBuilderAPIMakePolygon` -> `BRepBuilderAPIMakeFace` -> `Shell`, validated via `BRepCheckAnalyzer` and positive `surface_integral` area) and wraps plane-only forms with `BlendNamedTopology::from_freeform_shell` (`is_surface() == true` -> `Srf1` in `Surface Bodies`).
  - Added certified replay tests in `crates/martensite/tests/freeform_plane_replay.rs` covering unfinished vs finished surface body lifecycle and multi-plane (`XY` + `XZ`) surface replay.
- **Automation (`crates/automation`):**
  - Added `prepare_freeform_plane` in `crates/automation/src/freeform.rs` and re-exported it in `crates/automation/src/feature_reexports.rs`.
- **GUI & Freeform Ribbon (`crates/gui`):**
  - Added role-sentinel command icon `crates/gui/assets/icons/freeform-plane.svg` (`IconGlyph::FreeformPlane`) and added `Plane` alongside `Box` in `3D Model > Create Freeform` and contextual `Freeform > Create`.
  - Added dockable `Plane` Properties dialog (`crates/gui/src/freeform_plane_dialog/`) registered in `DockRegistry`, with placement plane/center pills, Length (`75 mm`), Width (`50 mm`), per-axis Faces counts (`2`), Length/Width Symmetry checkboxes, and support-gated `OK` / `Cancel`.
- **DesktopOwner, Planar Preview, & Live Wayland BDD (`crates/head`):**
  - `crates/head/src/owner_freeform_plane_mesh.rs` renders the purple planar quad grid, dark-purple subdivision grid lines, translucent symmetry planes, and colored center indicator for Width Symmetry.
  - `crates/head/src/owner_freeform_plane.rs` handles origin plane picking (`XY`/`XZ`/`YZ`), ray-plane center picking, live preview overlay, `Form` creation/reopening, `Finish Freeform` surface conversion, and Cancel cleanup while keeping Freeform open.
  - Wired all 4 canonical scenarios in `crates/head/tests/solid-model/freeform-plane/`.

## Verification

- `cargo test --locked -p oblikovati-model freeform`: 2 passed, 0 failed (`freeform_box_validates_and_roundtrips_v77_v87`, `freeform_plane_validates_and_roundtrips_v85_v95`).
- `cargo test --locked -p oblikovati-persistence --test package_work_planes`: 10 passed, 0 failed (version boundary 95/96).
- `cargo test --locked -p oblikovati-martensite --test freeform_box_replay --test freeform_plane_replay`: 4 passed, 0 failed (2 box + 2 plane surface replays).
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: passed.
- `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`: 49 passed, 0 failed.
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-plane`): **1 feature, 4 scenarios (4 passed), 33 steps (33 passed)**.
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-box`): regression-checked (4 scenarios passed).
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo xtask docs`, and `cargo xtask script-docs-check`: all green.
