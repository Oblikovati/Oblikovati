# Part Modify Move Bodies Implementation Evidence

## Scope

Implemented the canonical Part Modify **Move Bodies** feature (`3D Model > Modify (expanded) > Move Bodies`) end-to-end across model v2 persistence, typed automation edit helpers, dockable GUI Properties panel, `DesktopOwner` interactive picking/preview/edit/3D axis overlays/undo-redo, and live native Wayland BDD tests.

## Architecture & Persistence

- **Model & Recipe (`crates/model/src/feature/move_body.rs`, `crates/model/src/history/move_body_create.rs`)**:
  - Extended `MoveBodyRecipe` with optional v2 `metadata: Option<Vec<MoveBodyOperationMeta>>` storing ray/rotation axis labels (`X Axis`, `Y Axis`, `Z Axis`, or work axis name) and `reversed` direction flags while maintaining 100% backward compatibility with v1 Move Bodies recipes (`version: 1`, Program v23 / Source v18, including `fixtures/cad/move-bodies/move-x10.opd`).
  - Assigned v2 persisted Move Bodies recipes to **Program version 83 / Source version 73** (`MAX_PROGRAM_VERSION = 83`).
  - Added `DocumentSnapshot::replace_move_body` for transactional in-place Edit Feature updates.
- **Automation (`crates/automation/src/move_body.rs`)**:
  - Added `build_move_body_definition`, `prepare_move_body_with_metadata`, and `replace_move_body` for metadata-preserving creation and in-place editing.
- **GUI (`crates/gui/src/move_body_dialog/`)**:
  - Replaced the minimal single-file dialog with a modular dockable `Move Bodies` Properties panel (`mod.rs`, `types.rs`, `controls.rs`):
    - Interactive `Bodies` selector (starts unselected on fresh open so `OK` and `Apply` are disabled before selection; supports viewport body picking, browser body picking, and Clear).
    - Multi-entry `Move List` with `Click to add` and per-entry removal.
    - Three-choice entry type selector: `Free drag` (`X Offset`, `Y Offset`, `Z Offset`), `Move along ray` (`Offset`, `Direction` selector with `X Axis`/`Y Axis`/`Z Axis` shortcuts and browser Origin axis picking, `Reverse Direction`), and `Rotate about line` (`Angle`, `Rotate Axis` selector with `X Axis`/`Y Axis`/`Z Axis` shortcuts and browser Origin axis picking, `Reverse Direction`).
    - `OK` / `Apply` / `Cancel` / `Done` footer: `OK` and `Apply` remain disabled until a body is selected and every ray/rotation entry has an axis; `Apply` commits the move, keeps the dialog open with selection reset, and changes `Cancel` to `Done`.
    - Full `Edit Feature` hydration from `browser.move_body_edits` via Model Browser double-click or context menu.
- **DesktopOwner (`crates/head/src/owner_move_body.rs`, `crates/head/src/owner_move_body_seed.rs`, `crates/head/src/owner_datum_overlay.rs`)**:
  - Wired viewport and browser body/axis picking, live in-place edit preview, transactional create/edit with checkpoints (Undo/Redo), edit-seed hydration, and 3D blue axis + directional arrowhead / rotation arc overlays that flip when direction is reversed.

## Verification

- `crates/model`: `move_body_inputs` unit tests (5/5 passed, including v2 metadata validation and round-trip).
- `crates/persistence`: `package_move_body` (2/2 passed, verifying v1 backward compatibility and v2 Program v83 / Source v73 round-trip) and `package_work_planes` version boundary tests updated to Program v83/84 (10/10 passed).
- `crates/martensite`: `move_body_replay` certified B-rep rigid motion tests passed.
- `crates/gui`: `move_body` unit tests (7/7 passed) and `ribbon_click` integration suite passed.
- `crates/head`: `move_body_scene` owner tests (3/3 passed) and live native Wayland BDD suite `OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=move-bodies` covering all 9 scenarios / 49 steps in `move-bodies.feature` (9/9 scenarios, 49/49 steps passed).
