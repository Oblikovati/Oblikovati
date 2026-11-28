# Part Pattern Mirror Implementation Evidence

## Scope

Implemented the Part Pattern **Mirror** feature (`3D Model > Pattern > Mirror`) end-to-end across model persistence, Martensite B-rep kernel evaluation, typed automation helpers, GUI ribbon/dialog, `DesktopOwner` interactive picking/preview/edit/undo-redo, and live native Wayland BDD tests.

## Architecture & Persistence

- **Model & Recipe (`crates/model/src/feature/mirror.rs`, `crates/model/src/feature/part/mirror_evaluation.rs`)**:
  - Extended `MirrorRecipe` with v2 fields (`mode`, `target_body`, `remove_original`, `solid_operation`, `compute_method`, `included_surfaces`, `plane_ref`) while maintaining 100% backward compatibility with v1 feature-mirror recipes (`version: 1`, Program v27 / Source v22).
  - Assigned v2 persisted Mirror recipes to **Program version 79 / Source version 69** (`MAX_PROGRAM_VERSION = 79`).
  - Added multi-output `BodySlot` lineage registration for solid mirrors retaining the original body and optional mirrored surface bodies.
  - Added `DocumentSnapshot::replace_mirror` for in-place Edit Feature updates.
- **Martensite B-rep Kernel (`crates/martensite/src/prism/named/solid/mirror_evaluation.rs`)**:
  - Real B-rep reflection via `Transform3::mirror_plane` + `BRepBuilderAPITransform` for solid bodies (retain original as new solid, remove original replacing target body, or join/fuse) and included surface shells (`from_mirror_shell`).
  - Feature mirror for `SketchPrism` (via extrusion pattern pipeline), `SketchEmboss` (real reflected tool solid Boolean in `Identical`/`Optimized`, typed failure in `Adjust`), and `Chamfer`/`Fillet` (reflected live edge matching + `chamfer_v2_candidate`/`fillet_v2_candidate`, with graceful lineage preservation when no reflected live edge exists in `Identical`/`Optimized` and typed failure in `Adjust`).
- **Automation (`crates/automation/src/mirror.rs`)**:
  - Typed `MirrorInputs`, `PreparedMirror`, `build_mirror_definition`, `prepare_mirror_definition`, and `replace_mirror`.
- **GUI & DesktopOwner (`crates/gui/src/mirror_dialog/`, `crates/head/src/owner_mirror*.rs`)**:
  - Enabled `Mirror` in `RibbonPanel::PartPattern` with canonical icon `cmd-model-mirror-32.svg`.
  - Implemented dockable `Mirror` Properties panel with Features vs Solid mode switching (preserving mirror plane highlight across mode switch), Features/Solids/Mirror Plane/Include Work-Surface Features selectors, YZ/XZ/XY origin plane shortcuts, expandable Creation Method (`Optimized`, `Identical`, `Adjust`, default `Identical`), Remove Original, and the `Edit Mirror Pattern Failure` modal with expandable error tree.
  - Wired `DesktopOwner` browser & viewport picking, live mirror-plane datum overlay preview (`owner_datum_overlay.rs`), live 3D geometry preview, Model Browser `Edit Feature`, and Undo/Redo checkpoints.

## Verification

- `crates/model`: Mirror v1 backward-compatibility & v2 solid/surface validation unit tests (2/2 passed).
- `crates/persistence`: `package_work_planes` version boundary tests updated to Program v79/80 (10/10 passed).
- `crates/martensite`: `mirror_replay` certified B-rep tests (3/3 passed: solid retain/remove + included surface + v79 package round-trip, Emboss Identical vs Adjust failure, symmetric Chamfer mirror).
- `crates/automation`: unit tests (77/77 passed).
- `crates/gui`: `mirror_dialog` unit test (1/1 passed) and `ribbon_click` integration suite (49/49 passed).
- `crates/head`: Live native Wayland BDD suite `OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=mirror` covering all 7 scenarios / 52 steps in `mirror.feature` (7/7 scenarios, 52/52 steps passed).
