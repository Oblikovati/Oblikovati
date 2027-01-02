// SPDX-License-Identifier: GPL-2.0-only
//! Unified headless `WorkspaceHost` implementing `oblikovati_api::client::Caller`
//! with zero optional modeling builders.

mod assembly_drawing;
pub(crate) use assembly_drawing::evaluated_source_part;
#[cfg(test)]
mod assembly_drawing_tests;
mod assembly_features;
mod assembly_sketches;
mod client_graphics;
mod clients_and_exchange;
pub(crate) use documents_lifecycle::HostExtState;
mod addin_commands;
mod commands_camera;
mod derived_parts;
mod derived_tables;
mod design_views;
mod document_export;
mod document_properties;
mod documents;
mod documents_files;
mod documents_lifecycle;
mod documents_metadata;
mod drawing_sheets;
mod drawing_units;
mod file_imports;
mod in_place;
mod interference;
mod lighting_presets;
pub(crate) mod live_clipping;
mod mass_properties;
mod mass_rollup;
mod model_check;
mod named_cameras;
mod occurrence_tree;
pub(crate) mod opposite_hand;
mod option_checks;
mod params_assets;
pub(crate) use params_assets::commit_document_assets;
mod part_body;
pub(crate) use part_body::change_part;
mod pdf_import;
mod point_clouds;
mod reference_layer_selection;
mod requested_part;
mod result_selection;
mod scene_requests;
mod shell_documents;
mod shell_prefs;
mod shell_ui;
mod shell_views;
pub(crate) mod sketch;
pub(crate) mod sketch3d;
mod sketch3d_face_curves;
mod sketch3d_helix_preview;
mod sketch3d_refs;
mod sketch_brep_projection;
pub(crate) use sketch_brep_projection::{ProjectionSources, projection_sources};
mod sketch_corners;
mod sketch_dimensions;
mod sketch_drag;
mod sketch_drag_plan;
mod sketch_drag_policy;
mod sketch_entity_input;
mod sketch_extra;
#[cfg(test)]
mod sketch_extra_tests;
mod sketch_kept_sizes;
mod sketch_options;
mod sketch_placement;
mod sketch_queries;
mod sketch_regions;
pub(crate) mod sketch_rotate_dimensions;
mod sketch_shapes;
pub(crate) mod sketch_stretch;
mod sketch_transform;
pub(crate) mod studio_lighting;
pub(crate) use mass_properties::document_mass;
pub(crate) use option_checks::{check_display_values, check_save_values};
mod transactions;
mod updater;
mod views_args;
pub(crate) mod views_selection;

