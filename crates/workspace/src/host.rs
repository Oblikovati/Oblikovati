// SPDX-License-Identifier: GPL-2.0-only
//! Single complete `WorkspaceHost` (`impl oblikovati_api::client::Caller`) with ZERO optional
//! modeling builders — identical wire execution across CLI, Lua, C-ABI add-ins, and desktop.

use crate::{
    dispatch::{decode_wire_arguments, encode_wire_reply},
    types::{DomainEvent, OpenDocument},
    workspace::Workspace,
};
use oblikovati_api::{
    Error as ApiError,
    client::Caller,
    wire::{ExecuteCommandArgs, SearchCommandsArgs, SubmitCommandLineArgs},
};
use oblikovati_assembly::{assembly_wire_methods, dispatch_assembly_wire};
use oblikovati_assets::handle_assets_wire;
use oblikovati_drawing::{dispatch_drawing_wire, drawing_wire_methods};
use oblikovati_foundation::{DocumentId, DomainError, ReferenceKey, Vec3};
use oblikovati_parameters::handle_parameters_wire;
use oblikovati_part::{dispatch_part_wire, part_wire_methods};
use oblikovati_sketch::handle_sketch_wire;
use serde_json::{Value, json};
use std::cell::{Ref, RefCell, RefMut};

/// Complete uniform wire method inventory supported identically by `WorkspaceHost` across
/// CLI Lua scripts, C-ABI add-ins, headless tests, and desktop hosts.
pub fn supported_methods() -> Vec<&'static str> {
    let mut methods = vec![
        "documents.new",
        "documents.list",
        "documents.active",
        "documents.setActive",
        "documents.close",
        "transaction.commit",
        "transaction.undo",
        "transaction.redo",
        "selection.clear",
        "selection.list",
        "selection.select",
        "camera.get",
        "camera.set",
        "commands.list",
        "commands.execute",
        "ui.search",
        "commandLine.submit",
        "parameters.list",
        "parameters.add",
        "parameters.set",
        "parameters.delete",
        "units.get",
        "units.set",
        "materials.list",
        "appearances.list",
        "appearances.create",
        "model.assignMaterial",
        "model.assignAppearance",
        "colorSchemes.list",
        "colorSchemes.set",
        "sketch.create",
        "sketch.addEntity",
        "sketch.addConstraint",
        "sketch.solve",
        "sketch3d.create",
        "sketch3d.addEntity",
    ];
    methods.extend_from_slice(part_wire_methods());
    methods.extend_from_slice(assembly_wire_methods());
    methods.extend_from_slice(drawing_wire_methods());
    methods
}

/// Owner-thread `WorkspaceHost` implementing `oblikovati_api::client::Caller` with zero
/// optional modeling callbacks.
pub struct WorkspaceHost {
    workspace: RefCell<Workspace>,
}

impl Default for WorkspaceHost {
    fn default() -> Self {
        Self::new(Workspace::new())
    }
}

impl WorkspaceHost {
    pub fn new(workspace: Workspace) -> Self {
        Self {
            workspace: RefCell::new(workspace),
        }
    }

    pub fn workspace(&self) -> Ref<'_, Workspace> {
        self.workspace.borrow()
    }

    pub fn workspace_mut(&self) -> RefMut<'_, Workspace> {
        self.workspace.borrow_mut()
    }

    /// Execute one JSON wire call directly and return typed `serde_json::Value`.
    pub fn dispatch_json(&self, method: &str, params: &Value) -> Result<Value, DomainError> {
        let mut ws = self.workspace.borrow_mut();
        dispatch_workspace_method(&mut ws, method, params)
    }
}

impl Caller for WorkspaceHost {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, ApiError> {
        let params: Value = if request.is_empty() {
            json!({})
        } else {
            decode_wire_arguments(method, request)?
        };
        let reply = self
            .dispatch_json(method, &params)
            .map_err(|e| ApiError(e.to_string()))?;
        encode_wire_reply(&reply)
    }
}

impl Caller for &WorkspaceHost {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, ApiError> {
        (*self).call(method, request)
    }
}

