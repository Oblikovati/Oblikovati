# Part Freeform Face — Rust Port Implementation Evidence

## Summary

Implemented the canonical **Freeform Face** feature (`solid-model/freeform-face`, Refs #3918) inside the Part Freeform workspace: ribbon command in `3D Model > Create Freeform` and `Freeform > Create`, role-sentinel SVG icon (`freeform-face.svg`), dockable `Face` dialog with `Simple`/`Edge` mode and `Four`/`Multiple` sides choices, live status-bar prompt updates, `Done` dismissal returning status to `Ready`, and 3/3 live Wayland BDD scenarios (13/13 steps).

## Architecture

- **GUI Dialog & Actions (`crates/gui`):**
  - `crates/gui/src/freeform_face_dialog/types.rs`: `GuiFreeformFaceMode` (`Simple`, `Edge` with mode-specific status prompts), `GuiFreeformFaceSides` (`Four`, `Multiple`), and `GuiFreeformFaceAction` (`Open`, `Clear`) with Part/Freeform authoring enablement.
  - `crates/gui/src/freeform_face_dialog/mod.rs`: `FreeformFaceDialog` implementing `DockableWindow`, registered in `DockRegistry` under `"Face"`. Opens with `Simple` mode and `Four` sides, switches between `Simple`/`Edge` and `Four`/`Multiple`, publishes status prompts (`"Select face corners on a plane or existing vertices"` for `Simple`, `"Select an edge and the last face corners"` for `Edge`), and closes via `"Done"` or window close button.
  - `crates/gui/src/ribbon_panel_contents/freeform.rs`: exposes `Box` and `Face` commands in `RibbonPanel::PartFreeform` (`Create Freeform`) and `RibbonPanel::FreeformCreate` (`Create`).
  - `crates/gui/assets/icons/freeform-face.svg`: role-sentinel SVG icon (`#00ff00`, `#0000ff`, `#ff0000`, `#000`) registered as `IconGlyph::FreeformFace`.
  - Wired into `GuiShellAction::FreeformFace`, `CreateFeatureDialogs` (`register_dockables`, `status_prompt`, `open_surface_or_pattern`, `close_all`, `draw`), and `Draft::FreeformFace`.
- **Desktop Host & Live Wayland BDD (`crates/head`):**
  - Routed `GuiShellAction::FreeformFace` in `crates/head/src/frames/gui_action_key.rs` and `crates/head/src/frames/gui_authoring_sketch.rs`.
  - Added live Wayland BDD bindings in `crates/head/tests/solid-model/freeform-face/steps.rs` (wired in `crates/head/tests/solid-model/loft/steps.rs`), reusing the existing global `#[when("the user clicks Done")]` step from `crates/head/tests/sketch/line/inspect.rs` without duplication.
- **Persistence:**
  - Per canonical `FUNCTIONAL.md` and `BLOCKERS.md`, face creation and resulting topology are outside the canonical scenarios, so no speculative persisted `FreeformPrimitive::Face` variant or schema version bump was added.

## Verification

- `cargo test --locked -p oblikovati-gui --lib freeform_face_dialog`: 2 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: 6 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`: 49 passed, 0 failed.
- `cargo test --locked -p oblikovati-gui --lib icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`: `FreeformFace` (index 161) passed before pre-existing failure on unrelated `imate.svg` (index 162, paint `#9ea6b8`).
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-face`): **1 feature, 3 scenarios (3 passed), 13 steps (13 passed)**.
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo xtask docs && cargo xtask script-docs-check`: verified green.
