# Part Freeform Toggle Translucent — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Toggle Translucent** feature (`solid-model/freeform-toggle-translucent`, Refs #3918) as an ephemeral Freeform editing display toggle with no dialog or persistence version bump.

## Architecture & Changes

- **GUI & Freeform Ribbon (`crates/gui`):**
  - Added `GuiFreeformAction::ToggleTranslucent` (enabled only while `GuiAuthoringContext::Freeform` is active without an open transaction) and `GuiCommandState::freeform_translucent`.
  - Added `RibbonPanel::FreeformTools` (`Tools` panel on `RibbonTab::Freeform`) hosting the `"Toggle Translucent"` toggle button with active pressed highlighting (`StyleColor::ButtonActive`) and role-sentinel icon `crates/gui/assets/icons/freeform-toggle-translucent.svg` (`IconGlyph::FreeformToggleTranslucent`).
  - No modal or dockable dialog opens when toggling translucent display.
- **Desktop Host & Freeform Mesh (`crates/head`, `crates/viewport`):**
  - Added ephemeral `translucent: bool` state to `FreeformOwnerState` in `crates/head/src/owner_freeform.rs` (no `MAX_PROGRAM_VERSION` bump).
  - Toggling updates the active Freeform overlay between opaque (`FREEFORM_PURPLE`, `alpha = 1.0`) and translucent (`FREEFORM_PURPLE_TRANSLUCENT`, `alpha = 0.35`) with additional through-form mesh lines (`TRANSLUCENT_MESH_LINE_COLOR`) in `crates/head/src/owner_freeform_mesh.rs`.
  - Enabled Martensite alpha blending (`Graphic3dAlphaMode::Blend` + material transparency) for translucent `ViewportTriangle` batches in `crates/viewport/src/scene.rs`.
  - `Finish Freeform` and `OpenEdit` reset `translucent` to `false` so finished solids appear opaque and reopened forms in the same session restore the opaque editing appearance.
- **Tests & Live Wayland BDD:**
  - Unit tests in `crates/gui/src/freeform_box_dialog/types.rs` and `crates/head/src/owner_freeform_mesh.rs`.
  - Wired all 3 canonical scenarios in `crates/head/tests/solid-model/freeform-toggle-translucent/steps.rs`, reusing `freeform-box` setup helpers.

## Verification

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: pass.
- `cargo test --locked -p oblikovati-gui --lib icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`: pass.
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: pass.
- Targeted unit tests (`toggle_translucent_enabled_only_in_freeform_context`, `translucent_mode_lowers_surface_alpha_and_adds_mesh_lines`): pass.
- Live Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-toggle-translucent`): **1 feature, 3 scenarios (3 passed), 0 failed/skipped/pending**.
- `cargo xtask docs && cargo xtask script-docs-check`: pass.
