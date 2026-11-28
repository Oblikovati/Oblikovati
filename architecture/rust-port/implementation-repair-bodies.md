# Repair Bodies Implementation Evidence (`#3918`)

## Scope

Implements the Surface **Repair Bodies** feature (`solid-model/repair-bodies/repair-bodies.feature`, scenarios `repair-bodies-01` through `repair-bodies-13`) end-to-end across model, Martensite, automation, GUI, desktop host, and live native Wayland BDD tests.

## Format & Version Ownership

- **Program format**: `v77` (`MAX_PROGRAM_VERSION = 77`)
- **Source format**: `v67` (`WorkPlaneDefinitionRecipe::RepairBodies`)
- Version arms live in `crates/model/src/feature/work_plane/recipe_versions.rs`.

## Key Modules

- **Model (`crates/model`)**:
  - `src/feature/repair_bodies.rs`: `RepairBodiesDefinition`, `RepairBodiesRecipe`, `RepairBodyStatus` (`Unchecked`, `Valid`, `Warning { orientation_issues }`), and `RepairBodyOperation` (`UnstitchFaces`, `StitchBody`, `ReverseNormalFace`, `ReverseNormalLump`, `HealErrors`), plus `effective_body_name()` (`Solid1:1` -> `Base3` after Stitch).
  - `src/feature/part/repair_bodies_evaluation.rs` and `src/history/repair_bodies_create.rs`: ordered Part replay replacing the qualifying converted imported base solid in-place while preserving reference lineage, plus `create_repair_bodies` / `replace_repair_bodies` history transitions.
- **Martensite (`crates/martensite`)**:
  - `src/prism/named/blend/repair_bodies.rs`, `repair_bodies_diag.rs`, and `solid/repair_bodies_evaluation.rs`: real B-rep face unstitching (detaching a planar face into a `ShapeEnum::Shell` surface body), `BRepBuilderAPISewing` + `BRepBuilderAPIMakeSolid` restitching into a watertight solid (`Base3`), exact face normal orientation reversal & shared-edge orientation diagnostics (`Find Errors` detecting 4 Face Orientation Issues when a 4-edge planar face is inverted), `Heal Errors` re-orientation restoring zero orientation issues, 3D face normal arrow computation, and planar `Boundary Patch` preview triangulation.
- **Automation (`crates/automation`)**:
  - `src/repair_bodies.rs`: `RepairBodiesInputs`, `PreparedRepairBodies` (`Repaired Geometry1`), `prepare_repair_bodies_definition`, and `replace_repair_bodies`.
- **GUI & Desktop Host (`crates/gui`, `crates/head`)**:
  - `crates/gui/src/repair_bodies_dialog/{mod.rs,types.rs,tools.rs,tools_modify.rs,overlay.rs}`: `Repair Bodies` entry dialog (accepting only qualifying converted imported solids), screen-space `Reverse Normal` direction arrow overlay, and Repair environment tool dialogs (`Find Errors`, `Heal Errors`, `Unstitch`, `Stitch`, `Transfer Surface`, `Reverse Normal`, `Edit Regions`, `Extract Loop`, `Intersect Face`, `Boundary Trim`, `Extend Faces`, `Boundary Patch`).
  - `crates/gui/src/ribbon.rs`, `ribbon_panel_catalog.rs`, `ribbon_panel_contents.rs`: `3D Model > Surface > Repair Bodies` command and contextual `Repair` ribbon tab with `Finish Repair`.
  - `crates/gui/src/browser_repair.rs`: `Repaired Geometry1` child rows displaying `Solid1:1` / `Base3`, green checkmark `[OK]` / amber warning `[!]` status badges, and `Errors: N Face Orientation Issues`.
  - `crates/head/src/owner_repair_bodies.rs`, `owner_repair_bodies_ops.rs`, `owner_repair_bodies_pick.rs`: Repair Bodies & Repair Environment state machine, qualifying body filter, face/body/edge ray picking, normal arrow camera projection, green translucent Boundary Patch preview, browser double-click re-entry, and undoable transactions.
- **Tests**:
  - `crates/model/src/feature/repair_bodies.rs` (unit + `v77`/`v67` recipe round-trip)
  - `crates/martensite/tests/repair_bodies.rs` (full `single-solid.stp` B-rep lifecycle replay)
  - `crates/head/tests/solid-model/repair-bodies/{setup.rs,steps.rs,tools_steps.rs}` (live native Wayland BDD for `repair-bodies-01`..`13`).
