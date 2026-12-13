# Advanced Surfacing Vertical Slices P0–F13 Implementation Evidence (#4248–#4260)

## Scope

End-to-end Rust implementation of the Advanced Surfacing vertical slices (`P0` and `F01` through `F13`, tracking issues `#4248` through `#4260`) across `oblikovati-part`, `oblikovati-workspace`, `oblikovati-gui`, and `oblikovati-head`.

## Registered Surfacing Vertical Slices (`PartFeatureKind` / `PartFeatureSlice`)

All 23 contracted `oblikovati_api::wire::featureargs::KIND_*` surfacing operations are registered as first-class `PartFeatureKind` variants (`PartFeatureKind::ALL.len() == 55`) with declarative `PartSliceSpec` entries in `crates/part/src/features/surfacing_slices/`:

- **Primary & Offset (`primary.rs`, `edits.rs`)**: `BoundaryPatch` (`KIND_BOUNDARY_PATCH`), `RuledSurface` (`KIND_RULED_SURFACE`), `NetworkSurface` (`KIND_NETWORK_SURFACE`), `FillSurface` (`KIND_FILL_SURFACE`), `FitSurface` (`KIND_FIT_SURFACE`), `BridgeSurface` (`KIND_BRIDGE_SURFACE`), `SurfaceOffset` (`KIND_SURFACE_OFFSET`).
- **Fillet, Trim/Extend & Align/Rebuild/Fair (`modify.rs`, `edits_modify.rs`)**: `SurfaceFillet` (`KIND_SURFACE_FILLET`), `Trim` (`KIND_TRIM`), `Extend` (`KIND_EXTEND`), `AlignSurface` (`KIND_ALIGN_SURFACE`), `RebuildSurface` (`KIND_REBUILD_SURFACE`), `FairSurface` (`KIND_FAIR_SURFACE`).
- **3D Curves (`curves.rs`, `edits_ext.rs`)**: `CvCurve` (`KIND_CV_CURVE`), `EditPointCurve` (`KIND_EDIT_POINT_CURVE`), `BlendCurve` (`KIND_BLEND_CURVE`).
- **CV Sculpt, Deform, Freeform & Mesh (`freeform_mesh.rs`, `edits_ext.rs`)**: `CvSculpt` (`KIND_CV_SCULPT`), `Deform` (`KIND_DEFORM`), `FreeformBox` (`KIND_FREEFORM_BOX`), `FreeformPlane` (`KIND_FREEFORM_PLANE`), `FreeformQuadBall` (`KIND_FREEFORM_QUAD_BALL`), `ConvertToBaseFeature` (`KIND_CONVERT_TO_BASE_FEATURE`), `Mesh` (`KIND_MESH`).

## Architecture Summary

- **Surfacing Geometry & Operators (`crates/part/src/surfacing/`)**:
  - **P0 & F01–F02 (`construction.rs`, `canvas.rs`, `symmetry.rs`, `pivot.rs`, `transform.rs`, `cv_edit.rs`, `cv_frame.rs`, `tool_contract.rs`)**: unified surfacing tool contracts, construction planes/canvases, symmetry realization, pivot placement, transforms, and interactive `U/V/N` + `X/Y/Z` CV editing.
  - **F03 Curves (`curves.rs`, `curves_math.rs`, `curves_options.rs`, `keypoint_curves.rs`, `blend_curve.rs`, `blend_curve_attach.rs`, `curve_tools/`)**: edit-point and CV NURBS curves, keypoint curves, per-side G1/G2 blend curves, and curve editing tools.
  - **F04 Primary Surfaces (`primary_surfaces/`)**: multi-section Skin with crown control, Rail, Birail, Square, N-sided, and Extrude/Revolve/Planar surfacing operators.
  - **F05–F07 Fillets, Trim/Extend, Align/Rebuild (`fillets_blends/`, `trim_extend/`, `align_rebuild/`, `advanced_ops/`)**: surface fillets/blends, curve-on-surface trim/extend, G0/G1/G2 surface alignment, NURBS degree/span rebuild with explicit-zero rejection (`#4254`), and fairing with explicit-zero iteration rejection (`#4254`).
  - **F08–F09 Diagnostics & Locators (`diagnostics/`, `eval_tools.rs`, `locators/`)**: analytic Zebra, Isophotes, Gaussian/Mean curvature, draft-angle, curvature comb, and surface/curve deviation locators.
  - **F10–F13 SubD, Mesh, Deform, Studio (`subd/`, `mesh/`, `deform/`, `studio/`)**: Freeform/SubD modeling and base-feature conversion, ASCII STL mesh placement and NURBS fitting, lattice/bend/twist/taper/stretch deformation honoring `axisOrigin` (`#4259`), and studio shading/collection controls.
- **Canonical Wire Routing (`crates/part/src/features/wire.rs`, `wire_surfacing*.rs`, `crates/workspace/src/host/part_body.rs`)**:
  - All 23 surfacing `features.add` operations route through one declarative `SURFACING_ADD_TABLE` keyed exclusively on canonical `oblikovati_api::wire::featureargs::KIND_*` constants and deserialize typed `featureargs::*` DTOs strictly (no uncontracted kind strings, no raw `&Value` alias probing, and no inline `spec` bypass).
  - Non-feature endpoints (`workSurfaces.*`, `symmetry.*`, `inspect.*`, `body.*`, `collections.*`, `view.setDisplayMode`, `view.setGroundShadows`) route through canonical `oblikovati_api::wire::METHOD_*` constants and typed DTOs.
- **Desktop GUI & Runtime (`crates/gui`, `crates/head`)**:
  - Unified the `Surface` ribbon panels, dockable `Properties` panels with progressive disclosure and `ScalarParameter` expressions, live viewport previews, and diagnostic overlays.

## Verification

- `cargo test --locked -p oblikovati-part --test vertical_slice_completeness` (verifies all 55 `PartFeatureKind` slices end-to-end: command search, binding, REPL grammar, property panel, interactive tool, wire add/get/edit, Browser Edit, and recipe codec).
- `cargo test --locked -p oblikovati-part` (unit, DTO, provenance, and integration suites covering P0–F13 operators, explicit-zero validation `#4254`, `axisOrigin` deformation `#4259`, and surface geometry invariants).
- `cargo test --locked -p oblikovati-workspace --test integration` (canonical `featureargs::*` DTO host integration tests across P0 and F03–F13).
- `cargo clippy --locked -p oblikovati-part -p oblikovati-workspace --all-targets -- -D warnings`.
- `cargo xtask git-check --base origin/rust`.
