# Part Freeform Cylinder — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Cylinder** feature (`solid-model/freeform-cylinder`, Refs #3918) end-to-end on top of the Part Freeform environment, supporting both capped rounded B-rep solids and uncapped open cylindrical surface bodies.

## Architecture

- **Model & Persistence (`crates/model`, `crates/persistence`):**
  - Split `crates/model/src/feature/freeform/` into `mod.rs` and `cylinder.rs`, adding `FreeformCylinderSpec`, `FreeformCylinderDirection` (`OneSide` / `Symmetric`), `ResolvedFreeformCylinder`, and `FreeformPrimitive::Cylinder`.
  - Disjoint persistence slot: **Program version 92** (`MAX_PROGRAM_VERSION = 92`) and **Source version 82** when a `FreeformRecipe` contains a `Cylinder` primitive, preserving box-only recipes at **v87/v77**.
  - Updated `crates/persistence/tests/package_work_planes.rs` boundary assertions to `92`/`93`.
- **Martensite B-rep Solid & Surface Evaluation (`crates/martensite`):**
  - `crates/martensite/src/freeform_cylinder.rs` evaluates capped cylinders as rounded solids via `BRepPrimAPIMakeCylinder` + circular-edge `BRepFilletAPIMakeFillet` (`FilletShape::Rational`) and uncapped cylinders as open cylindrical surface bodies (`ShapeEnum::Shell` extracted from the `SurfaceType::Cylinder` lateral face), validated via `BRepCheckAnalyzer` and analytic volume / `BRepGProp::surface_properties` area checks.
  - Updated `BlendNamedTopology::from_freeform_solid` to dispatch `ShapeEnum::Shell` through `from_tagged_shell(..., "freeform-surface", ...)` so open cylinders publish as surface bodies (`is_surface() == true`).
  - Added certified replay tests in `crates/martensite/tests/freeform_cylinder_replay.rs`.
- **Automation (`crates/automation`):**
  - Added `prepare_freeform_cylinder` in `crates/automation/src/freeform.rs` and re-exported it in `crates/automation/src/feature_reexports.rs`.
- **GUI (`crates/gui`):**
  - Added `crates/gui/assets/icons/freeform-cylinder.svg`, `IconGlyph::FreeformCylinder`, and wired `Cylinder` alongside `Box` in `Create Freeform` and `Freeform > Create`.
  - Added dockable `Cylinder` dialog (`crates/gui/src/freeform_cylinder_dialog/`) registered in `DockRegistry`, with defaults Radius `50 mm`, Height `50 mm`, Faces `4` and `2`, Direction `2` (`Symmetric`), `Capped` checked, and `X`/`Y`/`Z` Symmetry cleared; `OK` disabled until placement plane and center are selected.
- **DesktopOwner, Preview Mesh, & Live Wayland BDD (`crates/head`):**
  - `crates/head/src/owner_freeform_cylinder_mesh.rs` renders the capped or open purple cylinder preview, dark-purple subdivision meridian/latitude lines, and blue translucent X/Y/Z symmetry plane indicators.
  - `crates/head/src/owner_freeform_cylinder.rs` handles origin plane and ray-plane center picking, live preview updates, `Form1` creation/appending, and Cancel cleanup.
  - Wired all 4 canonical scenarios in `crates/head/tests/solid-model/freeform-cylinder/`.

## Verification

- `cargo test --locked -p oblikovati-model freeform`: 2 passed, 0 failed.
- `cargo test --locked -p oblikovati-persistence --test package_work_planes`: 10 passed, 0 failed (boundary 92/93).
- `cargo test --locked -p oblikovati-martensite --test freeform_box_replay --test freeform_cylinder_replay`: 4 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: 6 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`: 49 passed, 0 failed.
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-cylinder`): **1 feature, 4 scenarios (4 passed), 30 steps (30 passed)**.
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo xtask docs`, and `cargo xtask script-docs-check`: all green.