use crate::{workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{Error, client::Caller, wire::*};
use oblikovati_assembly::{ASSEMBLY_COMMAND_METHODS, ASSEMBLY_EXTRA_METHODS};
use oblikovati_assets::AssetWireService;
use oblikovati_command_core::CATALOG_WIRE_METHODS;
use oblikovati_drawing::DRAWING_COMMAND_METHODS;
use oblikovati_foundation::GuidSource;
use oblikovati_parameters::ParameterWireService;
use oblikovati_storage::DocumentFiles;
use serde::{Serialize, de::DeserializeOwned};
use std::{cell::RefCell, collections::BTreeSet};

pub(crate) use commands_camera::orientation_frame;
pub use sketch_drag::CertifiedMovePreview;
pub(crate) use sketch_drag::{commit_pointer_drag, plan_pointer_drag};

/// Decode canonical JSON object or null wire arguments.
///
/// # Example
/// ```no_run
/// let args: oblikovati_api::wire::CreateDocumentArgs =
///     oblikovati_workspace::decode_wire_arguments("documents.create", b"{}").unwrap();
/// let _ = args;
/// ```
pub fn decode_wire_arguments<T: DeserializeOwned + Default>(
    method: &str,
    request: &[u8],
) -> Result<T, Error> {
    if request.is_empty() {
        return Ok(T::default());
    }
    parse_object_or_null(request).map_err(|error| {
        Error(format!(
            "method {method:?} request {:?}: expected its canonical JSON argument object: {error}",
            String::from_utf8_lossy(request)
        ))
    })
}

fn parse_object_or_null<T: DeserializeOwned + Default>(
    request: &[u8],
) -> Result<T, serde_json::Error> {
    let value: serde_json::Value = serde_json::from_slice(request)?;
    if !value.is_object() && !value.is_null() {
        return Err(serde::de::Error::custom("expected a JSON object or null"));
    }
    serde_json::from_value::<Option<T>>(value).map(Option::unwrap_or_default)
}

/// Encode a canonical JSON wire response payload.
///
/// # Example
/// ```no_run
/// let bytes = oblikovati_workspace::encode_wire_reply(&serde_json::json!({"ok": true})).unwrap();
/// assert!(!bytes.is_empty());
/// ```
pub fn encode_wire_reply<T: Serialize>(response: &T) -> Result<Vec<u8>, Error> {
    serde_json::to_vec(response)
        .map_err(|error| Error(format!("wire response: expected canonical JSON: {error}")))
}

/// Single complete headless wire host over [`Workspace`] shared by CLI, Lua scripts,
/// C-ABI add-ins, and desktop heads with zero optional modeling builders.
pub struct WorkspaceHost<'a, F: DocumentFiles> {
    workspace: RefCell<&'a mut Workspace<F>>,
    guids: RefCell<&'a mut dyn GuidSource>,
    version: &'a str,
}

impl<'a, F: DocumentFiles> WorkspaceHost<'a, F> {
    /// Construct a complete [`WorkspaceHost`] over `workspace`, `guids`, and `version`.
    ///
    /// # Example
    /// ```no_run
    /// fn attach(ws: &mut oblikovati_workspace::Workspace<oblikovati_workspace::MemoryDocumentFiles>, guids: &mut dyn oblikovati_foundation::GuidSource) {
    ///     let _host = oblikovati_workspace::WorkspaceHost::new(ws, guids, "0.170.0");
    /// }
    /// ```
    pub fn new(
        workspace: &'a mut Workspace<F>,
        guids: &'a mut dyn GuidSource,
        version: &'a str,
    ) -> Self {
        Self {
            workspace: RefCell::new(workspace),
            guids: RefCell::new(guids),
            version,
        }
    }

    /// Return the complete deterministic sorted wire-method inventory supported by [`WorkspaceHost`].
    ///
    /// # Example
    /// ```no_run
    /// let methods = oblikovati_workspace::WorkspaceHost::<oblikovati_workspace::MemoryDocumentFiles>::supported_methods();
    /// assert!(!methods.is_empty());
    /// ```
    pub fn supported_methods() -> Vec<String> {
        let mut methods = BTreeSet::new();
        insert_domain_methods(&mut methods);
        insert_shell_methods(&mut methods);
        insert_all(&mut methods, views_selection::METHODS);
        insert_all(&mut methods, studio_lighting::METHODS);
        insert_all(&mut methods, live_clipping::METHODS);
        insert_all(&mut methods, client_graphics::METHODS);
        insert_all(&mut methods, point_clouds::METHODS);
        insert_all(&mut methods, documents_metadata::METHODS);
        insert_all(&mut methods, documents_lifecycle::METHODS);
        insert_all(&mut methods, clients_and_exchange::METHODS);
        insert_all(&mut methods, file_imports::METHODS);
        crate::wire_extensions::WorkspaceWireExtensions::extend_supported_methods(&mut methods);
        methods.into_iter().collect()
    }

    fn dispatch(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut ws = self.workspace.borrow_mut();
        let mut guids = self.guids.borrow_mut();
        let reply = dispatch_documents(&mut ws, *guids, self.version, method, request)
            .unwrap_or_else(|| dispatch_state(&mut ws.state, method, request));
        match &reply {
            Ok(_) => ws
                .state
                .wire_extensions
                .record_log("info", method, true, String::new()),
            Err(err) => ws
                .state
                .wire_extensions
                .record_log("error", method, false, err.0.clone()),
        }
        reply
    }
}

