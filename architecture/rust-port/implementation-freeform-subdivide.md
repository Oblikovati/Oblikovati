# Freeform Subdivide implementation evidence (#3918)

## Scope

- **Ribbon & Icon**: Added `RibbonPanel::FreeformEdit` ("Edit") with the `Subdivide` command button and role-sentinel SVG icon (`crates/gui/assets/icons/freeform-subdivide.svg`).
- **Dockable Dialog**: Added `FreeformSubdivideDialog` (`crates/gui/src/freeform_subdivide_dialog/`) with `Select Faces`, `Width` (default 2), `Length` (default 2), `Mode` (`Simple` / `Exact`, default `Simple`), live preview synchronization, `OK` enablement gated on ready preview, and reset-to-defaults on reopen.
- **Mesh Subdivision & Face Picking**: Added `owner_freeform_subdivide_mesh.rs` and `owner_freeform_subdivide.rs` in `crates/head` supporting Möller–Trumbore ray-picking of freeform control-cage faces, `Simple` bilinear `Width × Length` quad subdivision, `Exact` subdivision with adjacent-strip propagation, highlighted preview lines, commit onto the active form's control cage, and clean cancel/Finish Freeform transitions.
- **Persistence**: No `MAX_PROGRAM_VERSION` bump (editing-session Freeform operation).

## Verification

- `cargo test --locked -p oblikovati-gui --lib icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`
- `cargo test --locked -p oblikovati-gui --lib freeform_subdivide_dialog`
- `cargo test --locked -p oblikovati-head --lib owner_freeform_subdivide`
- Live Wayland BDD: `OBK_BDD_ROOT=/mnt/vininas-projects/MCAD-Scenarios OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=freeform-subdivide cargo test --locked -p oblikovati-head --lib application_scenarios_use_the_native_window -- --nocapture --test-threads=1` (4/4 scenarios, 29/29 steps)
- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `cargo xtask docs && cargo xtask script-docs-check`
