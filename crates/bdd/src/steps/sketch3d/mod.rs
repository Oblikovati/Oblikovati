// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch Cucumber step modules covering all 38 `features/sketch3d/*` suites (#4303).

pub(crate) mod assertions;
pub(crate) mod shared_live;

mod arc;
mod bend;
mod click_target;
mod coincident;
mod colinear;
mod command_search;
pub(crate) mod common_steps;
pub(crate) mod constraint_ops;
mod construction;
mod curve_on_face;
mod dimension;
mod equal;
mod equation_curve;
mod extend;
mod fix;
mod helical_curve;
mod include_geometry;
mod insert_acad;
mod insert_points;
mod intersection_curve;
mod line;
pub(crate) mod marks;
mod mirror;
mod on_face;
mod parallel;
mod parallel_x;
mod parallel_xy_plane;
mod parallel_xz_plane;
mod parallel_y;
mod parallel_yz_plane;
mod parallel_z;
mod perpendicular;
mod pick_colour;
mod point;
mod project_to_surface;
mod shared_tool_lifecycle;
mod show_constraints;
mod silhouette_curve;
mod smooth_g2;
pub(crate) mod spline;
mod split;
mod tangent;
mod transform_3d;
mod trim;

pub(crate) use marks::are_shown as glyphs_are_shown;
