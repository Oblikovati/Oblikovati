# Shape Generator Implementation Evidence

## Scope

Implemented the canonical **`solid-model/shape-generator`** feature end-to-end across domain model, optional document package persistence, solver readiness and optimization evaluation, HTML report and ASCII STL export, GUI Analysis ribbon/study browser/dockable dialogs/viewport mass HUD, `DesktopOwner` viewport face/edge picking and 3D glyph/mesh/result overlays, and live native Wayland BDD tests.

## Architecture & Persistence

- **Domain Model & Solver (`crates/model/src/shape_generator/`)**:
  - Added `ShapeGeneratorStudy`, `ShapeGeneratorSettings` (`ReduceByPercent` / `TargetMass`, `MinimumMemberSize` validation rejecting `<= 0 mm` when checked), `ShapeGeneratorMeshSettings` (average/minimum element size, grading factor, maximum turn angle), `PreserveRegionEntry` (`Box` / `Cylinder`), `SymmetryPlaneEntry`, `StudyConstraint` (`Fixed`, `Frictionless`, `Pin` with radial/axial/tangential toggles), `StudyLoad` (`Force` with vector components, `Pressure`, `Gravity` with reverse & vector components, `Moment`, `Bearing`), and `ShapeGeneratorResult`.
  - Added `evaluate_readiness` (single-body requirement, missing load/constraint diagnostics, and load-on-fixed-face warning) and `run_study` (non-zero strain energy check when all loads act only on fixed faces; reduced mass computation when an active load is present).
  - Added `render_html_report` (standalone HTML report) and `write_ascii_stl` (valid ASCII STL mesh export).
- **Persistence (`crates/persistence/src/package/shape_generator.rs`, `validation.rs`, `snapshot.rs`)**:
  - Persisted study metadata in an optional top-level `shapeGenerator` YAML section on part `DocumentPackage`s without bumping `MAX_PROGRAM_VERSION`, keeping persistence disjoint from parallel feature branches.
- **GUI & Iconography (`crates/gui/src/shape_generator/`, `crates/gui/assets/`)**:
  - Added canonical SVG icon `cmd-model-shape-generator-32.svg` and role-sentinel command icon `shape-generator.svg`.
  - Added `GuiAuthoringContext::ShapeGenerator`, contextual `RibbonTab::Analysis` (Manage, Geometry, Constraints, Loads, Mesh, Generate, Export, Return), `Shape Generator` entry on 3D Model (`PartExplore` / `PartShapeGenerator`), and the Shape Generator Study Browser tree (with promoted result row in the 3D Model browser).
  - Added dockable dialogs (`Shape Generator Settings`, `Preserve Region`, `Symmetry Plane`, `Mesh Settings`, `Fixed Constraint`, `Frictionless Constraint`, `Pin Constraint`, `Force`/`Edit Force`, `Pressure`/`Edit Pressure`, `Gravity`, `Moment`, `Bearing Load`, `Generate Shape`, `Promote Shape`, `Report`) registered with `DockRegistry`, plus transient introductory/notice modals and viewport mass HUD registered in `dockable_window_guard/infrastructure.rs`.
- **DesktopOwner & Viewport (`crates/head/src/owner_shape_generator*.rs`)**:
  - Wired environment entry/intro acknowledgement/Finish Analysis, live B-rep face and exact edge picking (`append_edge_candidates`), 3D viewport overlays (cylindrical/box preserve regions, shaded symmetry planes, force/pressure/gravity/circular-moment/bearing arrows, triangular mesh view toggle, and generated shape result mesh), HTML report creation, and STL/Current Part promotion.

## Verification

- `crates/model`: `shape_generator::tests` (6/6 passed).
- `crates/persistence`: `package::shape_generator::tests` (2/2 passed).
- `crates/gui`: `dockable_window_guard` (6/6 passed) and `ribbon::tests` (passed).
- `crates/head`: Live native Wayland BDD suite `OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=shape-generator` covering all 30 scenarios / 173 steps in `shape-generator.feature` (30/30 scenarios, 173/173 steps passed).
