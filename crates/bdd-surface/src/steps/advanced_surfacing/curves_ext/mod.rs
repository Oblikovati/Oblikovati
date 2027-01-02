// SPDX-License-Identifier: GPL-2.0-only
//! Extended Advanced Surfacing curve black-box Cucumber step modules (#4304).

mod attach_joints;
mod blend_curve_bases;
mod blend_curve_handles;
mod blend_curve_points;
mod blend_curves;
mod blend_curves_b;
pub(super) mod construction_vectors;
mod cos_mesh;
mod curvature_comb;
mod curve_edit_a;
mod curve_edit_b;
mod curve_edit_c;
mod curve_fillet;
mod curve_fit;
pub(crate) mod curve_refit;
mod curve_results;
mod curve_trims;
pub(crate) mod derived_curves;
mod detach_pieces;
pub(crate) mod drawn_on_surface;
mod keypoint_break_join;
mod keypoint_chains;
pub(super) mod keypoint_ellipse;
pub(super) mod keypoint_marks;
mod keypoint_rounds;
mod keypoints;
mod keypoints_b;
mod planarize;
mod project_closed;
mod project_curve;
pub(super) mod project_inputs;
mod saved_sections;
mod section_curves;
mod sketch_curve;
mod surface_offsets;
pub(crate) mod two_curve_tools;
