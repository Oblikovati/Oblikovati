# Part Freeform Toggle Smooth — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Toggle Smooth** display toggle (`solid-model/freeform-toggle-smooth`, Refs #3918) inside the contextual `Freeform` ribbon environment without persisting display state or bumping `MAX_PROGRAM_VERSION`.

## Architecture

- **GUI & Freeform Ribbon (`crates/gui`):**
  - Added `GuiFreeformAction::ToggleSmooth` and `GuiFreeformAction::AddDistance` in `crates/gui/src/freeform_box_dialog/types.rs`.
  - Added ephemeral `GuiCommandState::freeform_faceted_display` and `freeform_smooth_display()` in `crates/gui/src/commands/state.rs`.
  - Enabled `Toggle Smooth` while editing in `GuiAuthoringContext::Freeform`; enabled `Add Distance` in smooth view and disabled it in faceted view.
  - Added the `FreeformTools` (`Tools`) ribbon panel to `RibbonTab::Freeform` (`crates/gui/src/ribbon_panel_catalog.rs`, `crates/gui/src/ribbon_panel_contents.rs`, `crates/gui/src/ribbon_collapsed.rs`) with `Toggle Smooth` (`freeform-toggle-smooth.svg` using role sentinel paints) and `Add Distance`.
- **DesktopOwner, Faceted Control Cage, & Lifecycle (`crates/head`):**
  - `crates/head/src/owner_freeform_mesh.rs` adds `build_freeform_box_faceted_triangles` and `build_freeform_box_display_triangles` to switch between the 2-level Catmull-Clark rounded mesh (768 purple triangles for 2x2x2 faces) and the un-subdivided sharp control cage (48 purple triangles).
  - `crates/head/src/owner_freeform.rs` stores ephemeral `faceted_display: bool` on `FreeformOwnerState`, toggles it on `GuiFreeformAction::ToggleSmooth`, refreshes the active viewport overlay, and resets it to smooth (`false`) on creating a new form, finishing Freeform, or reopening a form via `Edit Feature`.
  - `crates/head/src/owner_command_state.rs` publishes `freeform_faceted_display` to `GuiCommandState`.
- **Tests & Live Wayland BDD (`crates/head`, `crates/gui`):**
  - Unit tests in `crates/gui/src/freeform_box_dialog/types.rs` (`toggle_smooth_and_add_distance_enablement_tracks_display_mode`) and `crates/head/src/owner_freeform_mesh.rs` (`smooth_and_faceted_meshes_distinguish_subdivided_and_control_cage_geometry`).
  - Wired all 3 canonical scenarios (21 steps) in `crates/head/tests/solid-model/freeform-toggle-smooth/steps.rs`, reusing shared Freeform Box setup helpers.

## Verification

- `cargo test --locked -p oblikovati-gui --lib icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`: passed.
- `cargo test --locked -p oblikovati-gui --lib freeform_box_dialog::types::tests`: 1 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: passed.
- `cargo test --locked -p oblikovati-head --lib owner_freeform`: 1 passed, 0 failed.
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-toggle-smooth`): **1 feature, 3 scenarios (3 passed), 21 steps (21 passed)**.
- Live native Wayland BDD regression (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-box`): **1 feature, 4 scenarios (4 passed), 32 steps (32 passed)**.
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo xtask docs`, and `cargo xtask script-docs-check`: all green.
