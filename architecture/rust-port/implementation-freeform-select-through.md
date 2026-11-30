# Part Freeform Select Through — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Select Through** feature (`solid-model/freeform-select-through`, Refs #3918) in the Part Freeform environment, including the default-highlighted `Select Through` ribbon toggle in `Freeform > Tools` and the dockable `Edit Form` dialog in `Freeform > Edit`. No persistence or `MAX_PROGRAM_VERSION` bump was required.

## Architecture

- **GUI Actions, State, Icons, & Ribbon (`crates/gui`):**
  - Extended `GuiFreeformAction` in `crates/gui/src/freeform_box_dialog/types.rs` with `ToggleSelectThrough`, `OpenEditForm`, and `CloseEditForm`, gated to `GuiAuthoringContext::Freeform`.
  - Added `freeform_select_through: bool` to `GuiCommandState` in `crates/gui/src/commands/state.rs`.
  - Added role-sentinel command icons `crates/gui/assets/icons/freeform-select-through.svg` (`IconGlyph::FreeformSelectThrough`) and `crates/gui/assets/icons/freeform-edit-form.svg` (`IconGlyph::FreeformEditForm`).
  - Added `RibbonPanel::FreeformEdit` (`Edit Form`) and `RibbonPanel::FreeformTools` (`Select Through`) to `RibbonTab::Freeform` (`crates/gui/src/ribbon_panel_catalog.rs`, `crates/gui/src/ribbon_panel_contents/freeform.rs`, `crates/gui/src/ribbon_collapsed.rs`). `Select Through` pushes `StyleColor::ButtonActive` while active and opens no dialog on toggle.
  - Added dockable `Edit Form` dialog (`crates/gui/src/freeform_edit_form_dialog/`) registered in `DockRegistry` with Entity, Filter (`All`/`Point`/`Edge`/`Face`), Transform Mode (`All`/`Translation`/`Rotation`/`Scale`), Space (`World`/`View`/`Local`), Loop, Display (`Smooth`/`Box`), Soft Modification, Locate, Extrude, disabled `OK` (before entity selection), and enabled `Cancel`.
- **DesktopOwner & Live Wayland BDD (`crates/head`):**
  - `crates/head/src/owner_freeform.rs` owns `FreeformSelectThrough` (defaulting to `true` on entering Freeform editing and toggling via `GuiFreeformAction::ToggleSelectThrough`) and publishes it in `crates/head/src/owner_command_state.rs`.
  - Wired all 3 canonical scenarios in `crates/head/tests/solid-model/freeform-select-through/steps.rs` and `crates/head/tests/solid-model/loft/steps.rs`, verifying both state and rendered framebuffer highlight pixels.

## Verification

- `cargo test --locked -p oblikovati-gui --lib icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`
- `cargo test --locked -p oblikovati-gui --lib freeform_edit_form_dialog`
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-select-through`)
- Live native Wayland BDD regression (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-box`)
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo xtask docs && cargo xtask script-docs-check`