/// Handlers that need the document files or the GUID source.
fn dispatch_documents<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    documents::try_dispatch(ws, guids, version, method, request)
        .or_else(|| params_assets::try_library_dispatch(ws, method, request))
        .or_else(|| file_imports::try_dispatch(ws, method, request))
        .or_else(|| derived_parts::try_dispatch(ws, method, request))
        .or_else(|| documents_metadata::try_dispatch(&mut ws.state, guids, method, request))
        .or_else(|| documents_lifecycle::try_dispatch(ws, guids, version, method, request))
        .or_else(|| clients_and_exchange::try_dispatch(&mut ws.state, method, request))
        .or_else(|| shell_documents::try_dispatch(ws, guids, version, method, request))
        .or_else(|| assembly_drawing::try_dispatch_workspace(ws, guids, version, method, request))
        .or_else(|| drawing_sheets::try_dispatch(ws, method, request))
        .or_else(|| commands_camera::try_dispatch_workspace(ws, method, request))
}

/// Extension state stays in the workspace, so add-in UI and graphics survive between calls.
fn dispatch_wire_extensions(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let docs = WorkspaceDocView {
        documents: &ws.documents,
        active_document: ws.active_document_id(),
    };
    let reply = ws.wire_extensions.dispatch_all(&docs, method, request);
    ws.tell_panel_events();
    reply
}

fn insert_domain_methods(methods: &mut BTreeSet<String>) {
    insert_all(methods, documents::METHODS);
    insert_all(methods, ParameterWireService::QUERY_METHODS);
    insert_all(methods, params_assets::MUTATION_METHODS);
    insert_all(methods, derived_tables::METHODS);
    insert_asset_methods(methods);
    insert_modeling_methods(methods);
}

fn insert_asset_methods(methods: &mut BTreeSet<String>) {
    insert_all(methods, &AssetWireService::QUERY_METHODS);
    insert_all(methods, &AssetWireService::COMMAND_METHODS);
    insert_all(methods, &AssetWireService::ASSIGNMENT_METHODS);
    insert_all(methods, &AssetWireService::COLOR_SCHEME_METHODS);
}

fn insert_modeling_methods(methods: &mut BTreeSet<String>) {
    insert_all(methods, sketch::METHODS);
    insert_all(methods, sketch_regions::METHODS);
    insert_all(
        methods,
        oblikovati_sketch::SketchToolSlice::EXTRA_WIRE_METHODS,
    );
    insert_all(methods, sketch3d::METHODS);
    insert_all(methods, part_body::METHODS);
    insert_all(methods, scene_requests::METHODS);
    insert_all(methods, assembly_drawing::PLACEMENT_METHODS);
    insert_all(methods, in_place::METHODS);
    insert_all(methods, &ASSEMBLY_COMMAND_METHODS);
    insert_all(methods, &ASSEMBLY_EXTRA_METHODS);
    insert_all(methods, &DRAWING_COMMAND_METHODS);
    insert_all(methods, assembly_drawing::EXTRA_METHODS);
    insert_all(methods, drawing_sheets::METHODS);
}

fn insert_shell_methods(methods: &mut BTreeSet<String>) {
    insert_all(methods, updater::METHODS);
    insert_all(methods, CATALOG_WIRE_METHODS);
    methods.insert(METHOD_COMMAND_LINE_SUBMIT.into());
    insert_all(methods, commands_camera::METHODS);
    insert_all(methods, shell_prefs::METHODS);
    insert_all(methods, shell_ui::METHODS);
    insert_all(methods, shell_views::METHODS);
    insert_all(methods, named_cameras::METHODS);
    insert_all(methods, shell_documents::METHODS);
}

