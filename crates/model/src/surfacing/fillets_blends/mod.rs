// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Fillets, Freeform Surface Blends, Corner Blends, and Automotive/Tube Flanges
//! (Milestone M49 P1, #4252, #4261).

pub mod corner_blend;
#[cfg(test)]
mod corner_blend_tests;
pub mod corner_options;
pub mod edge_eval;
mod fillet_solver;
pub mod fillet_trim;
pub mod flange;
pub mod freeform_blend;
pub mod surface_fillet;
#[cfg(test)]
mod surface_fillet_tests;

pub use corner_blend::{
    CornerBlend3Spec, CornerBlend4Spec, CornerBlendReport, CornerBoundary, build_corner_blend_3,
    build_corner_blend_4, verify_corner_blend_3, verify_corner_blend_4,
};
pub use corner_options::{
    CornerBlendStyle, CornerFadeOut, CornerOptionBoundary, CornerOptionSpec,
    build_corner_blend_styled, verify_corner_blend_styled,
};
pub use edge_eval::{
    EdgePointFrame, SurfaceEdgeSide, SurfaceJunctionContinuity, eval_edge_frame,
    extract_edge_curve, extract_isoparam_across, measure_surface_junction_continuity,
};
pub use fillet_trim::{
    ShellEdgeFilletResult, ShellEdgeFilletSpec, ShellSharedEdge, SurfaceFilletResult,
    build_shell_edge_fillet, find_shell_shared_edges,
};
pub use flange::{
    FlangeDirection, FlangeMetrics, FlangeSpec, TubeFlangeSpec, build_flange, build_tube_flange,
    verify_flange_metrics,
};
pub use freeform_blend::{FreeformBlendSpec, build_freeform_blend};
pub use surface_fillet::{
    FilletContactReport, FilletRadiusLaw, FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec,
    build_surface_fillet, build_surface_fillet_with_trim, verify_fillet_contact,
};
