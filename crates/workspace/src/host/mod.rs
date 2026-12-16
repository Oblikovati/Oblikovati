// SPDX-License-Identifier: GPL-2.0-only
//! Unified headless `WorkspaceHost` implementing `oblikovati_api::client::Caller`
//! with zero optional modeling builders.

mod assembly_derive;
mod assembly_drawing;
mod clients_and_exchange;
pub(crate) use assembly_derive::DerivedLinksState;
pub(crate) use documents_lifecycle::HostExtState;
mod commands_camera;
mod documents;
mod documents_files;
mod documents_lifecycle;
mod documents_metadata;
mod params_assets;
mod part_body;
mod shell_documents;
mod shell_prefs;
mod shell_ui;
mod shell_views;
mod sketch;
mod sketch3d;
mod sketch_blocks_and_media;
mod sketch_dimensions;
mod sketch_drag;
mod sketch_drag_policy;
mod sketch_extra;
mod sketch_format_and_prefs;
mod sketch_lifecycle;
mod sketch_placement;
mod sketch_queries;
mod sketch_shapes;
mod sketch_text_and_spline;
mod sketch_transform;
mod transactions;
mod updater;
mod wire_shell;

use crate::workspace::Workspace;
use oblikovati_api::{Error, client::Caller, wire::*};
use oblikovati_assembly::{ASSEMBLY_COMMAND_METHODS, ASSEMBLY_EXTRA_METHODS};
use oblikovati_assets::AssetWireService;
use oblikovati_command_core::{CATALOG_WIRE_METHODS, REPL_WIRE_METHOD};
use oblikovati_drawing::DRAWING_COMMAND_METHODS;
use oblikovati_foundation::GuidSource;
use oblikovati_parameters::ParameterWireService;
use oblikovati_storage::DocumentFiles;
use serde::{Serialize, de::DeserializeOwned};
use std::{cell::RefCell, collections::BTreeSet};

