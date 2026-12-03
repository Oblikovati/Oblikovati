# ADR-0044: Explicit NURBS Authoring Aligned with Inventor & SolidWorks Object Models

- **Status:** Proposed (Aligned with `Oblikovati.API`, Inventor 2027, and SolidWorks 2027)
- **Issue:** `Oblikovati/Oblikovati#4246`
- **References:**
  - Autodesk Inventor 2027 API (`TransientGeometry`, `BSplineSurface`, `BSplineCurve`, `TransientBRep`, `SurfaceBodyDefinition`, `NonParametricBaseFeatures`)
  - SOLIDWORKS 2027 API (`IModeler::CreateBsplineSurface`, `IModeler::CreateBsplineCurve`, `IBody2::CreateTrimmedSheet4`)
  - `Oblikovati.API` (`types.BSplineSurfaceDef`, `types.BSplineCurveDef`, `types.BSplineCurve2dDef`, `types.BrepBodyDefinition`, `brep.createFromDefinition`)

## Context

The `features/advanced-surfacing` specification suite (`MCAD-Scenarios/features/advanced-surfacing/FIXTURE-PLAN.md`) needs 16 native `.opd` fixtures containing untrimmed bicubic/rational NURBS patches, multi-knot surfaces, periodic surfaces, trimmed faces, curves-on-surface (COS), and 3D NURBS curves.

A review against the **Inventor 2027** and **SolidWorks 2027** object models—and against `Oblikovati.API` itself—shows that:

1. **Freeform ≠ NURBS:** In Inventor, `FreeformFeatures` are subdivision / T-Spline cage features. Explicit mathematical NURBS geometry lives in `TransientGeometry` (`BSplineSurface`, `BSplineCurve`, `BSplineCurve2d`), is assembled into topology via `TransientBRep.CreateSurfaceBodyDefinition` (`BrepBodyDefinition`), and is committed into a Part document via `NonParametricBaseFeatures.AddByDefinition` (analogous to SolidWorks `IModeler::CreateBsplineSurface` / `CreateBsplineCurve` → `IBody2` → base body feature).
2. **`Oblikovati.API` already defines the core NURBS types:**
   - `types.BSplineCurveDef` (`degree`, `poles: []Point`, `weights?: []float64`, `knots: []float64`)
   - `types.BSplineCurve2dDef` (`degree`, `poles: []Point2d`, `weights?: []float64`, `knots: []float64`)
   - `types.BSplineSurfaceDef` (`degreeU`, `degreeV`, `polesU`, `polesV`, `poles: []Point`, `weights?: []float64`, `knotsU: []float64`, `knotsV: []float64`)
   - `types.BrepBodyDefinition` + `brep.createFromDefinition` (`TransientBRep.CreateFromDefinition`), already wired in `crates/automation/src/brep_host.rs` and `crates/martensite/src/transient_brep/definition.rs`.
3. **Database units & knot convention:** Both Inventor (`cm`) and SolidWorks (`m`) use uniform database units everywhere without per-call unit flags, and both use **expanded flat knot vectors** (`len(knots) == poles + degree + 1` for clamped open splines) rather than separate `(unique_knots, mults)` arrays.

## Decision

Align NURBS enablement directly with the Inventor / SolidWorks object model and existing `Oblikovati.API` types in two layers:

### Layer 1: Extend `Oblikovati.API` B-Rep Definitions with NURBS Geometry

1. **Optional periodicity on existing `Oblikovati.API` B-spline types** (additive, backward-compatible):
   - `BSplineCurveDef`: add `periodic?: bool` (default `false`)
   - `BSplineCurve2dDef`: add `periodic?: bool` (default `false`)
   - `BSplineSurfaceDef`: add `periodicU?: bool`, `periodicV?: bool` (default `false`)
2. **Extend `BrepSurfaceDef`** (`Oblikovati.API/go/types/brep_definition.go`):
   - Support `kind: "bspline"` with `bspline?: *BSplineSurfaceDef`.
   - Allow `BrepFaceDef.loops` to be empty/omitted for untrimmed natural-domain NURBS patches (Martensite builds the natural UV domain boundary via `BRepBuilderAPIMakeFace::from_surface_tol`).
3. **Extend `BrepCurveDef`** (`Oblikovati.API/go/types/brep_definition.go`):
   - Support `kind: "bspline"` with `bspline?: *BSplineCurveDef`.
4. **Optional 2D pcurve / Curve-on-Surface on `BrepEdgeUseDef`**:
   - Support `pcurve?: *BSplineCurve2dDef` for explicit UV trim curves and curves-on-surface (unlocking `panel-with-cos.opd`, `two-sets-intersecting.opd`, and trimmed `three-fillet-corner.opd`).
5. **Martensite adapter (`crates/martensite/src/transient_brep/`):**
   - Convert expanded flat `knots` into Martensite `(unique_knots, mults)` (with exact multiplicity compression) and validate degree, pole count, positive finite weights, and knot monotonicity.
   - Build `GeomBSplineSurface::new` / `with_weights` and `GeomBSplineCurve::new` / `with_weights`, wrap via `BRepBuilderAPIMakeFace` / `BRepBuilderAPIMakeEdge`, and certify with `BRepCheckAnalyzer`.

### Layer 2: Persistent Part Promotion (`NonParametricBaseFeature`)

Mirror Inventor's `PartComponentDefinition.Features.NonParametricBaseFeatures.AddByDefinition`:

- **Automation / Lua method:** `features.add` with `kind = "nonParametricBaseFeature"` (registered in `Oblikovati.API` `featureargs` and `features.list`).
- **Arguments (`featureargs.NonParametricBaseFeature`):**
  - `bodyHandle?: uint64` — handle returned by `brep.createFromDefinition` (or any `brep.*` method), **OR**
  - `definition?: BrepBodyDefinition` — inline definition for one-step authoring
  - `outputType?: "surface" | "solid" | "composite"` (default `"surface"` when `solid == false`, `"solid"` when `solid == true`; mirrors Inventor `BaseFeatureOutputTypeEnum`)
  - `name?: string` (default `"Base1"`, `"Base2"`, …)
- **Persistence (`.opd`):**
  - Stored as a new `PartFeatureDefinition::NonParametricBase(NonParametricBaseDefinition)` holding the validated `BrepBodyDefinition` + `outputType`, versioned forward-only (`source_version = 87`, `minimum_program_version = 97`).
  - Replays deterministically through `TransientBrepRegistry::create_from_definition` on document open, with stable semantic face/edge/wire reference names (`"base-surface"`, `"base-solid"`, `"base-wire"`).

### Coordinate & Unit Convention

All coordinates in `BSplineSurfaceDef`, `BSplineCurveDef`, and `BrepBodyDefinition` use **database units (`cm`)**, matching `Oblikovati.API` `Box`, `Point`, `TransientBRep`, and `sketch3d` (10 mm = `1.0` cm).

## Lua Fixture Recipe Example (`two-patch-g0-gap.opd`)

```lua
local doc = oblikovati.documents.create{ type = "part", name = "two-patch-g0-gap" }

-- 1. Build a transient NURBS surface + free 3D NURBS curve via Inventor-style SurfaceBodyDefinition
local res = oblikovati.brep.createFromDefinition{
  definition = {
    solid = false,
    faces = {
      {
        -- Untrimmed bicubic patch P1 (0..10 cm = 0..100 mm in X and Y, 1 cm = 10 mm Z crown)
        surface = {
          kind = "bspline",
          bspline = {
            degreeU = 3, degreeV = 3,
            polesU = 4, polesV = 4,
            poles = {
              { x = 0,     y = 0,     z = 0   }, { x = 0,     y = 3.333, z = 0.5 }, { x = 0,     y = 6.667, z = 0.5 }, { x = 0,     y = 10, z = 0   },
              { x = 3.333, y = 0,     z = 0.4 }, { x = 3.333, y = 3.333, z = 1.0 }, { x = 3.333, y = 6.667, z = 1.0 }, { x = 3.333, y = 10, z = 0.4 },
              { x = 6.667, y = 0,     z = 0.4 }, { x = 6.667, y = 3.333, z = 1.0 }, { x = 6.667, y = 6.667, z = 1.0 }, { x = 6.667, y = 10, z = 0.4 },
              { x = 10,    y = 0,     z = 0   }, { x = 10,    y = 3.333, z = 0.5 }, { x = 10,    y = 6.667, z = 0.5 }, { x = 10,    y = 10, z = 0   },
            },
            knotsU = { 0, 0, 0, 0, 1, 1, 1, 1 },
            knotsV = { 0, 0, 0, 0, 1, 1, 1, 1 },
          },
        },
      },
    },
    vertices = {
      { position = { 0, -2, 0 } },
      { position = { 10, -2, 0 } },
    },
    edges = {
      {
        startVertex = 0,
        endVertex = 1,
        curve = {
          kind = "bspline",
          bspline = {
            degree = 3,
            poles = {
              { x = 0,     y = -2, z = 0 },
              { x = 3.333, y = -1, z = 0 },
              { x = 6.667, y = -3, z = 0 },
              { x = 10,    y = -2, z = 0 },
            },
            knots = { 0, 0, 0, 0, 1, 1, 1, 1 },
          },
        },
      },
    },
    lumps = {
      {
        shells = { { faces = { 0 } } },
        wires = { { edges = { 0 } } },
      },
    },
  },
}
assert(res.handle > 0)

-- 2. Promote the transient B-Rep body into a persistent Part NonParametricBaseFeature
oblikovati.features.add{
  kind = "nonParametricBaseFeature",
  args = {
    name = "P1AndCurve",
    bodyHandle = res.handle,
    outputType = "composite",
  },
}

oblikovati.documents.saveAs{
  document = doc.id,
  newFullDocumentName = "fixtures/cad/advanced-surfacing/two-patch-g0-gap.opd",
}
```

## Consequences

- **100% aligned with Inventor 2027, SolidWorks 2027, and `Oblikovati.API`:** reuses `types.BSplineSurfaceDef`, `types.BSplineCurveDef`, `types.BSplineCurve2dDef`, `types.BrepBodyDefinition`, and `brep.createFromDefinition`, instead of inventing a parallel ad-hoc NURBS schema inside T-Spline `Freeform`.
- **Covers all 16 `FIXTURE-PLAN.md` fixtures** — including untrimmed patches, multi-patch bodies, rational multi-knot surfaces, periodic surfaces, trimmed faces, curves-on-surface, and 3D NURBS curves — through one unified object model.
- Requires a small, additive `Oblikovati.API` contract update (`go/types/geom_bspline.go`, `go/types/brep_definition.go`, `go/wire/featureargs/non_parametric_base.go` + `make generate`) followed by the Rust implementation in `oblikovati-model`, `oblikovati-martensite`, and `oblikovati-automation`.
