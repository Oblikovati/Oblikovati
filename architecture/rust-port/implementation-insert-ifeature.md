# Insert iFeature Implementation Evidence

## Scope

Implemented the Part **Insert iFeature** command (`Manage > Insert > Insert iFeature` and **Command Search** under `3D Model > Manage > Insert`) end-to-end across typed `.oif` package reading and placement validation, GUI file picker with live preview pane, dockable placement wizard (`Position` -> `Size` -> `Precise Pos.`) with placement-error modal, `DesktopOwner` planar face picking and translucent viewport preview, and live native Wayland BDD tests.

## Architecture & Persistence

- **Automation (`crates/automation/src/insert_ifeature.rs`)**:
  - Reused the `.oif` `IFeaturePackage` JSON format introduced by Extract iFeature (`MAX_PROGRAM_VERSION` unchanged).
  - Implemented `read_ifeature_file`, `inspect_ifeature_preview`, `pocket_rectangular_2_fillets_package`, unit parsers (`parse_ifeature_length_cm`, `parse_ifeature_angle_deg`), and `validate_ifeature_placement` returning a typed `IFeaturePlacementError` with headline `"Failed to place iFeature"` when a pocket's drafted footprint or depth exceeds the target planar face or host thickness (e.g., `1.500 in` + `2 * 0.500 in * tan(5 deg) = 40.32 mm > 40.00 mm` on the 40 × 25 × 20 mm block).
- **GUI (`crates/gui/src/insert_ifeature_dialog/`, `crates/gui/src/command_search.rs`, `crates/gui/src/ribbon_panel_contents/muted.rs`)**:
  - Enabled `Manage > Insert > Insert iFeature` with canonical `IconGlyph::InsertIFeature` (`cmd-model-insert-ifeature-32.svg`) and added `Insert iFeature` (`3D Model > Manage > Insert`) to application-bar **Command Search**.
  - Implemented transient `Open` modal filtered to `iFeature Files (*.oif;*.ide)` with a live **Preview** pane displaying a procedural isometric thumbnail, filename, type, feature count, and parameter count.
  - Implemented the dockable `Insert iFeature` placement wizard registered in `DockRegistry`:
    - **Position**: prompts for a planar face, shows a green `Sketch Plane` indicator once selected, and requests a live translucent viewport preview.
    - **Size**: displays all size parameters (`Length`, `Width`, `Depth`, `Radius_corner`, `Draft`, `Radius_pocket`) with editable values and limits.
    - **Precise Pos.**: offers `Activate Sketch Edit Immediately` and `Do not Activate Sketch Edit` (default) before `Finish`.
  - Added transient `Insert iFeature Error` modal reporting `"Failed to place iFeature"` with `Cancel` dismissal; registered both modals in `crates/gui/tests/dockable_window_guard/infrastructure.rs`.
- **DesktopOwner (`crates/head/src/owner_insert_ifeature.rs`)**:
  - Routed viewport planar-face clicks via `body.face_plane` into `GuiInsertIFeatureFacePick` with computed face extents and host thickness, generated translucent 3D placement preview triangles on the selected planar face, and validated placement on `Finish`.

## Verification

- `crates/automation`: `insert_ifeature::tests` (2/2 passed: `Pocket_rectangular_2_fillets` `.oif` round-trip and drafted-footprint failure on 40×25×20 mm block; smaller pocket placement validation pass).
- `crates/gui`: `icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes` and `dockable_window_guard` passed.
- `crates/head`: Live native Wayland BDD suite `OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=insert-ifeature` covering all 4 canonical scenarios in `insert-ifeature.feature` (4/4 scenarios passed).