pub use sketch_drag::CertifiedMovePreview;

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
        insert_all(&mut methods, documents::METHODS);
        insert_all(&mut methods, documents_metadata::METHODS);
        insert_all(&mut methods, documents_lifecycle::METHODS);
        insert_all(&mut methods, clients_and_exchange::METHODS);
        insert_all(&mut methods, updater::METHODS);
        insert_all(&mut methods, ParameterWireService::QUERY_METHODS);
        insert_all(&mut methods, params_assets::MUTATION_METHODS);
        insert_all(&mut methods, &AssetWireService::QUERY_METHODS);
        insert_all(&mut methods, &AssetWireService::COMMAND_METHODS);
        insert_all(&mut methods, &AssetWireService::ASSIGNMENT_METHODS);
        insert_all(&mut methods, &AssetWireService::COLOR_SCHEME_METHODS);
        insert_all(&mut methods, sketch::METHODS);
        insert_all(&mut methods, sketch_lifecycle::METHODS);
        insert_all(&mut methods, sketch_format_and_prefs::METHODS);
        insert_all(&mut methods, sketch_blocks_and_media::METHODS);
        insert_all(&mut methods, sketch_text_and_spline::METHODS);
        insert_all(
            &mut methods,
            oblikovati_sketch::SketchToolSlice::EXTRA_WIRE_METHODS,
        );
        insert_all(&mut methods, sketch3d::METHODS);
        insert_all(&mut methods, part_body::METHODS);
        insert_all(&mut methods, &ASSEMBLY_COMMAND_METHODS);
        insert_all(&mut methods, &ASSEMBLY_EXTRA_METHODS);
        insert_all(&mut methods, assembly_derive::METHODS);
        insert_all(&mut methods, &DRAWING_COMMAND_METHODS);
        insert_all(&mut methods, assembly_drawing::EXTRA_METHODS);
        insert_all(&mut methods, CATALOG_WIRE_METHODS);
        methods.insert(REPL_WIRE_METHOD.into());
        insert_all(&mut methods, commands_camera::METHODS);
        crate::wire_extensions::WorkspaceWireExtensions::extend_supported_methods(&mut methods);
        insert_all(
            &mut methods,
            crate::wire_extensions::WorkspaceWireExtensions::KEYMAP_METHODS,
        );
        insert_all(
            &mut methods,
            crate::wire_extensions::WorkspaceWireExtensions::MARKING_MENU_METHODS,
        );
        insert_all(
            &mut methods,
            &crate::wire_extensions::WorkspaceWireExtensions::THEME_QUERY_METHODS,
        );
        insert_all(&mut methods, shell_prefs::METHODS);
        insert_all(&mut methods, shell_ui::METHODS);
        insert_all(&mut methods, shell_views::METHODS);
        insert_all(&mut methods, shell_documents::METHODS);
        methods.into_iter().collect()
    }

    fn dispatch(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut ws = self.workspace.borrow_mut();
        let mut guids = self.guids.borrow_mut();
        let reply = if let Some(res) =
            documents::try_dispatch(&mut ws, *guids, self.version, method, request)
        {
            res
        } else if let Some(res) =
            documents_metadata::try_dispatch(&mut ws.state, *guids, method, request)
        {
            res
        } else if let Some(res) =
            documents_lifecycle::try_dispatch(&mut ws, *guids, self.version, method, request)
        {
            res
        } else if let Some(res) = clients_and_exchange::try_dispatch(&mut ws.state, method, request)
        {
            res
        } else if let Some(res) =
            assembly_derive::try_dispatch(&mut ws.state, *guids, self.version, method, request)
        {
            res
        } else if let Some(res) =
            shell_documents::try_dispatch(&mut ws, *guids, self.version, method, request)
        {
            res
        } else {
            dispatch_state(&mut ws.state, method, request)
        };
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

fn dispatch_state(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if let Some(res) = params_assets::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = sketch::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = sketch_extra::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = sketch3d::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = part_body::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = assembly_drawing::try_dispatch(ws, method, request) {
        return res;
    }
    dispatch_shell_state(ws, method, request)
}

fn dispatch_shell_state(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if let Some(res) = commands_camera::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = wire_shell::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = shell_prefs::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = shell_ui::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = shell_views::try_dispatch(ws, method, request) {
        return res;
    }
    let docs = WorkspaceDocView {
        documents: &ws.documents,
        active_document: ws.active_document,
        sub_types: &ws.document_sub_types,
    };
    if let Some(res) = ws.wire_extensions.dispatch_all(&docs, method, request) {
        return res;
    }
    Err(Error(format!(
        "unsupported workspace wire method {method:?}"
    )))
}

struct WorkspaceDocView<'a> {
    documents: &'a std::collections::BTreeMap<
        oblikovati_foundation::DocumentId,
        crate::session::OpenDocument,
    >,
    active_document: Option<oblikovati_foundation::DocumentId>,
    sub_types: &'a std::collections::BTreeMap<oblikovati_foundation::DocumentId, String>,
}

impl crate::wire_extensions::WorkspaceWireDocAccess for WorkspaceDocView<'_> {
    fn active_document(&self) -> Option<u64> {
        self.active_document.map(|id| id.raw())
    }

    fn has_open_document(&self, id: u64) -> bool {
        oblikovati_foundation::DocumentId::new(id)
            .is_ok_and(|doc_id| self.documents.contains_key(&doc_id))
    }

    fn active_part_document(&self) -> Result<u64, Error> {
        let id = self
            .active_document
            .ok_or_else(|| Error("no active document".into()))?;
        match self.documents.get(&id) {
            Some(crate::session::OpenDocument::Part(_)) => Ok(id.raw()),
            _ => Err(Error("active document: expected a part document".into())),
        }
    }

    fn active_sheet_metal_part(
        &self,
    ) -> Result<(u64, &oblikovati_parameters::ParameterSheet), Error> {
        let id = self
            .active_document
            .ok_or_else(|| Error("no active document".into()))?;
        let Some(crate::session::OpenDocument::Part(session)) = self.documents.get(&id) else {
            return Err(Error("active document: expected a part document".into()));
        };
        let sub_type = self.sub_types.get(&id).map(String::as_str).unwrap_or("");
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
