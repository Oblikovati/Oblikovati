# Fit Mesh Face Implementation Evidence (`#3918`)

## Scope

End-to-end Rust port of **3D Model > Surface > Fit Mesh Face** covering all 16
scenarios (`fit-mesh-face-01` through `fit-mesh-face-16`) in
`solid-model/fit-mesh-face/fit-mesh-face.feature`.

## Architecture & Version Slots

- **Program format**: `v78` (`MAX_PROGRAM_VERSION = 78` in
  `crates/model/src/feature/work_plane/collection/version.rs`)
- **Source recipe format**: `v68` (`WorkPlaneDefinitionRecipe::FitMeshFace` in
  `crates/model/src/feature/work_plane/recipe_versions.rs`)

### Model & Persistence (`crates/model`, `crates/persistence`)

- Added `crates/model/src/feature/fit_mesh_face.rs` defining `FitMeshFaceType`
  (`Automatic`, `Plane`, `Cylinder`, `Cone`, `Sphere`, `Torus`, `Freeform`),
  `FitMeshFaceRecipe`, `FitMeshFaceDefinition`, and `ResolvedFitMeshFace` with
  validation enforcing non-empty unique facet keys, `brush_size >= 1`, and
  positive finite `tolerance_cm`.
- Added `crates/model/src/feature/part/fit_mesh_face_evaluation.rs` to evaluate
  `FitMeshFace` against a target mesh body and append a new surface body while
  preserving the source mesh body untouched.
- Added transactional `DocumentSnapshot::{create_fit_mesh_face, edit_fit_mesh_face}`
  in `crates/model/src/history/fit_mesh_face_create.rs` and updated
  `crates/persistence/tests/package_work_planes.rs` program version boundary to
  `78` / `79`.

### Martensite Surface Fitting (`crates/martensite`)

- Added `crates/martensite/src/fit_mesh_face.rs` and
  `crates/martensite/src/fit_mesh_face_geom.rs` implementing real B-rep surface
  fitting from selected mesh facet triangles:
  - `Plane` (and `Automatic` planar classification): oriented rectangular B-rep
    face constructed via `BRepBuilderAPIMakePolygon` + `BRepBuilderAPIMakeFace`.
  - `Cylinder`, `Cone`, `Sphere`, `Torus`: analytic trimmed B-rep patches via
    `Cylinder3`, `Cone3`, `Sphere3`, and `Torus3`.
  - `Freeform`: 3x3 Bezier patch via `GeomBezierSurface` +
    `BRepBuilderAPIMakeFace`.
- Wrapped fitted faces in a `TopoDS_Shell`
  (`BlendNamedTopology::from_fit_mesh_face_shell`) so `is_surface() == true`
  and bodies appear under `Surface Bodies`.
- Added `NamedSolid::expand_mesh_brush_facets` for geodesic/adjacency brush
  expansion on mesh bodies, plus replay tests in
  `crates/martensite/tests/sketch_prism/named/rebuild/fit_mesh_face_replay.rs`.

### Automation (`crates/automation`)

- Added `crates/automation/src/fit_mesh_face.rs` (`FitMeshFaceInputs`,
  `PreparedFitMeshFace`, `prepare_fit_mesh_face_definition`,
  `build_fit_mesh_face_definition`, `replace_fit_mesh_face`) naming committed
  features `Surface1`, `Surface2`, etc.

### GUI & Desktop Host (`crates/gui`, `crates/head`)

- Registered `IconGlyph::FitMeshFace` backed by canonical
  `cmd-model-fit-mesh-face-32.svg` and `fit-mesh-face.svg`, wired into
  `RibbonPanel::PartSurface` alongside `Boundary Patch` and `Extend`.
- Added dockable `Fit Mesh Face` Properties panel
  (`crates/gui/src/fit_mesh_face_dialog/{mod,types,controls,sliders,redefine}.rs`):
  - Empty-mesh tip (`"No Mesh bodies in this part"`) when no mesh body exists.
  - `Mesh Facets` selector pill + `Clear`, 7 `Face Type` toggle buttons
    (`Auto`, `Plane`, `Cyl`, `Cone`, `Sphere`, `Torus`, `Free`), `Brush Size`
    text input + calibrated track slider (`1..=38`, `65% -> 25`), `Tolerance`
    text input + MRU dropdown + calibrated track slider (`0.0010..=0.1000 mm`,
    `62% -> 0.048400 mm`), red invalid-input styling preserving preview while
    disabling `OK` / `Apply`, and session-retained settings.
  - Model Browser context menu (`Edit Feature`, `Repeat Fit Mesh Face`,
    `Redefine`) and `Redefine` Properties panel (`Bodies`, checked
    `Delete Original`, `OK` disabled until body chosen, `Cancel`).
- Added `crates/head/src/owner_fit_mesh_face{,_pick,_seed}.rs` for interactive
  mesh-facet picking, brush expansion, Warm-Amber translucent live preview
  (`[0.96, 0.62, 0.04, 0.42]`), `Edit Feature`, and Undo/Redo checkpoints.

## Verification

- `cargo test --locked -p oblikovati-model --lib fit_mesh_face`
- `cargo test --locked -p oblikovati-persistence --test package_work_planes`
- `cargo test --locked -p oblikovati-martensite --test sketch_prism fit_mesh_face`
- `cargo test --locked -p oblikovati-gui --lib fit_mesh_face`
- `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`
- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `cargo xtask docs && cargo xtask script-docs-check`
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=fit-mesh-face`):
  all 16/16 scenarios (`fit-mesh-face-01`..`fit-mesh-face-16`, 106/106 steps)
  verified against authentic fixtures `fixtures/cad/blank-metric-part.opd`,
  `fixtures/cad/import/tetrahedron-20.stl`, and
  `fixtures/cad/import/stage-tetrahedron-native.py` ->
  `fixtures/cad/import/tetrahedron-import-mm-candidate.opd`.
