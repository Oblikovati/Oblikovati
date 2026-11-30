# Implementation evidence: Part Freeform Quadball (`solid-model/freeform-quadball`)

Status: **Implemented and verified** (`Refs #3918`).

## Architecture & Scope

- **Model & Persistence (`crates/model`, `crates/persistence`)**:
  - Extended `FreeformPrimitive` with `Quadball(FreeformQuadballSpec)` (defaults: Radius `50 mm` / `5.0 cm`, Faces `2 Span` with minimum `1 Span`, X/Y/Z symmetry flags cleared) and `ResolvedFreeformPrimitive::Quadball(ResolvedFreeformQuadball)`.
  - Gated Part program version **v94** (`MAX_PROGRAM_VERSION = 94`) and source version **v84** when a `FreeformRecipe` contains a `Quadball` primitive, while preserving Box-only recipes at v87/v77.
  - Updated `crates/persistence/tests/package_work_planes.rs` version boundary to `94`/`95`.
- **Certified Martensite Kernel (`crates/martensite`)**:
  - Added spherical B-rep evaluation in `crates/martensite/src/freeform.rs` using `BRepPrimAPIMakeSphere`, plane displacement transform, `BRepCheckAnalyzer` topology validation, and positive volume integral check.
  - Updated `BlendNamedTopology::from_freeform_solid` to use tagged shell naming (`"freeform"`) so single-face spherical B-reps and multi-primitive Box+Quadball compounds bind uniquely.
  - Added `crates/martensite/tests/freeform_quadball_replay.rs` verifying exact sphere volume and combined unfinished/finished Box+Quadball replay.
- **Automation (`crates/automation`)**:
  - Added and re-exported `prepare_freeform_quadball`.
- **GUI & Desktop Host (`crates/gui`, `crates/head`)**:
  - Added dockable `Quadball` dialog (`crates/gui/src/freeform_quadball_dialog/`) registered in `DockRegistry`, with placement plane/center selectors, Radius input (`50 mm`), Faces span input (`2 Span`, decrement clamped at `1 Span`), X/Y/Z symmetry checkboxes, and OK/Cancel footer.
  - Wired `Quadball` ribbon command in `PartFreeform` and `FreeformCreate` panels with `freeform-quadball.svg`.
  - Added `DesktopOwner` Quadball workflow (`crates/head/src/owner_freeform_quadball.rs`) and spherical Catmull-Clark preview mesh (`crates/head/src/owner_freeform_quadball_mesh.rs`) with curved subdivision grid lines, translucent blue symmetry guide planes, and highlighted symmetry edges.
- **Live Native Wayland BDD (`crates/head/tests/solid-model/freeform-quadball/`)**:
  - Covers all 5 canonical scenarios from `MCAD-Scenarios/features/solid-model/freeform-quadball/freeform-quadball.feature`:
    1. Place a Quadball
    2. Change the span count
    3. Enable symmetry
    4. Change radius and finish
    5. Decrease the span count and cancel
