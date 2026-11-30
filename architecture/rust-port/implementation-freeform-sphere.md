# Part Freeform Sphere — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Sphere** feature (`solid-model/freeform-sphere`, Refs #3918) end-to-end on top of the extensible Part Freeform environment (`Form1` lifecycle, contextual `Freeform` ribbon tab, `Finish Freeform` B-rep solid conversion, and `Edit Feature` reopening).

## Architecture

- **Model & Persistence (`crates/model`, `crates/persistence`):**
  - Extended `FreeformPrimitive` and `ResolvedFreeformPrimitive` in `crates/model/src/feature/freeform.rs` with `Sphere(FreeformSphereSpec)` and `ResolvedFreeformSphere` (`radius_cm`, `longitude`, `latitude`, `symmetry_x`, `symmetry_y`, `symmetry_z`, `plane`, `center_cm`).
  - Disjoint persistence slot: **Program version 90** (`MAX_PROGRAM_VERSION = 90`), **Source version 80** when a `FreeformRecipe` contains a `Sphere` primitive; box-only `FreeformRecipe` values remain on Program v87 / Source v77 for backward compatibility.
- **Martensite B-rep Solid Evaluation (`crates/martensite`):**
  - `crates/martensite/src/freeform.rs` evaluates `ResolvedFreeformPrimitive::Sphere` via `BRepPrimAPIMakeSphere::new`, `BRepBuilderAPITransform` onto the resolved placement plane/center, `BRepCheckAnalyzer`, and analytic volume validation, combining multi-primitive forms into a compound solid.
  - Updated `BlendNamedTopology::from_freeform_solid` to use tagged face/edge naming so single-face spheres with seam/pole edges and box+sphere compounds bind uniquely.
  - Certified replay tests in `crates/martensite/tests/freeform_sphere_replay.rs` verify unfinished vs finished sphere evaluation, exact analytic sphere volume (`4/3 * pi * R^3`), and mixed box+sphere compound forms.
- **Automation (`crates/automation`):**
  - Added `prepare_freeform_sphere` in `crates/automation/src/freeform.rs` and re-exported it in `crates/automation/src/feature_reexports.rs`.
- **GUI & Freeform Environment (`crates/gui`):**
  - Added `FreeformSphere` icon (`freeform-sphere.svg`) and `Sphere` button to `3D Model > Create Freeform` and `Freeform > Create`.
  - Added dockable `Sphere` dialog (`crates/gui/src/freeform_sphere_dialog/`) with placement plane/center pills, Radius (`50 mm`), Longitude (`4`), Latitude (`4`), Symmetry checkboxes (`X Symmetry`, `Y Symmetry`, `Z Symmetry`), and plane/center-gated `OK` / `Cancel`, registered in `DockRegistry`.
- **DesktopOwner, Preview Mesh, & Live Wayland BDD (`crates/head`):**
  - `crates/head/src/owner_freeform_sphere_mesh.rs` generates a smooth purple UV sphere preview, dark-purple longitude/latitude subdivision grid curves, and translucent blue symmetry plane indicators.
  - `crates/head/src/owner_freeform_sphere.rs` handles Origin plane picking, ray-plane center picking, live preview overlay, and appending/creating Sphere primitives in `Form1`.
  - Wired all 4 canonical scenarios in `crates/head/tests/solid-model/freeform-sphere/`.

## Verification

- `cargo test --locked -p oblikovati-model freeform`: 2 passed, 0 failed.
- `cargo test --locked -p oblikovati-persistence --test package_work_planes`: passed (version boundary 90/91).
- `cargo test --locked -p oblikovati-martensite --test freeform_box_replay --test freeform_sphere_replay`: 4 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: 6 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`: 49 passed, 0 failed.
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-sphere`): **1 feature, 4 scenarios (4 passed), 37 steps (37 passed)**.
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo xtask docs`, and `cargo xtask script-docs-check`: all green.
