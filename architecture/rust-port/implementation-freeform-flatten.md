# Freeform Flatten Implementation Evidence

- **Feature**: `solid-model/freeform-flatten` (`freeform-flatten.feature`)
- **Tracking issue**: Refs #3918
- **Version slot**: No `MAX_PROGRAM_VERSION` bump (editing operation over active Freeform control-cage vertices)

## Summary of Implementation

- **GUI (`crates/gui`)**:
  - Added `FreeformFlattenDialog` (`crates/gui/src/freeform_flatten_dialog/`) implementing `DockableWindow` with Vertices selector, Auto Fit / Parallel Plane direction toggle, conditional Plane selector, status prompt requesting at least four vertices, and OK/Cancel footer.
  - Extracted Freeform dialog orchestration into `crates/gui/src/engine/freeform_dialogs.rs`.
  - Added `Flatten` ribbon command to `RibbonPanel::FreeformTools` with role-sentinel icon `crates/gui/assets/icons/freeform-flatten.svg`.
  - Forwarded Model browser origin plane clicks to active `GuiFreeformFlattenAction::PickOriginPlane`.
- **Desktop Host (`crates/head`)**:
  - Added pure 3x3 Jacobi best-fit plane calculation, orthogonal projection, ray-to-vertex picking, and preview marker/guide mesh builders in `crates/head/src/owner_freeform_flatten_math.rs`.
  - Added `FreeformFlattenOwnerState` and `DesktopOwner` command/pick/preview/commit handlers in `crates/head/src/owner_freeform_flatten.rs`, applying committed vertex positions to the active Freeform Box control cage.
  - Added live Wayland BDD bindings in `crates/head/tests/solid-model/freeform-flatten/steps.rs`.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `cargo test --locked -p oblikovati-gui --lib icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`
- `cargo test --locked -p oblikovati-gui --lib freeform_flatten`
- `cargo test --locked -p oblikovati-head --lib owner_freeform_flatten`
- `cargo xtask docs && cargo xtask script-docs-check`
- `OBK_BDD_ROOT=/mnt/vininas-projects/MCAD-Scenarios OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-flatten cargo test --locked -p oblikovati-head --lib application_scenarios_use_the_native_window -- --nocapture --test-threads=1`
