# Bend Part Implementation Evidence (`#3918`)

## Scope

End-to-end Rust port of **3D Model > Modify > Bend Part** covering all 7
scenarios in `solid-model/bend-part/bend-part.feature`.

## Architecture & Version Slots

- **Program format**: `v85` (`MAX_PROGRAM_VERSION = 85` in
  `crates/model/src/feature/work_plane/collection/version.rs`)
- **Source recipe format**: `v75` (`WorkPlaneDefinitionRecipe::BendPart` in
  `crates/model/src/feature/work_plane/recipe_versions.rs`)

### Model & Persistence (`crates/model`, `crates/persistence`)

- Added `crates/model/src/feature/bend_part.rs` defining `BendMethod`
  (`RadiusAndAngle`, `RadiusAndArcLength`, `ArcLengthAndAngle`), `BendSide`
  (`First`, `Second`, `Both`), `BendDirection` (`Up`, `Down`),
  `BendPartRecipe`, `BendPartDefinition`, and `ResolvedBendPart` with
  validation across all three parameter methods and read-footprint attribution
  for both the target body feature and the bend-line sketch.
- Added `crates/model/src/feature/part/bend_part_evaluation.rs` to resolve the
  active target solid body and the bend sketch line on its converged sketch
  plane, evaluate via `PartFeatureEvaluator::evaluate_bend_part`, verify body
  lineage, and replace the solid body in-place.
- Added transactional `DocumentSnapshot::{create_bend_part, edit_bend_part}` in
  `crates/model/src/history/bend_part_create.rs` and updated
  `crates/persistence/tests/package_work_planes.rs` program version boundary to
  `85` / `86`.

### Martensite B-rep Bend Evaluation (`crates/martensite`)

- Added `crates/martensite/src/bend_part.rs` and
  `crates/martensite/src/bend_part_geom.rs` implementing real B-rep solid
  bending:
  - Constructs a cutting plane through the resolved sketch bend line normal to
    `plane_normal × line_dir` and splits the target solid via
    `BRepAlgoAPISplitter` into two halves.
  - Extracts the planar cross-section face(s) on the cut plane and computes the
    offset bend axis outside the cross-section by `radius_cm` in the selected
    `BendDirection`.
  - Constructs an exact analytic cylindrical bend elbow solid via
    `BRepPrimAPIMakeRevol`, rigidly rotates the moving flange(s) via
    `BRepBuilderAPITransform`, and fuses the pieces via
    `BRepAlgoAPIBooleanOperation` (`Operation::Fuse`) for `BendSide::First`,
    `BendSide::Second`, and `BendSide::Both`.
  - Validates the resulting B-rep solid with `checked_shape::require_geometry`
    and positive analytic volume, preserving primary body lineage via
    `BlendNamedTopology::from_tagged_preserving_body`.

### Automation (`crates/automation`)

- Added `crates/automation/src/bend_part.rs` (`BendPartInputs`,
  `PreparedBendPart`, `prepare_bend_part_definition`,
  `build_bend_part_definition`, `replace_bend_part`) naming committed features
  `Bend Part1`, `Bend Part2`, etc.

### GUI & Desktop Host (`crates/gui`, `crates/head`)

- Wired `3D Model > Modify > Bend Part` in
  `crates/gui/src/ribbon_panel_additional/commands.rs` to dispatch
  `GuiShellAction::BendPart(GuiBendPartAction::Open)` while preserving the
  command-context prerequisite notice for `ribbon-panel-expansion`.
- Added dockable `Bend Part` Properties panel
  (`crates/gui/src/bend_part_dialog/{mod,types,controls}.rs`):
  - `Bend Line` (`1 Line`) and `Solid` (`1 Solid`) selectors with `OK` disabled
    until both required selections and parameters are valid.
  - `Side` (`Side 1`, `Side 2`, `Both Sides`), `Direction` (`Direction 1`,
    `Direction 2`), `Method` (`Radius and Angle`, `Radius and Arc Length`,
    `Arc Length and Angle` with synchronized `10 mm`, `90 deg`, `15.70796 mm`
    fields), collapsible `Advanced Properties` with checked `Bend Minimum`,
    and `OK` / `Cancel` footer.
- Added `crates/head/src/owner_bend_part{,_pick,_seed}.rs` for viewport sketch
  line picking (rejecting model edges), solid body picking, live replacement
  preview, Model Browser double-click `Edit Feature`, cancel restoration, and
  Undo/Redo checkpoint commit.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `cargo xtask docs && cargo xtask script-docs-check`
- `cargo test --locked -p oblikovati-model --lib bend_part`
- `cargo test --locked -p oblikovati-persistence --test package_work_planes`
- `cargo test --locked -p oblikovati-martensite --lib bend_part`
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`
- `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=bend-part`):
  7/7 scenarios (51/51 steps) passed against authentic fixtures
  `fixtures/cad/blank-metric-part.opd`,
  `fixtures/cad/fillet-circular-edge-candidate.opd`, and
  `fixtures/cad/bend-part/block-crossing-line.opd`.
