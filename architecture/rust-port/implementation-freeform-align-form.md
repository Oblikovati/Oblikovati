# Rust Port Evidence — Freeform Align Form (`freeform-align-form`)

Tracks the native Rust port implementation of the canonical `solid-model` BDD
feature `Freeform Align Form` (`Refs #3918`).

## Scope Implemented

- **Ribbon & Icon (`crates/gui`)**:
  - Added `Freeform > Edit > Align Form` command button (`GuiFreeformAction::OpenAlignForm`) and role-sentinel SVG icon [`freeform-align-form.svg`](../../crates/gui/assets/icons/freeform-align-form.svg).
  - Wired origin-plane clicks in the Model browser to `GuiFreeformAlignAction::PickOriginPlane` while Align Form is active.
- **Dockable Task Dialog (`crates/gui`)**:
  - Implemented dockable `Align Form` Properties dialog (originally in `crates/gui/src/freeform_align_dialog/`, superseded in `#4308` by declarative surfacing panels in [`crates/gui/src/declarative/surfacing_panels.rs`](../../crates/gui/src/declarative/surfacing_panels.rs)) with `Vertex` / `Symmetry Plane` mode buttons, `Geometry` and `Target Plane` selectors, `Flip` toggle, and gated `OK` / `Cancel` footer.
- **Viewport Picking, Alignment Math & Overlay (`crates/head`)**:
  - Implemented control-cage vertex picking, displayed symmetry-plane picking, rigid vertex-to-plane and plane-to-plane alignment transforms, live repositioned preview, and runtime per-form committed transform tracking in `owner_freeform_align.rs` and `owner_freeform_align_mesh.rs` (later retired with `DesktopOwner` in `#4308`).
  - Kept runtime alignment state in `DesktopOwner` / `FreeformOwnerState` with zero `MAX_PROGRAM_VERSION` / `MAX_SOURCE_VERSION` bumps.

## Verification

- `cargo fmt --all -- --check`
- `cargo test --locked -p oblikovati-gui --lib freeform_align_dialog`
- `cargo test --locked -p oblikovati-gui --lib all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`
- `cargo test --locked -p oblikovati-head --lib owner_freeform_align_mesh`
- `cargo clippy --locked --workspace --all-targets -- -D warnings`
- `cargo xtask docs && cargo xtask script-docs-check`
- Live Wayland BDD: `OBK_BDD_ROOT=/mnt/vininas-projects/MCAD-Scenarios OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-align-form cargo test --locked -p oblikovati-head --lib application_scenarios_use_the_native_window -- --nocapture --test-threads=1` (4/4 scenarios, 30/30 steps)
