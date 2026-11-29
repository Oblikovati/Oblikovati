# Part Freeform Weld Vertices — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Weld Vertices** feature (`solid-model/freeform-weld-vertices`, Refs #3918) inside the Freeform editing workspace, providing `Vertex to Vertex`, `Vertex to Midpoint`, and `Weld to Tolerance` modes, tolerance enablement (`0,010 mm` default), 3D vertex ray picking with live preview deformation and markers, persistent welded grid overrides in Freeform editing, and zero persistence version bump.

## Architecture & Changes

- **GUI & Freeform Ribbon (`crates/gui`):**
  - Added `GuiFreeformWeldMode` (`VertexToVertex`, `VertexToMidpoint`, `WeldToTolerance`) and `GuiFreeformWeldState` in `crates/gui/src/freeform_weld_vertices_dialog/types.rs` and wired `freeform_weld` into `GuiCommandState`.
  - Extended `GuiFreeformAction` with `OpenWeldVertices`, `BeginWeldVertices`, `SetWeldMode`, `CommitWeldVertices`, and `CancelWeldVertices` without adding variants to `GuiShellAction`.
  - Added `"Weld Vertices"` alongside `"Crease Edges"` in `RibbonPanel::FreeformModify` via `crates/gui/src/ribbon_panel_contents/freeform.rs`, with role-sentinel icon `crates/gui/assets/icons/freeform-weld-vertices.svg` (`IconGlyph::FreeformWeldVertices`).
  - Implemented the dockable `Weld Vertices` task dialog in `crates/gui/src/freeform_weld_vertices_dialog/mod.rs` defaulting to `Vertex to Vertex` with disabled `0,010 mm` Tolerance, enabling Tolerance only in `Weld to Tolerance`, gating `OK` on selecting at least two vertices, and resetting state on reopen.
- **Desktop Host & Freeform Vertex Welding (`crates/head`):**
  - Implemented control-cage vertex extraction, ray-to-vertex picking with camera-depth tie-breaking, weld override computation, deformed Catmull-Clark / faceted mesh generation, and selection/convergence overlay markers in `crates/head/src/owner_freeform_weld_mesh.rs`.
  - Implemented `FreeformWeldOwnerState` and `DesktopOwner` Weld Vertices lifecycle, viewport vertex picking, live preview, and committed grid overrides in `crates/head/src/owner_freeform_weld.rs`, `crates/head/src/owner_freeform.rs`, `crates/head/src/owner_freeform_overlay.rs`, and `crates/head/src/owner_viewport_selection.rs`.
- **Tests & Live Wayland BDD:**
  - Unit tests in `crates/gui/src/freeform_weld_vertices_dialog/mod.rs` and `crates/head/src/owner_freeform_weld_mesh.rs`.
  - Wired all 4 canonical scenarios in `crates/head/tests/solid-model/freeform-weld-vertices/steps.rs` and generalized shared dialog/preview steps in `viewport-orbit`, `ribbon-customization`, `document-saving`, `appearance_editor_scenarios`, and `freeform-crease-edges`.

## Verification

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: pass.
- `cargo xtask docs && cargo xtask script-docs-check`: pass.
- `cargo test --locked -p oblikovati-gui --lib icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`: pass.
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: pass.
- Targeted unit tests (`freeform_weld_vertices_dialog::tests::*`, `owner::owner_blend::owner_freeform::weld::mesh::tests::*`): pass.
- Live Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-weld-vertices`): **1 feature, 4 scenarios (4 passed), 29 steps (29 passed)**.
- Live Wayland BDD regression check (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-crease-edges`): **1 feature, 3 scenarios (3 passed), 26 steps (26 passed)**.
