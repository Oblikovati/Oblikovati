# Part Pattern Circular Pattern Implementation Evidence

## Scope

Implemented the Part Pattern **Circular Pattern** feature (`3D Model > Pattern > Circular`) end-to-end across model persistence, Martensite B-rep kernel evaluation, typed automation helpers, GUI ribbon/dialog, `DesktopOwner` interactive picking/preview/edit/undo-redo, and live native Wayland BDD tests.

## Architecture & Persistence

- **Model & Recipe (`crates/model/src/feature/circular_pattern.rs`, `circular_pattern_options.rs`, `crates/model/src/feature/part/circular_pattern_evaluation.rs`)**:
  - Extended `CircularPatternRecipe` with v2 fields (`axis_ref`, `orientation`, `base_point`, `irregular_members`, `compute_method`, `extents` with `boundary_face`, `offset_cm`, `inclusion`, and `occurrence_base`) while maintaining 100% backward compatibility with v1 circular pattern recipes (`version: 1`, Program v26 / Source v21).
  - Assigned v2 persisted Circular Pattern recipes to **Program version 81 / Source version 71** (`MAX_PROGRAM_VERSION = 81`).
  - Added per-member irregular angle overrides (`occurrence_angles`, `occurrences_on_axis`) retained across distribution and angle changes, plus `DocumentSnapshot::replace_circular_pattern` for in-place Edit Feature updates.
- **Martensite B-rep Kernel (`crates/martensite/src/prism/named/solid/circular_pattern_evaluation.rs`)**:
  - Real B-rep circular pattern evaluation for `SketchPrism` (via extrusion pattern pipeline) and non-extrusion features (`SketchEmboss` rotational and fixed-orientation arrays, `Chamfer`, `Fillet`), count=1 body preservation with verified lineage, and typed kernel refusal for `Optimized` (`Edit circular pattern failed: one or more feature occurrences failed to execute.`).
- **Automation (`crates/automation/src/circular_pattern.rs`)**:
  - Typed `CircularPatternInputs`, `PreparedCircularPattern`, `build_circular_pattern_definition`, `prepare_circular_pattern_definition` (`Circular Pattern1`, ...), and `replace_circular_pattern`.
- **GUI & DesktopOwner (`crates/gui/src/circular_pattern_dialog/`, `crates/head/src/owner_circular_pattern*.rs`)**:
  - Enabled `Circular` in `RibbonPanel::PartPattern` with canonical icon `cmd-model-circular-pattern-32.svg`.
  - Implemented dockable `Circular Pattern` Properties panel supporting Features & Rotation Axis selectors, Count (with Enter submission and `>= 1` validation indicator), Angle, Distribution (`Incremental` / `Fitted`), Orientation (`Rotational` / `Fixed` with `Base Point`), Irregular Angles rows (`Select Members` / `1 Member` + editable angle), expandable `Extents` (`Boundary`, `Offset`, `Inclusion`: `Centroid` / `Entire` / `Base Point` with `Occurrence Base`), `Creation Method` menu (`Optimized`, `Identical`, `Adjust`), and the `Edit circular pattern failed` recovery modal.
  - Wired `DesktopOwner` Model Browser, Origin (`X Axis`, `Y Axis`, `Z Axis`, `Center Point`), and 3D viewport picking (preview occurrences and planar boundary faces), live 3D Martensite geometry preview, Model Browser `Edit Feature`, and Undo/Redo checkpoints.

## Verification

- `crates/model`: Circular Pattern v1 backward-compatibility, fitted mid-plane, and v2 irregular member override unit tests (3/3 passed).
- `crates/persistence`: `package_work_planes` version boundary tests updated to Program v81/82 (10/10 passed).
- `crates/martensite`: `circular_pattern_replay` certified B-rep tests (2/2 passed: 4-occurrence 360-degree Emboss volume increase, irregular member + Fixed orientation + Extents + Program v81 round-trip + count=1 preservation + Optimized failure).
- `crates/gui`: `ribbon_click` integration suite (49/49 passed).
- `crates/head`: Live native Wayland BDD suite `OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=circular-pattern` covering all 9 scenarios / 82 steps in `circular-pattern.feature` (9/9 scenarios, 82/82 steps passed).

## M50 Bounded-Context Update (#4424)

- Added Circular Pattern body merge support in `oblikovati-part` for patterned
  solid bodies evaluated through the M50 `PartFeatureSlice` pipeline.