fn dispatch_state(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if let Some(res) = drawing_units::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = params_assets::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = try_dispatch_modeling_state(ws, method, request) {
        return res;
    }
    dispatch_shell_state(ws, method, request)
}

/// The methods that change the model; a sketch tool sends its contract request here.
pub(crate) fn try_dispatch_modeling_state(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    assembly_sketches::try_dispatch(ws, method, request)
        .or_else(|| sketch::try_dispatch(ws, method, request))
        .or_else(|| sketch_regions::try_dispatch(ws, method, request))
        .or_else(|| sketch_extra::try_dispatch(ws, method, request))
        .or_else(|| sketch3d::try_dispatch(ws, method, request))
        .or_else(|| part_body::try_dispatch(ws, method, request))
        .or_else(|| scene_requests::try_dispatch(ws, method, request))
        .or_else(|| assembly_drawing::try_dispatch(ws, method, request))
}

fn dispatch_shell_state(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    dispatch_shell_ui(ws, method, request)
        .or_else(|| dispatch_shell_graphics(ws, method, request))
        .unwrap_or_else(|| {
            Err(Error(format!(
                "unsupported workspace wire method {method:?}"
            )))
        })
}

fn dispatch_shell_ui(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    commands_camera::try_dispatch(ws, method, request)
        .or_else(|| in_place::try_dispatch(ws, method, request))
        .or_else(|| shell_prefs::try_dispatch(ws, method, request))
        .or_else(|| shell_ui::try_dispatch(ws, method, request))
        .or_else(|| named_cameras::try_dispatch(ws, method, request))
        .or_else(|| shell_views::try_dispatch(ws, method, request))
        .or_else(|| views_selection::try_dispatch(ws, method, request))
}

fn dispatch_shell_graphics(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    studio_lighting::try_dispatch(ws, method, request)
        .or_else(|| live_clipping::try_dispatch(ws, method, request))
        .or_else(|| client_graphics::try_dispatch(ws, method, request))
        .or_else(|| point_clouds::try_dispatch(ws, method, request))
        .or_else(|| dispatch_wire_extensions(ws, method, request))
}

struct WorkspaceDocView<'a> {
    documents: &'a std::collections::BTreeMap<
        oblikovati_foundation::DocumentId,
        crate::session::OpenDocument,
    >,
    active_document: Option<oblikovati_foundation::DocumentId>,
}

impl crate::wire_extensions::WorkspaceWireDocAccess for WorkspaceDocView<'_> {
    fn active_sheet_metal_part(
        &self,
    ) -> Result<(u64, &oblikovati_parameters::ParameterSheet), Error> {
        let id = self
            .active_document
            .ok_or_else(|| Error("no active document".into()))?;
        let Some(crate::session::OpenDocument::Part(session)) = self.documents.get(&id) else {
            return Err(Error("active document: expected a part document".into()));
        };
        let sub_type = self.documents[&id].metadata().sub_type.as_str();
        if sub_type != oblikovati_api::types::SUB_TYPE_SHEET_METAL_PART.0 {
            return Err(Error(format!(
                "sheetMetal: the active part is not a sheet-metal part (create it with subType {:?})",
                oblikovati_api::types::SUB_TYPE_SHEET_METAL_PART.0
            )));
        }
        Ok((id.raw(), session.document().parameters()))
    }
}

impl<F: DocumentFiles> Caller for WorkspaceHost<'_, F> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        self.dispatch(method, request)
    }
}

impl<F: DocumentFiles> Caller for &WorkspaceHost<'_, F> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        self.dispatch(method, request)
    }
}

fn insert_all(target: &mut BTreeSet<String>, slice: &[&str]) {
    for &method in slice {
        target.insert(method.to_owned());
    }
}

pub(super) fn ok_reply() -> Result<Vec<u8>, Error> {
    encode_wire_reply(&OKResult { ok: true })
}