fn dispatch_workspace_method(
    ws: &mut Workspace,
    method: &str,
    params: &Value,
) -> Result<Value, DomainError> {
    match method {
        "documents.new" => {
            let kind = params
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("part")
                .to_ascii_lowercase();
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Untitled");
            let id = match kind.as_str() {
                "assembly" => ws.create_assembly(name)?,
                "drawing" => ws.create_drawing(name)?,
                _ => ws.create_part(name)?,
            };
            Ok(json!({ "id": id.raw(), "kind": kind }))
        }
        "documents.list" => {
            let docs: Vec<Value> = ws
                .document_ids()
                .into_iter()
                .filter_map(|id| {
                    let doc = ws.document(id)?;
                    Some(json!({
                        "id": id.raw(),
                        "name": doc.display_name(),
                        "kind": format!("{:?}", doc.kind()),
                        "generation": doc.generation(),
                    }))
                })
                .collect();
            Ok(json!({ "documents": docs }))
        }
        "documents.active" => Ok(json!({ "id": ws.active_id().map(DocumentId::raw) })),
        "documents.setActive" => {
            let id = doc_id_from_params(ws, params)?;
            ws.set_active(id)?;
            Ok(json!({ "id": id.raw() }))
        }
        "documents.close" => {
            let id = doc_id_from_params(ws, params)?;
            ws.close_document(id)?;
            Ok(json!({ "closed": id.raw() }))
        }
        "transaction.commit" => {
            let id = doc_id_from_params(ws, params)?;
            let label = params
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or("Edit");
            let generation = ws.commit_document(id, label)?;
            Ok(json!({ "id": id.raw(), "generation": generation }))
        }
        "transaction.undo" => {
            let id = doc_id_from_params(ws, params)?;
            let generation = ws.undo_document(id)?;
            Ok(json!({ "id": id.raw(), "generation": generation }))
        }
        "transaction.redo" => {
            let id = doc_id_from_params(ws, params)?;
            let generation = ws.redo_document(id)?;
            Ok(json!({ "id": id.raw(), "generation": generation }))
        }
        "selection.clear" => {
            ws.selection.clear();
            ws.push_event(DomainEvent::SelectionChanged { count: 0 });
            Ok(json!({ "count": 0 }))
        }
        "selection.list" => {
            let keys: Vec<String> = ws
                .selection
                .selected()
                .iter()
                .map(ToString::to_string)
                .collect();
            Ok(json!({ "selected": keys }))
        }
        "selection.select" => {
            let raw = params
                .get("key")
                .and_then(Value::as_str)
                .ok_or_else(|| DomainError::invariant("selection.select", "missing key"))?;
            let key = ReferenceKey::parse(raw)?;
            ws.selection.select(key);
            let count = ws.selection.selected().len();
            ws.push_event(DomainEvent::SelectionChanged { count });
            Ok(json!({ "count": count }))
        }
        "camera.get" => Ok(serde_json::to_value(ws.camera)
            .map_err(|e| DomainError::invariant("camera.get", e.to_string()))?),
        "camera.set" => {
            if let Some(eye) = parse_vec3(params, "eye_cm") {
                ws.camera.eye_cm = eye;
            }
            if let Some(target) = parse_vec3(params, "target_cm") {
                ws.camera.target_cm = target;
            }
            if let Some(fov) = params.get("fov_deg").and_then(Value::as_f64) {
                ws.camera.fov_deg = fov;
            }
            Ok(serde_json::to_value(ws.camera)
                .map_err(|e| DomainError::invariant("camera.set", e.to_string()))?)
        }
        "commands.list" => {
            let res = ws.catalog.handle_commands_list();
            serde_json::to_value(&res)
                .map_err(|e| DomainError::invariant("commands.list", e.to_string()))
        }
        "commands.execute" => {
            let id = params
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| DomainError::invariant("commands.execute", "missing id"))?;
            let exec = ws
                .catalog
                .handle_commands_execute(&ExecuteCommandArgs { id: id.to_owned() })?;
            ws.push_event(DomainEvent::CommandStarted {
                command_id: exec.command_id.clone(),
            });
            Ok(json!({ "command_id": exec.command_id, "executed": true }))
        }
        "ui.search" => {
            let query = params
                .get("query")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let res = ws.catalog.handle_ui_search(&SearchCommandsArgs { query });
            serde_json::to_value(&res)
                .map_err(|e| DomainError::invariant("ui.search", e.to_string()))
        }
        "commandLine.submit" => {
            let line = params
                .get("line")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let res = ws
                .cmdline
                .submit(&SubmitCommandLineArgs { line }, &ws.catalog);
            serde_json::to_value(&res)
                .map_err(|e| DomainError::invariant("commandLine.submit", e.to_string()))
        }
        m if m.starts_with("parameters.") || m.starts_with("units.") => {
            let id = doc_id_from_params(ws, params)?;
            let out = match ws.document_mut(id)? {
                OpenDocument::Part(s) => {
                    handle_parameters_wire(s.document.parameters_mut(), method, params)?
                }
                OpenDocument::Assembly(s) => {
                    handle_parameters_wire(s.document.parameters_mut(), method, params)?
                }
                OpenDocument::Drawing(_) => {
                    return Err(DomainError::invariant(
                        "parameters",
                        format!(
                            "{method}: drawing documents do not expose mutable parameter sheets"
                        ),
                    ));
                }
            };
            Ok(out)
        }
        m if m.starts_with("materials.")
            || m.starts_with("appearances.")
            || m.starts_with("model.assign")
            || m.starts_with("colorSchemes.") =>
        {
            let id = doc_id_from_params(ws, params)?;
            let catalog = ws.asset_catalog.clone();
            match ws.document_mut(id)? {
                OpenDocument::Part(s) => {
                    handle_assets_wire(s.document.assets_mut(), &catalog, method, params)
                }
                OpenDocument::Assembly(s) => {
                    handle_assets_wire(s.document.assets_mut(), &catalog, method, params)
                }
                OpenDocument::Drawing(_) => Err(DomainError::invariant(
                    "assets",
                    format!("{method}: target must be a Part or Assembly document"),
                )),
            }
        }
        m if m.starts_with("sketch.") || m.starts_with("sketch3d.") => {
            let id = doc_id_from_params(ws, params)?;
            match ws.document_mut(id)? {
                OpenDocument::Part(s) => {
                    handle_sketch_wire(s.document.sketches_mut(), method, params)
                }
                _ => Err(DomainError::invariant(
                    "sketch",
                    format!("{method}: target must be a Part document"),
                )),
            }
        }
        m if part_wire_methods().contains(&m) => {
            let id = doc_id_from_params(ws, params)?;
            let mut doc = match ws.document(id) {
                Some(OpenDocument::Part(s)) => s.document.clone(),
                _ => {
                    return Err(DomainError::invariant(
                        "part",
                        format!("{method}: target must be an open Part document"),
                    ));
                }
            };
            let out = dispatch_part_wire(&mut doc, &mut ws.part_eval, method, params)?;
            if let Ok(OpenDocument::Part(s)) = ws.document_mut(id) {
                s.document = doc;
            }
            ws.refresh_and_propagate(id)?;
            Ok(out)
        }
        m if assembly_wire_methods().contains(&m) => {
            let id = doc_id_from_params(ws, params)?;
            let mut doc = match ws.document(id) {
                Some(OpenDocument::Assembly(s)) => s.document.clone(),
                _ => {
                    return Err(DomainError::invariant(
                        "assembly",
                        format!("{method}: target must be an open Assembly document"),
                    ));
                }
            };
            let snaps = ws.snapshots().clone();
            let out = dispatch_assembly_wire(&mut doc, &mut ws.asm_eval, &snaps, method, params)?;
            if let Ok(OpenDocument::Assembly(s)) = ws.document_mut(id) {
                s.document = doc;
            }
            ws.refresh_and_propagate(id)?;
            Ok(out)
        }
        m if drawing_wire_methods().contains(&m) => {
            let id = doc_id_from_params(ws, params)?;
            let mut doc = match ws.document(id) {
                Some(OpenDocument::Drawing(s)) => s.document.clone(),
                _ => {
                    return Err(DomainError::invariant(
                        "drawing",
                        format!("{method}: target must be an open Drawing document"),
                    ));
                }
            };
            let snaps = ws.snapshots().clone();
            let out = dispatch_drawing_wire(&mut doc, &mut ws.dwg_proj, &snaps, method, params)?;
            if let Ok(OpenDocument::Drawing(s)) = ws.document_mut(id) {
                s.document = doc;
            }
            ws.refresh_and_propagate(id)?;
            Ok(out)
        }
        _ => Err(DomainError::NotFound {
            kind: "WireMethod",
            key: method.to_owned(),
        }),
    }
}

fn doc_id_from_params(ws: &Workspace, params: &Value) -> Result<DocumentId, DomainError> {
    if let Some(raw) = params.get("document_id").and_then(Value::as_u64) {
        return DocumentId::try_new(raw);
    }
    ws.active_id()
        .ok_or_else(|| DomainError::invariant("WorkspaceHost", "no active document open"))
}

fn parse_vec3(params: &Value, key: &str) -> Option<Vec3> {
    let arr = params.get(key)?.as_array()?;
    if arr.len() != 3 {
        return None;
    }
    Some(Vec3::new(
        arr[0].as_f64()?,
        arr[1].as_f64()?,
        arr[2].as_f64()?,
    ))
}
