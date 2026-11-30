# Part Pattern Sketch Driven Pattern Implementation Evidence

## Scope

Implemented the Part Pattern **Sketch Driven Pattern** feature (`3D Model > Pattern > Sketch Driven`) end-to-end across model persistence, Martensite B-rep kernel evaluation, typed automation helpers, GUI ribbon/dialog, `DesktopOwner` interactive picking/preview/edit/undo-redo, and live native Wayland BDD tests.

## Architecture & Persistence

- **Model & Recipe (`crates/model/src/feature/sketch_driven_pattern.rs`, `crates/model/src/feature/part/sketch_driven_pattern_evaluation.rs`)**:
  - Added `SketchDrivenPatternRecipe` and validated `SketchDrivenPatternDefinition` with selected source features, 2D point sketch and entity IDs, `Identical` vs `ReferenceFace` orientation, optional named reference face, optional base point (`Vertex(Vec<u8>)` or `Coordinates([f64; 3])`), optional target body, and `Optimized`/`Identical`/`Adjust` compute methods.
  - Assigned persisted `SketchDrivenPattern` recipes to **Program version 82 / Source version 72** (`MAX_PROGRAM_VERSION = 82`).
  - Added `DocumentSnapshot::create_sketch_driven_pattern` and `DocumentSnapshot::replace_sketch_driven_pattern` for transactional create and in-place Edit Feature updates.
- **Martensite B-rep Kernel (`crates/martensite/src/prism/named/solid/sketch_driven_pattern_evaluation.rs`)**:
  - Evaluates `SketchEmboss` and `SketchPrism` seed features by constructing the seed tool solid, computing the default seed base point on the sketch plane (or using the resolved explicit base point vertex/coordinates), translating each occurrence to the resolved 3D sketch points via `RigidMotion::Translation`, and combining them with `extrusion_boolean_tools` while preserving body lineage.
  - Reports a typed occurrence execution failure (`Edit Sketch Driven Pattern Failure: one or more feature occurrences failed to execute.`) for `Optimized` edits combined with `ReferenceFace` orientation.
- **Automation (`crates/automation/src/sketch_driven_pattern.rs`)**:
  - Typed `SketchDrivenPatternInputs`, `PreparedSketchDrivenPattern`, `build_sketch_driven_pattern_definition`, `prepare_sketch_driven_pattern_definition`, and `replace_sketch_driven_pattern`.
- **GUI & DesktopOwner (`crates/gui/src/sketch_driven_pattern_dialog/`, `crates/head/src/owner_sketch_driven_pattern*.rs`)**:
  - Enabled `Sketch Driven` in `RibbonPanel::PartPattern` with canonical icon `cmd-model-sketch-driven-pattern-32.svg`.
  - Implemented dockable `Sketch Driven Pattern` Properties panel grouped into Input Geometry (`Features`, auto-selected `Sketch Point` with `Clear`, `Base Point`), Placement (`Orientation` toggling `Identical` vs `Reference Face` with conditional `Reference Face` selector), and Output Geometry (`Solids`, expandable `Creation Method` offering `Optimized`, `Identical`, and `Adjust`), plus the `Edit Sketch Driven Pattern Failure` modal with expandable error tree.
  - Wired `DesktopOwner` auto-detection of completed point sketches, interactive browser and 3D viewport picking (features, planar faces, solid vertices, bodies), live 3D geometry preview, Model Browser `Edit Feature`, and Undo/Redo checkpoints.

## Verification

- `crates/model`: `sketch_driven_pattern` recipe validation, orientation requirement, and read-footprint unit tests (2/2 passed).
- `crates/persistence`: `package_work_planes` version boundary tests updated to Program v82/83 (10/10 passed).
- `crates/martensite`: `sketch_driven_pattern_replay` certified B-rep tests (2/2 passed: raised Emboss occurrence volume/face verification + v82/v72 package round-trip, corner vertex Base Point shift + Optimized Reference Face failure).
- `crates/gui`: `sketch_driven_pattern_dialog` unit test (1/1 passed) and `ribbon_click` integration suite (passed).
- `crates/head`: Live native Wayland BDD suite `OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=sketch-driven-pattern` covering all 8 scenarios / 67 steps in `sketch-driven-pattern.feature` (8/8 scenarios, 67/67 steps passed).
