# Implementation Evidence: Part Author Export Objects (`solid-model/export-objects`)

## Summary

Implemented the canonical `solid-model/export-objects` feature for Part Authoring in Oblikovati (Rust port, Refs `#3918`).

### Architecture & Persistence

- **Model (`oblikovati-model`)**: Added `export_objects: BTreeMap<String, bool>` to `DocumentSnapshot` and `DocumentSnapshot::same_metadata_recipe` so per-object export overrides participate in transactional Undo/Redo and dirty-state tracking without mutating the part feature timeline.
- **Persistence (`oblikovati-persistence`, `oblikovati-session`)**: Added the optional top-level `exportObjects` mapping section (`DocumentPackage::restore_export_objects` / `with_export_objects`, allowlisted in `package/validation.rs`) preserving untouched packages byte-for-byte and rejecting malformed entries without mutation.
- **GUI (`oblikovati-gui`)**:
  - Enabled `Manage > Author > Export Objects` with the canonical `cmd-model-export-objects-32.svg` icon.
  - Added the dockable `Export Objects` dialog registered in `DockRegistry`, listing all 10 canonical categories (`Solid Bodies`, `Surface Bodies`, `Blocks`, `Sketches`, `3D Sketches`, `Composite Features`, `Work Geometry`, `iMates`, `Finishes`, `Parameters`).
  - Implemented Sort selector (`Default`, `Alphabetical Ascending`, `Alphabetical Descending`, resetting to `Default` on reopen), tree icon green export overlay rendering, `Export` / `UnExport` buttons, and transactional `OK` / `Cancel` footer.
- **Desktop Owner (`oblikovati-head`)**:
  - Added `owner_export_objects.rs` with live draft export status overrides, viewport body highlighting for selected solids/surfaces, green face/marker highlighting for selected iMates, Cancel discard, and transactional `OK` commit to `DocumentSnapshot::export_objects`.

## Verification

- **Persistence tests**: `cargo test --locked -p oblikovati-persistence --test export_objects` — 2/2 passed (round-trip, untouched preservation, malformed rejection).
- **Dockable window guard**: `cargo test --locked -p oblikovati-gui --test dockable_window_guard` — 6/6 passed.
- **Live native Wayland BDD**:
  - Command: `OBK_BDD_ROOT=/mnt/vininas-projects/MCAD-Scenarios OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=export-objects cargo test --locked -p oblikovati-head --lib application_scenarios_use_the_native_window -- --nocapture --test-threads=1`
  - Result: **1 feature, 5/5 scenarios passed, 28/28 steps passed** (Select a body, Change export status, Select a sort order, Cancel an iMate status change, Accept an iMate status change).
- **Static & Docs Gates**:
  - `cargo fmt --all -- --check`
  - `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
  - `cargo xtask docs && cargo xtask script-docs-check`
