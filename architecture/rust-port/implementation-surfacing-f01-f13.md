# Advanced Surfacing Vertical Slices P0–F13 Implementation Evidence (#4248–#4260)

## Scope

End-to-end Rust implementation of the Advanced Surfacing vertical slices (`P0` and `F01` through `F13`, tracking issues `#4248` through `#4260`) across `oblikovati-part`, `oblikovati-workspace`, `oblikovati-gui`, and `oblikovati-head`.

## Architecture Summary

- **Surfacing Geometry & Operators (`crates/part/src/surfacing/`)**:
  - **P0 & F01–F02 (`construction.rs`, `canvas.rs`, `symmetry.rs`, `pivot.rs`, `transform.rs`, `cv_edit.rs`, `cv_frame.rs`, `tool_contract.rs`)**: unified surfacing tool contracts, construction planes/canvases, symmetry realization, pivot placement, transforms, and interactive `U/V/N` + `X/Y/Z` CV editing.
  - **F03 Curves (`curves.rs`, `curves_math.rs`, `curves_options.rs`, `keypoint_curves.rs`, `blend_curve.rs`, `blend_curve_attach.rs`, `curve_tools/`)**: edit-point and CV NURBS curves, keypoint curves, per-side G1/G2 blend curves, and curve editing tools.
  - **F04 Primary Surfaces (`primary_surfaces/`)**: multi-section Skin with crown control, Rail, Birail, Square, N-sided, and Extrude/Revolve/Planar surfacing operators.
  - **F05–F07 Fillets, Trim/Extend, Align/Rebuild (`fillets_blends/`, `trim_extend/`, `align_rebuild/`, `advanced_ops/`)**: surface fillets/blends, curve-on-surface trim/extend, G0/G1/G2 surface alignment, and NURBS degree/span rebuild.
  - **F08–F09 Diagnostics & Locators (`diagnostics/`, `eval_tools.rs`, `locators/`)**: analytic Zebra, Isophotes, Gaussian/Mean curvature, draft-angle, curvature comb, and surface/curve deviation locators.
  - **F10–F13 SubD, Mesh, Deform, Studio (`subd/`, `mesh/`, `deform/`, `studio/`)**: SubD box/cylinder/plane modeling and NURBS conversion, mesh inspection/fitting, lattice/bend/twist surface deformation, and studio shading/environment controls.
- **Canonical Wire Routing (`crates/part/src/features/wire_surfacing*.rs`, `crates/workspace/src/host/part_body.rs`)**:
  - Wired all surfacing, curve, primary surface, fillet/blend, trim/extend, align/rebuild, diagnostic inspect, locator, SubD, mesh, deform, studio, symmetry, and collection endpoints through `PartFeatureSlice::dispatch_wire` using canonical `oblikovati-api` wire DTOs.
- **Desktop GUI & Runtime (`crates/gui`, `crates/head`)**:
  - Unified the `Surface` ribbon panels, dockable `Properties` panels with progressive disclosure and `ScalarParameter` expressions, live viewport previews, and diagnostic overlays.

## Verification

- `cargo test --locked -p oblikovati-part` (unit and integration suites covering P0–F13 operators, wire handlers, and surface geometry invariants).
- `cargo test --locked -p oblikovati-workspace` (canonical wire DTO dispatch including `FaceEvaluateResult` F08 host tests).
- `cargo test --locked -p oblikovati-head` (runtime surfacing wire handler tests).
- `cargo xtask slice-audit` and `cargo xtask archguard`.
