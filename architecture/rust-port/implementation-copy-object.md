# Part Modify Copy Object — Implementation Evidence

Refs `#3918`.

## Summary

Implemented the canonical **3D Model > Modify > Copy Object** feature end-to-end across
`oblikovati-model`, `oblikovati-persistence`, `oblikovati-martensite`,
`oblikovati-automation`, `oblikovati-gui`, and `oblikovati-head`.

## Persisted Recipe & Version Slot

- **Part program version:** `84` (`MAX_PROGRAM_VERSION = 84` in
  `crates/model/src/feature/work_plane/collection/version.rs`).
- **Source recipe version:** `74` (`WorkPlaneDefinitionRecipe::CopyObject` in
  `crates/model/src/feature/work_plane/recipe_versions.rs`).
- **Model types:** `CopyObjectMethod` (`CreateObject`, `JoinExisting`),
  `CopyObjectOutput` (`Surface`, `Composite`, `RepairedGeometry`),
  `CopyObjectRecipe`, `CopyObjectDefinition`, and `ResolvedCopyObject` in
  `crates/model/src/feature/copy_object.rs`.
- **Persistence boundary test:** Updated `crates/persistence/tests/package_work_planes.rs`
  to validate program versions `23..=84` and reject version `85`.

## Martensite Geometry Evaluation

- Implemented `CertifiedNamedSolidEvaluator::evaluate_named_copy_object` in
  `crates/martensite/src/copy_object.rs`.
- Copies all B-rep faces from isolated clones (`checked_shape::copy_shape`) of every
  selected source body (plus the existing target body for `JoinExisting`) into a
  real `TopoDS_Shell` named via `BlendNamedTopology::from_copy_object_shell` or
  `from_copy_object_shell_preserving_body`.
- Validates positive surface area (`> 1e-6 mm^2`) and exposes the result as a surface
  body (`NamedSolid::is_surface() == true`).
- Supports `Delete Original` source-body retirement and `Join Existing` target slot
  replacement in `crates/model/src/feature/part/copy_object_evaluation.rs`.

## GUI, Browser, and Desktop Owner Integration

- Wired **Copy Object** in the expanded Modify panel
  (`crates/gui/src/ribbon_panel_additional/commands.rs`) to
  `GuiShellAction::CopyObject(GuiCopyObjectAction::Open)`.
- Added the dockable **Copy Object** Properties panel
  (`crates/gui/src/copy_object_dialog/`) with:
  - `Bodies` selector (`Select Bodies`, `1 Body`, `N Bodies`),
  - `Output` method selector (`Create Object`, `Join Existing` with `Existing`
    target selector),
  - `Object` choices (`Surface`, `Composite`, `Repair` with `"Repaired Geometry"`
    tooltip),
  - `Delete Original` checkbox (checked by default on open and Redefine),
  - Live Indigo-Violet preview and `OK` / `Cancel` controls.
- Added Model Browser `Redefine` context menu (`crates/gui/src/browser_copy_object.rs`)
  and selection-only double-click behavior for `CopyObject` / `Composite` features.
- Implemented `DesktopOwner` viewport body picking, live preview projection, and
  Undo/Redo commits (`crates/head/src/owner_copy_object.rs`).

## Verification Evidence

- **Model unit test:** `cargo test --locked -p oblikovati-model copy_object` — 1 passed.
- **Persistence boundary test:**
  `cargo test --locked -p oblikovati-persistence --test package_work_planes` — passed
  (`23..=84` accepted, `85` rejected).
- **Martensite replay test:**
  `cargo test --locked -p oblikovati-martensite --test sketch_prism copy_object_replay`
  — 1 passed (verifies 2-body Composite 9-face shell, retained originals, Join Existing
  12-face shell with Delete Original, and program v84 round-trip).
- **GUI guards & ribbon tests:**
  - `cargo test --locked -p oblikovati-gui --test dockable_window_guard` — 6 passed.
  - `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`
    — 49 passed.
- **Live native Wayland BDD (`copy-object.feature`):**
  - Command: `OBK_BDD_ROOT=/mnt/vininas-projects/MCAD-Scenarios OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=copy-object cargo test --locked -p oblikovati-head --lib application_scenarios_use_the_native_window -- --nocapture --test-threads=1`
  - Result: **6/6 scenarios passed, 50/50 steps passed**.
  - Scenarios verified:
    1. `Open Copy Object`
    2. `Select a body`
    3. `Choose Join Existing`
    4. `Create a copy while retaining the source` (`Surface Bodies (7)`, `Srf7`)
    5. `Copy two bodies using the second output option` (`Composite1`, 2 solids + 1 surface)
    6. `Inspect composite redefinition` (`Composite1` panel, empty Bodies, checked Delete Original, disabled OK, Cancel closes panel)
