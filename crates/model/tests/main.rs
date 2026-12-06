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
mod dependency;
mod dependency_exhaustive;
mod derived_references;
mod dimension_measurement;
mod dimension_name_reservations;
mod dimension_placement;
mod document_scalar_ownership;
mod drawing_content;
mod geometric_constraint_creation;
mod history;
mod history_evaluation_scope;
mod history_sketches;
mod history_work_planes;
mod inferred_line_chains;
mod inferred_line_creation;
mod placement_recipe;
mod point_angle;
mod point_placement_inference;
mod properties;
mod recipe_comparison;
mod recipe_ids;
mod reference_bindings;
mod registered_save;
mod scalar_expression_context;
mod sketch_constraint_reservations;
mod sketch_coordinate_frame_edit;
mod sketch_corner;
mod sketch_delete;
mod sketch_dimension_delete;
mod sketch_frame_evidence_memory;
mod sketch_frame_freshness;
mod sketch_placement;
mod sketch_point_projection;
mod sketch_settings;
mod theme;
mod unit_display;
mod work_plane_display;
mod work_plane_flip;
