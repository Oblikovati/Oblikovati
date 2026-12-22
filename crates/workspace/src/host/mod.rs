// SPDX-License-Identifier: GPL-2.0-only
//! Unified headless `WorkspaceHost` implementing `oblikovati_api::client::Caller`
//! with zero optional modeling builders.

mod assembly_drawing;
#[cfg(test)]
mod assembly_drawing_tests;
mod commands_camera;
mod document_export;
mod documents;
pub(crate) mod live_clipping;
mod mass_properties;
mod mass_rollup;
mod params_assets;
mod part_body;
mod shell_documents;
mod shell_prefs;
mod shell_ui;
mod shell_views;
pub(crate) mod sketch;
pub(crate) mod sketch3d;
mod sketch_brep_projection;
mod sketch_dimensions;
mod sketch_drag;
mod sketch_drag_policy;
mod sketch_extra;
#[cfg(test)]
mod sketch_extra_tests;
mod sketch_placement;
mod sketch_queries;
mod sketch_shapes;
mod sketch_transform;
pub(crate) mod studio_lighting;
mod transactions;
mod updater;
mod views_args;
pub(crate) mod views_selection;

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
        insert_domain_methods(&mut methods);
        insert_shell_methods(&mut methods);
        insert_all(&mut methods, views_selection::METHODS);
        insert_all(&mut methods, studio_lighting::METHODS);
        insert_all(&mut methods, live_clipping::METHODS);
        methods.into_iter().collect()
    }

    fn dispatch(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut ws = self.workspace.borrow_mut();
        let mut guids = self.guids.borrow_mut();
        if let Some(res) = documents::try_dispatch(&mut ws, *guids, self.version, method, request) {
            return res;
        }
        if let Some(res) =
            shell_documents::try_dispatch(&mut ws, *guids, self.version, method, request)
        {
            return res;
        }
        if let Some(res) = assembly_drawing::try_dispatch_workspace(&mut ws, method, request) {
            return res;
        }
        if let Some(res) = commands_camera::try_dispatch_workspace(&mut ws, method, request) {
            return res;
        }
        dispatch_state(&mut ws.state, method, request)
    }
}

fn insert_domain_methods(methods: &mut BTreeSet<String>) {
    insert_all(methods, documents::METHODS);
    insert_all(methods, ParameterWireService::QUERY_METHODS);
    insert_all(methods, params_assets::MUTATION_METHODS);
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
    insert_all(
        methods,
        oblikovati_sketch::SketchToolSlice::EXTRA_WIRE_METHODS,
    );
    insert_all(methods, sketch3d::METHODS);
    insert_all(methods, part_body::METHODS);
    insert_all(methods, &ASSEMBLY_COMMAND_METHODS);
    insert_all(methods, &ASSEMBLY_EXTRA_METHODS);
    insert_all(methods, &DRAWING_COMMAND_METHODS);
    insert_all(methods, assembly_drawing::EXTRA_METHODS);
}

fn insert_shell_methods(methods: &mut BTreeSet<String>) {
    insert_all(methods, updater::METHODS);
    insert_all(methods, CATALOG_WIRE_METHODS);
    methods.insert(REPL_WIRE_METHOD.into());
    insert_all(methods, commands_camera::METHODS);
    insert_all(methods, shell_prefs::METHODS);
    insert_all(methods, shell_ui::METHODS);
    insert_all(methods, shell_views::METHODS);
    insert_all(methods, shell_documents::METHODS);
}

fn dispatch_state(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if let Some(res) = params_assets::try_dispatch(ws, method, request) {
        return res;
    }
    if let Some(res) = try_dispatch_modeling_state(ws, method, request) {
        return res;
    }
    dispatch_shell_state(ws, method, request)
}

fn try_dispatch_modeling_state(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    sketch::try_dispatch(ws, method, request)
        .or_else(|| sketch_extra::try_dispatch(ws, method, request))
        .or_else(|| sketch3d::try_dispatch(ws, method, request))
        .or_else(|| part_body::try_dispatch(ws, method, request))
        .or_else(|| assembly_drawing::try_dispatch(ws, method, request))
}

fn dispatch_shell_state(
    ws: &mut crate::workspace_state::WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    commands_camera::try_dispatch(ws, method, request)
        .or_else(|| shell_prefs::try_dispatch(ws, method, request))
        .or_else(|| shell_ui::try_dispatch(ws, method, request))
        .or_else(|| shell_views::try_dispatch(ws, method, request))
        .or_else(|| views_selection::try_dispatch(ws, method, request))
        .or_else(|| studio_lighting::try_dispatch(ws, method, request))
        .or_else(|| live_clipping::try_dispatch(ws, method, request))
        .unwrap_or_else(|| {
            Err(Error(format!(
                "unsupported workspace wire method {method:?}"
            )))
        })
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
