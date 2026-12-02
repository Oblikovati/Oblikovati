// SPDX-License-Identifier: GPL-2.0-only
// Included into `benchmark.rs` to keep the sketch BDD hub file under 500 lines.
#[path = "acad-import/mod.rs"]
mod acad_import;
#[path = "arc-center-point/steps.rs"]
mod arc_center_point;
#[path = "arc-tangent/steps.rs"]
mod arc_tangent;
#[path = "arc-three-point/steps.rs"]
mod arc_three_point;
#[path = "auto-dimension/steps.rs"]
mod auto_dimension;
#[path = "block-properties/mod.rs"]
mod block_properties;
#[path = "bridge-curve/steps.rs"]
mod bridge_curve;
#[path = "centerline/steps.rs"]
mod centerline;
#[cfg(target_os = "linux")]
#[path = "chamfer/advanced_steps.rs"]
mod chamfer_advanced_steps;
#[cfg(target_os = "linux")]
#[path = "chamfer/core_steps.rs"]
mod chamfer_core_steps;
#[cfg(target_os = "linux")]
#[path = "chamfer/helpers.rs"]
mod chamfer_helpers;
#[path = "circle-center-point/steps.rs"]
mod circle_center_point;
#[path = "circle-tangent/steps.rs"]
mod circle_tangent;
#[path = "coincident/context.rs"]
mod coincident_context;
#[path = "coincident/fixtures.rs"]
mod coincident_fixtures;
#[path = "coincident/junction.rs"]
mod coincident_junction;
#[path = "coincident/move_relation.rs"]
mod coincident_move_relation;
#[path = "coincident/multi_move.rs"]
mod coincident_multi_move;
#[path = "coincident/overlap.rs"]
mod coincident_overlap;
#[path = "coincident/points.rs"]
mod coincident_points;
#[path = "coincident/segments.rs"]
mod coincident_segments;
