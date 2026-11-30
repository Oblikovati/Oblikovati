# Part Author Extract iFeature Implementation Evidence

## Scope

Implemented the Part Author **Extract iFeature** feature (`Manage > Author > Extract iFeature` and application-bar **Command Search**) end-to-end across model sketch inspection, typed automation extraction and `.oif` serialization, GUI command search and dockable Extract iFeature dialog with transient Save As and Punch Placement Sketch warning modals, `DesktopOwner` browser/viewport feature selection, and live native Wayland BDD tests.

## Architecture & Persistence

- **Model & Automation (`crates/model/src/sketch/center_point.rs`, `crates/automation/src/extract_ifeature.rs`)**:
  - Exposed `Sketch2D::center_point_count()` to count explicit center marks on a sketch.
  - Implemented `inspect_extractable_feature(snapshot, feature_id)` to resolve a feature's `FeatureReadFootprint` into sorted `ExtractedFeatureParameter` rows (displaying length/angle values in document units such as `8 mm` with default prompts like `Enter Distance`), derived `Profile Plane1` / `Pick Profile Plane` position geometry, and `PunchSketchEligibility` (requiring exactly one center mark on the consumed placement sketch).
  - Implemented `IFeaturePackage` and `write_ifeature_file(path, package)` to serialize validated reusable iFeature definitions to `.oif` JSON files.
- **GUI & Command Search (`crates/gui/src/command_search.rs`, `crates/gui/src/extract_ifeature_dialog/`, `crates/gui/src/ribbon_panel_contents/appearance_other.rs`)**:
  - Added application-bar **Command Search** (search button and `Ctrl+Shift+P` popup) filtering enabled commands including `Extract iFeature`.
  - Added `Extract iFeature` to `Manage > Author` (`RibbonPanel::ManageAuthor`) with canonical SVG icon `cmd-model-extract-ifeature-32.svg`.
  - Implemented the dockable `Extract iFeature` dialog registered in `DockRegistry` with `Standard iFeature` / `Sheet Metal Punch iFeature` mode selector, `Selected Features` tree, `>>` and `<<` parameter transfer controls, `Size Parameters` (`Name`, `Value`, `Limit`, `Prompt`), `Position Geometry` (`Name`, `Prompt`), Punch manufacturing (`Punch ID`, `Custom Depth`) and `Simplified Representation` controls, and `Save` / `Cancel` footer.
  - Added transient modals `Save As` (`iFeature Files (*.oif;*.ide)`, default `iFeature1.oif`) and `Punch Placement Sketch` warning modal, both registered in `crates/gui/tests/dockable_window_guard/infrastructure.rs`.
- **DesktopOwner (`crates/head/src/owner_extract_ifeature.rs`)**:
  - Routed Model Browser feature clicks and viewport face clicks while Extract iFeature is active into `GuiExtractIFeaturePick` via `inspect_extractable_feature`, synced live dialog state, and dispatched `.oif` writes through `write_ifeature_file`.

## Verification

- `crates/automation`: `extract_ifeature::tests` (2/2 passed: extrusion parameter/position-geometry inspection, 0/1/2 center-mark punch eligibility, and `.oif` round-trip write/read).
- `crates/gui`: `dockable_window_guard` integration suite passed.
- `crates/head`: Live native Wayland BDD suite `OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=extract-ifeature` covering all 4 canonical scenarios in `extract-ifeature.feature` (4/4 scenarios passed).
