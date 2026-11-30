# Part Pattern: Rectangular Pattern implementation evidence

## Summary

Implemented the Part Pattern **Rectangular Pattern** feature end-to-end across
`crates/model`, `crates/martensite`, `crates/automation`, `crates/gui`,
`crates/head`, and `crates/persistence`, preserving 100% backward compatibility
with existing v1 Rectangular Pattern documents and automation tests.

## Persisted format and versioning

- **v1 compatibility**: Existing v1 `RectangularPatternRecipe` documents (without
  `version` or `options` fields) deserialize identically and re-serialize using
  Source version `20` and Program version `25`.
- **v2 extension**: Extended options (`RectangularPatternOptions` in
  `crates/model/src/feature/rectangular_pattern/options.rs`: `pattern_mode`,
  `direction_axes`, `direction_reversed`, `distribution`,
  `irregular_distances`, `creation_method`, `orientation`, and optional
  `boundary` extents with `offset_cm`, `inclusion`, and `occurrence_base`)
  serialize with `version: 2`, Source version `70`, and Program version `80`
  (`MAX_PROGRAM_VERSION = 80`).

## Kernel and evaluation

- Generalized `PartFeatureEvaluation::evaluate_extrusion_pattern`
  (`crates/model/src/feature/part/extrusion_pattern.rs`) and added
  `PartFeatureEvaluator::evaluate_feature_pattern` +
  `CertifiedNamedSolidEvaluator::evaluate_named_feature_pattern`
  (`crates/martensite/src/prism/named/solid/feature_pattern.rs`):
  - Replicates `SketchPrism` (Join/Cut/Solid), `SketchEmboss` (Emboss from Face,
    Engrave from Face, Emboss/Engrave from Plane), and `Chamfer` (reconstructed
    exact B-rep cut wedges from named chamfer faces) across 1D/2D grids with
    spacing/distance/curve-length distributions and local irregular-distance
    overrides.
  - Enforces boundary face containment (`AllInside`, `Centroid`, and
    `OccurrenceBase`), rejecting boundary configurations where the occurrence
    base lies off-plane or excludes all occurrences with a typed error.

## Desktop UI, picking, and BDD coverage

- Enabled `3D Model > Pattern > Rectangular` on `RibbonPanel::PartPattern`
  (gated on active Part with at least one feature).
- Added dockable `PartRectangularPatternDialog`
  (`crates/gui/src/rectangular_pattern_dialog/`) with Input Geometry
  (Features/Solids), Direction A & B (axis pick, Flip, Number with inline
  validation badge, Distribution, Distance, Midplane, local Irregular Distance
  rows), Extents (Boundary, Offset, Inclusion, conditional Occurrence Base),
  Advanced Properties (`Creation Method`: Optimized / Identical / Adjust;
  `Orientation`: Identical / Direction 1), Enter-to-commit, and `"Edit
  rectangular pattern failed"` recovery modal (`Edit` / `Cancel`).
- Wired `DesktopOwner` browser feature/origin picking, viewport face/occurrence
  picking, live Martensite preview, Model Browser `Edit Feature`, and Undo/Redo.
- Verified with live native Wayland BDD tests in
  `crates/head/tests/solid-model/rectangular_pattern/` covering all 9 scenarios
  (`rectangular-pattern-01`, `01a`, `02`, `03`, `04`, `05`, `06`, `07`, `08`).
