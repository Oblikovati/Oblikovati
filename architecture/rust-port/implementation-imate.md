# Part Author iMate Implementation Evidence

## Scope

Implemented the Part Author **iMate** feature (`Manage > Author > iMate`) end-to-end across model persistence, Martensite B-rep face verification, typed automation helpers, GUI ribbon/dialog/browser folder, `DesktopOwner` interactive picking/preview/edit/suppression/undo-redo, and live native Wayland BDD tests.

## Architecture & Persistence

- **Model & Recipe (`crates/model/src/feature/imate.rs`, `crates/model/src/feature/part/imate_evaluation.rs`, `crates/model/src/history/imate_create.rs`)**:
  - Introduced `IMateCategory` (`Assembly`, `Motion`), `IMateAssemblyType` (`Mate`, `Angle`, `Tangent`, `Insert`), `IMateMotionType` (`Rotation`, `RotationTranslation`), `IMateSolution`, `IMateRecipe`, `IMateDefinition`, and `ResolvedIMate`.
  - Assigned persisted iMate recipes to **Program version 88 / Source version 78** (`MAX_PROGRAM_VERSION = 88`) with exact recipe equality in `WorkPlaneDefinition::same_recipe`.
  - Added `DocumentSnapshot::create_imate` and `DocumentSnapshot::edit_imate`, with feature suppression and rename persisted through `FeatureSequence`.
- **Martensite B-rep Kernel (`crates/martensite/src/prism/named/solid/imate_evaluation.rs`)**:
  - Non-destructive B-rep face verification resolving `input.entity` against the live solid via `NamedSolid::native_face`, preserving body lineage, finish face colors, and thread overlays, and rejecting missing faces with typed `PartFeatureFailure::Kernel`.
- **Automation (`crates/automation/src/imate.rs`)**:
  - Typed `IMateFeatureInputs`, `PreparedIMate`, `build_imate_definition`, `next_imate_name` (`iMate:1`, `iMate:2`, ...), `prepare_imate_definition`, and `replace_imate`.
- **GUI & DesktopOwner (`crates/gui/src/imate_dialog/`, `crates/gui/src/browser_imate.rs`, `crates/head/src/owner_imate*.rs`)**:
  - Enabled `iMate` in `Manage > Author` (`RibbonPanel::ManageAuthor`) with canonical SVG icon `cmd-model-imate-32.svg`.
  - Implemented the dockable `Create iMate` / `Edit iMate` dialog supporting `Assembly` (`Mate`, `Angle`, `Tangent`, `Insert`) and `Motion` (`Rotation`, `Rotation-Translation`) tabs, `Offset` / `Angle` / `Ratio` fields, dynamic `Solution` icons, reselection prompts on `Tangent` / `Insert`, `Suppress` checkbox, expandable `Name` / `Limits` (`Maximum` and `Minimum` auto-initialized from current `Offset` as `2.000 mm`) / `Matching List` (`Add`, `Move Up`, `Move Down`, `Remove`), and `OK` / `Apply` / `Cancel`.
  - Added the Model Browser `iMates` folder with grayed suppressed row rendering (`iMate:1 (suppressed)`), `Edit iMate` context/double-click reopening, and `DesktopOwner` viewport face picking, face highlighting, certified preview, and Undo/Redo checkpoints.

## Verification

- `crates/model`: `feature::imate::tests::imate_recipe_validates_entity_version_and_matching_list` (1/1 passed).
- `crates/persistence`: `package_work_planes` version boundary tests updated to Program v88/89 (10/10 passed).
- `crates/martensite`: `imate_replay` certified B-rep tests (2/2 passed: planar side-face creation, offset/limits/matching-list edit, suppression/unsuppression, v88/v78 round-trip, and missing face rejection).
- `crates/gui`: `dockable_window_guard` and `ribbon_click` integration suites passed.
- `crates/head`: Live native Wayland BDD suite `OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=imate` covering all 9 scenarios / 50 steps in `imate.feature` (9/9 scenarios, 50/50 steps passed).
