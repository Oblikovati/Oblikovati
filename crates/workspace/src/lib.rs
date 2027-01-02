// SPDX-License-Identifier: GPL-2.0-only
//! Workspace Bounded Context: unified document lifecycle, `DesignProject`, `SelectionEngine`,
//! user preferences, typed `DomainEvent` bus, cross-document evaluation propagation,
//! thread-safe `dispatch`, and the single complete `WorkspaceHost`.

mod addin_events;
mod addin_notices;
mod appearance_editing;
mod appearance_library;
mod appearance_tools;
mod body_rows;
mod chamfer_edge;
mod checkpoints;
mod client_graphics;
mod deferred_update;
mod derived_sources;
mod derived_tables;
mod design_view_display;
mod dispatch;
mod drawing_baseline;
mod drawing_dimension_set;
mod drawing_items;
mod drawing_models;
mod drawing_ordinate;
mod drawing_save;
mod drawing_section_line;
mod drawing_sheet_scene;
mod drawing_styles;
mod drawing_text_values;
mod drawing_views;
mod events;
mod extrude_side;
mod host;
mod in_place_session;
mod in_place_view;
mod link_source_file;
mod linked_documents;
mod material_editing;
mod model_state_editing;
mod new_window_options;
mod numbered_saves;
mod open_document;
mod opened_file_warnings;
mod outdated_pictures;
mod panel_body_name;
mod panel_values;
mod part_panel_commit;
mod pattern_members;
mod point_cloud_view;
mod point_workbook;
mod preferences;
mod project;
mod project_assets;
mod project_file;
mod propagation;
mod saved_options;
mod selection;
mod session;
mod shell_state;
mod sketch_owner;
mod sketch_picture_file;
mod sketch_pictures;
mod symmetry_display;
mod types;
mod undo_depth;
mod update_slice;
mod view_looks;
mod window_overlays;
mod wire_extensions;
mod workspace;
mod workspace_accessors;
mod workspace_addin_panels;
mod workspace_assembly_commit;
mod workspace_assembly_features;
mod workspace_assembly_resolve;
mod workspace_background;
mod workspace_bill;
mod workspace_boundary_chain;
mod workspace_camera;
mod workspace_catalog;
mod workspace_component_copies;
mod workspace_component_facts;
mod workspace_component_items;
mod workspace_component_patterns;
mod workspace_component_pick;
mod workspace_component_place;
mod workspace_components;
mod workspace_construction_plane;
mod workspace_corner_pick;
mod workspace_curvature_combs;
mod workspace_datum_preview;
mod workspace_desktop;
mod workspace_document_lookup;
mod workspace_drawing_commit;
mod workspace_drawing_tables;
mod workspace_edits;
mod workspace_express;
mod workspace_express_save;
mod workspace_face_chain;
mod workspace_face_mesh;
mod workspace_feature_preview;
mod workspace_finished_measure;
mod workspace_four_view;
mod workspace_gizmos;
mod workspace_image_outline;
mod workspace_in_place;
mod workspace_io;
mod workspace_keymap;
mod workspace_line_chain;
mod workspace_locators;
mod workspace_object_clipboard;
mod workspace_object_pivots;
mod workspace_parameters;
mod workspace_path_text;
mod workspace_pick;
mod workspace_picture_links;
mod workspace_picture_pixels;
mod workspace_project_file;
mod workspace_projection_pick;
mod workspace_projection_sync;
mod workspace_reference_layers;
mod workspace_relationship_edit;
mod workspace_relationships;
mod workspace_sample;
mod workspace_save_policy;
mod workspace_selection_sets;
mod workspace_sheet_clipboard;
mod workspace_shell_options;
mod workspace_simplify;
mod workspace_sketch3d_commit;
mod workspace_sketch3d_edit;
mod workspace_sketch3d_import;
mod workspace_sketch3d_projection;
mod workspace_sketch_annotations;
mod workspace_sketch_blocks;
mod workspace_sketch_chamfer;
mod workspace_sketch_choice;
mod workspace_sketch_clipboard;
mod workspace_sketch_commit;
mod workspace_sketch_dimension;
mod workspace_sketch_drag;
mod workspace_sketch_fillet;
mod workspace_sketch_format;
mod workspace_sketch_image_change;
mod workspace_sketch_image_pick;
mod workspace_sketch_images;
mod workspace_sketch_import;
mod workspace_sketch_items;
mod workspace_sketch_measure;
mod workspace_sketch_pattern;
mod workspace_sketch_pick;
mod workspace_sketch_queries;
mod workspace_sketch_relation;
mod workspace_sketch_reports;
mod workspace_sketch_selection;
mod workspace_sketch_snap;
mod workspace_sketch_spline;
mod workspace_sketch_spline_part;
mod workspace_sketch_steps;
mod workspace_sketch_tool_state;
mod workspace_sketch_window;
mod workspace_state;
mod workspace_templates;
mod workspace_tool_commit;
mod workspace_window_selection;
mod workspace_windows;
mod workspace_work_overlay;

#[cfg(test)]
use tempfile as _;

#[cfg(test)]
mod apply_again_tests;
#[cfg(test)]
mod coverage_unit_tests;
#[cfg(test)]
mod evaluated_edit_tests;
#[cfg(test)]
mod express_unit_tests;
#[cfg(test)]
mod host_unit_tests;
#[cfg(test)]
mod pattern_members_tests;
#[cfg(test)]
mod sketch_drag_unit_tests;
#[cfg(test)]
mod sketch_transform_unit_tests;
#[cfg(test)]
mod wave4_edit_commit_tests;
#[cfg(test)]
mod wave4_host_tests;
#[cfg(test)]
mod wave8d5_tests;
#[cfg(test)]
mod workspace_camera_tests;
#[cfg(test)]
mod workspace_repl_tests;
#[cfg(test)]
mod workspace_result_display_tests;
#[cfg(test)]
mod workspace_sample_tests;
#[cfg(test)]
mod workspace_unit_tests;

pub use addin_notices::AddInLeavings;
pub use client_graphics::{
    DrawnGraphic, DrawnShape, GraphicsColors, GraphicsCorner, GraphicsOwners, GraphicsPick,
};
pub use dispatch::{DispatchWakeup, OwnerDispatch, QueuedCaller};
pub use events::DomainEvent;
pub use host::{WorkspaceHost, decode_wire_arguments, encode_wire_reply};
pub use oblikovati_assembly::{
    PatternLayout, RelationshipChange, RelationshipKey, RelationshipRecord, RelationshipRequest,
};
pub use oblikovati_drawing::BaselineLayout;
pub use oblikovati_parameters::ParameterSheet;
pub use oblikovati_part::ShownLocator;
pub use oblikovati_storage::{DocumentFiles, MemoryDocumentFiles, NativeDocumentFiles};
pub use project::DesignProject;
pub use session::OpenDocument;
pub use view_looks::ViewLooks;
pub use workspace::{CameraState, Workspace, WorkspaceError};
pub use workspace_addin_panels::AddInPanelRevision;
pub use workspace_desktop::WorkspaceDisplaySnapshot;
pub use workspace_face_mesh::{WorkspaceBrowserItem, WorkspaceFaceMesh};
pub use workspace_path_text::PathTextLayout;
pub use workspace_templates::{TemplateFile, TemplateFolder, TemplateMaterial};
pub use workspace_windows::DocumentWindow;
