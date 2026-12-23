// SPDX-License-Identifier: GPL-2.0-only
//! Workspace Bounded Context: unified document lifecycle, `DesignProject`, `SelectionEngine`,
//! user preferences, typed `DomainEvent` bus, cross-document evaluation propagation,
//! thread-safe `dispatch`, and the single complete `WorkspaceHost`.

mod body_rows;
mod derived_sources;
mod derived_tables;
mod dispatch;
mod drawing_views;
mod events;
mod host;
mod linked_documents;
mod open_document;
mod panel_values;
mod part_panel_commit;
mod preferences;
mod project;
mod project_file;
mod propagation;
mod selection;
mod session;
mod sheet_picture;
mod shell_state;
mod types;
mod update_slice;
mod wire_extensions;
mod workspace;
mod workspace_accessors;
mod workspace_assembly_commit;
mod workspace_assembly_resolve;
mod workspace_camera;
mod workspace_catalog;
mod workspace_component_pick;
mod workspace_components;
mod workspace_curvature_combs;
mod workspace_desktop;
mod workspace_edits;
mod workspace_express;
mod workspace_face_mesh;
mod workspace_io;
mod workspace_keymap;
mod workspace_parameters;
mod workspace_pick;
mod workspace_relationships;
mod workspace_sample;
mod workspace_shell_options;
mod workspace_sketch3d_commit;
mod workspace_sketch_annotations;
mod workspace_sketch_choice;
mod workspace_sketch_commit;
mod workspace_sketch_format;
mod workspace_sketch_pick;
mod workspace_sketch_queries;
mod workspace_sketch_reports;
mod workspace_sketch_selection;
mod workspace_sketch_snap;
mod workspace_state;
mod workspace_templates;
mod workspace_tool_commit;
mod workspace_windows;
mod workspace_work_overlay;

#[cfg(test)]
use tempfile as _;

#[cfg(test)]
mod coverage_unit_tests;
#[cfg(test)]
mod express_unit_tests;
#[cfg(test)]
mod host_unit_tests;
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
mod workspace_sample_tests;
#[cfg(test)]
mod workspace_unit_tests;

pub use derived_tables::ParameterLinkSource;
pub use dispatch::{
    DispatchWakeup, OwnerDispatch, PollingDispatchWakeup, QueuedCaller, owner_dispatch,
};
pub use drawing_views::DrawingViewLocation;
pub use events::DomainEvent;
pub use host::{WorkspaceHost, decode_wire_arguments, encode_wire_reply};
pub use oblikovati_drawing::SheetPicture;
pub use oblikovati_parameters::ParameterSheet;
pub use oblikovati_storage::{DocumentFiles, MemoryDocumentFiles, NativeDocumentFiles};
pub use preferences::ApplicationOptions;
pub use project::{DesignProject, ResolvedReference};
pub use propagation::{DependencyEdge, DownstreamRefreshReport, WorkspaceDependencies};
pub use selection::{SelectionEngine, SelectionItem, SelectionKind};
pub use session::{DocumentSession, OpenDocument, PresentationDocument, SaveWarning};
pub use update_slice::CheckForUpdatesSlice;
pub use workspace::{CameraState, Workspace, WorkspaceError};
pub use workspace_desktop::WorkspaceDisplaySnapshot;
pub use workspace_face_mesh::{WorkspaceBrowserItem, WorkspaceFaceMesh};
pub use workspace_sample::WorkspaceParameterRow;
pub use workspace_templates::{TemplateFile, TemplateFolder, TemplateMaterial};
pub use workspace_windows::DocumentWindow;
