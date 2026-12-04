// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Fillets, Freeform Surface Blends, Corner Blends, and Automotive/Tube Flanges
//! (Milestone M49 P1, #4252).

pub mod corner_blend;
#[cfg(test)]
mod corner_blend_tests;
pub mod edge_eval;
mod fillet_solver;
pub mod flange;
pub mod freeform_blend;
pub mod surface_fillet;

pub use corner_blend::{
    CornerBlend3Spec, CornerBlend4Spec, CornerBlendReport, CornerBoundary, build_corner_blend_3,
    build_corner_blend_4, verify_corner_blend_3, verify_corner_blend_4,
};
pub use edge_eval::{
    EdgePointFrame, SurfaceEdgeSide, SurfaceJunctionContinuity, eval_edge_frame,
    extract_edge_curve, extract_isoparam_across, measure_surface_junction_continuity,
};
pub use flange::{
    FlangeDirection, FlangeMetrics, FlangeSpec, TubeFlangeSpec, build_flange, build_tube_flange,
    verify_flange_metrics,
};
pub use freeform_blend::{FreeformBlendSpec, build_freeform_blend};
pub use surface_fillet::{
    FilletContactReport, SurfaceFilletMode, SurfaceFilletSpec, build_surface_fillet,
    verify_fillet_contact,
};
