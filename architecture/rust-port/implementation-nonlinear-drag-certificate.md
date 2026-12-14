# Certified Nonlinear Sketch Drag Implementation Evidence (#4171)

## Scope

End-to-end Rust implementation of certified constraint-preserving 2D sketch point dragging for nonlinear circle/arc/tangent/distance systems (`#4171`), extending the conditional-affine drag boundary with certified KKT/SOSC descent, explicit singular-decline diagnostics, and preview/commit parity across solver, sketch, workspace, session, and desktop GUI.

## Architecture Summary

- **Solver (`crates/solve`)**:
  - Added certified nonlinear KKT/SOSC descent and certificate types in `crates/solve/src/nonlinear/certificate.rs`, `certificate_descent.rs`, `certificate_hessian.rs`, and `certificate_types.rs`.
  - Bounds rounded binary64 coordinate error and equation residuals against sketch tolerance and returns explicit named declines for singular, inconsistent, or non-convergent drag configurations without mutating caller state.
- **Sketch (`crates/sketch`)**:
  - Added `Sketch2D::certify_constrained_drag_details` and nonlinear drag certification helpers in `crates/sketch/src/sketch/conditional_affine/nonlinear_drag.rs`, `nonlinear_drag_slice.rs`, `drag.rs`, and `rounded.rs`.
  - Preserves exact constraint satisfaction and declines blocked-anchor, singular, and inconsistent configurations before publishing any preview or commit geometry.
- **Workspace Host & Session (`crates/workspace`, `crates/session`)**:
  - Wired `sketch.planMove` and `sketch.commitMove` in `crates/workspace/src/host/sketch_drag.rs` to the certified nonlinear drag solver with generation-stamped one-use move tokens, preview/commit parity, and typed decline reasons.
  - Wired GUI drag sessions and undo/redo preservation across `crates/session` and `crates/head`.

## Verification

- `cargo test --locked -p oblikovati-solve` (KKT/SOSC certificate, singular decline, and residual bound unit tests).
- `cargo test --locked -p oblikovati-sketch` (conditional-affine and nonlinear circle drag certification tests).
- `cargo test --locked -p oblikovati-workspace` (`crates/workspace/src/sketch_drag_unit_tests.rs` preview/commit parity, generation token invalidation, and decline tests).
- `cargo test --locked -p oblikovati-head` (runtime certified sketch drag wire handler tests).
