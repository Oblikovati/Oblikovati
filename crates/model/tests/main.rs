// SPDX-License-Identifier: GPL-2.0-only
#[allow(dead_code)]
#[path = "common/document_snapshot.rs"]
mod document_snapshot;
#[allow(dead_code)]
#[path = "reference/support.rs"]
mod reference_support;
#[allow(dead_code)]
#[path = "../../../test-utilities/rust/selected_sketch_prism.rs"]
mod selected_sketch_prism;

mod associated_points;
mod associative_orientation;
mod associative_point_projection;
mod authoring_readiness;
mod category_names;
mod datum_visibility;
mod dependency;
mod dependency_exhaustive;
mod derived_references;
mod dimension_measurement;
mod dimension_name_reservations;
mod dimension_placement;
mod document_scalar_ownership;
mod drawing_content;
mod feature_order_exhaustive;
mod feature_reads;
mod feature_replay;
mod feature_scalar_ownership;
mod feature_sequence;
mod feature_suppression;
mod fillet_definition;
mod geometric_constraint_creation;
mod history;
mod history_evaluation_scope;
mod history_sketches;
mod history_work_planes;
mod hole_definition;
mod inferred_line_chains;
mod inferred_line_creation;
mod line_angle_planes;
mod line_point_planes;
mod mixed_datums;
mod move_body_inputs;
mod normal_axis_planes;
mod part_features;
mod placement_recipe;
mod plane_directions;
mod plane_through_point;
mod point_angle;
mod point_datums;
mod point_placement_inference;
mod properties;
mod recipe_comparison;
mod recipe_ids;
mod reference_bindings;
mod registered_save;
mod scalar_expression_context;
mod shell_definition;
mod sketch_constraint_reservations;
mod sketch_coordinate_frame_edit;
mod sketch_corner;
mod sketch_delete;
mod sketch_dimension_delete;
mod sketch_frame_evidence_memory;
mod sketch_frame_freshness;
mod sketch_placement;
mod sketch_point_projection;
mod sketch_prism_recipe;
mod sketch_revolve_recipe;
mod sketch_settings;
mod theme;
mod three_point_planes;
mod two_axis_planes;
mod unit_display;
mod work_axis_lines;
mod work_plane_display;
mod work_plane_extended;
mod work_plane_flip;
mod work_planes;
mod wrapped_cylinder_sketch;
