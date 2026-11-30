# Part Freeform Box — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Box** feature (`solid-model/freeform-box`, Refs #3918) end-to-end along with the extensible Freeform ribbon/environment foundation (`Form1` lifecycle, contextual `Freeform` ribbon tab, `Finish Freeform` B-rep solid conversion, and `Edit Feature` reopening).

## Architecture

- **Model & Persistence (`crates/model`, `crates/persistence`):**
  - `FreeformRecipe`, `FreeformDefinition`, `FreeformPrimitive::Box(FreeformBoxSpec)`, `FreeformBoxDirection` (`OneSide`, `Symmetric`), and `ResolvedFreeform` in `crates/model/src/feature/freeform.rs`.
  - Disjoint persistence slot: **Program version 87** (`MAX_PROGRAM_VERSION = 87`), **Source version 77** (`WorkPlaneDefinitionRecipe::Freeform`).
  - Unfinished forms (`finished: false`) reside in the ordered feature history (`Form1`) without publishing solid bodies until `Finish Freeform` sets `finished: true`.
- **Martensite B-rep Solid Evaluation (`crates/martensite`):**
  - `crates/martensite/src/freeform.rs` builds a certified rounded B-rep solid via `BRepPrimAPIMakeBox`, 12-edge `BRepFilletAPIMakeFillet` (`FilletShape::Rational`), `BRepBuilderAPITransform` onto the resolved placement plane/center, `BRepCheckAnalyzer`, and analytic volume validation, wrapped in `BlendNamedTopology::from_freeform_solid`.
  - Certified replay tests in `crates/martensite/tests/freeform_box_replay.rs` verify unfinished vs finished body creation, rounded solid volume bounds, symmetric placement, and multi-primitive forms.
- **Automation (`crates/automation`):**
  - `crates/automation/src/freeform.rs` provides `prepare_freeform_box`, `replace_freeform`, and `append_freeform_primitive`.
- **GUI & Freeform Environment (`crates/gui`):**
  - Added `GuiAuthoringContext::Freeform`, contextual `RibbonTab::Freeform` (`Create > Box`, `Return > Finish Freeform`), and enabled `3D Model > Create Freeform > Box` with `freeform-box.svg`.
  - Added dockable `Box` dialog (`crates/gui/src/freeform_box_dialog/`) with placement plane/center pills, Length (`75 mm`), Width (`50 mm`), Height (`25 mm`), per-axis Faces counts (`2`), Direction (`One Side` / `Symmetric`), Symmetry checkboxes (`Length`, `Width`, `Height`), and plane/center-gated `OK` / `Cancel`.
- **DesktopOwner, Catmull-Clark Preview, & Live Wayland BDD (`crates/head`):**
  - `crates/head/src/owner_freeform_mesh.rs` generates a 2-level Catmull-Clark rounded purple box mesh, dark-purple subdivision grid lines, and translucent symmetry plane quads.
  - `crates/head/src/owner_freeform.rs` manages `active_form` Freeform editing, Origin plane picking, ray-plane center picking, live preview overlay, `Form1` creation/reopening, `Finish Freeform` B-rep conversion, and Cancel cleanup while preserving the open Freeform environment.
  - Wired all 4 canonical scenarios (32 steps) in `crates/head/tests/solid-model/freeform-box/`.

## Verification

- `cargo test --locked -p oblikovati-model freeform`: 1 passed, 0 failed.
- `cargo test --locked -p oblikovati-persistence --test package_work_planes`: passed (version boundary 87/88).
- `cargo test --locked -p oblikovati-martensite --test freeform_box_replay`: 2 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: 6 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`: 49 passed, 0 failed.
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-box`): **1 feature, 4 scenarios (4 passed), 32 steps (32 passed)**.
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo xtask docs`, and `cargo xtask script-docs-check`: all green.
