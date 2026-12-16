// SPDX-License-Identifier: GPL-2.0-only
//! Dispatches [`GuiShellAction`] and [`GuiParameterAction`] emitted by `GuiFrameEngine::frame`
//! onto canonical [`Workspace`] / [`WorkspaceHost`] with zero legacy owner dependencies.

use super::{DesktopRuntime, DisplayHost, updater_wire};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::DocumentSketchId;
use oblikovati_gui::{
    GuiBrowserChoice, GuiCubeFace, GuiDocumentTemplate, GuiExtrudeDirection, GuiOrientCommand,
    GuiOriginPlaneKind, GuiParameterAction, GuiParameterMutation, GuiShellAction, GuiTemplateKind,
    GuiViewCommand, GuiViewProjection,
};
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::{DocumentFiles, WorkspaceHost};
use serde::Serialize;
use serde_json::json;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Apply one [`GuiShellAction`] emitted by `GuiFrameEngine::frame`.
    pub(super) fn handle_shell_action(&mut self, action: &GuiShellAction) {
        match action {
            GuiShellAction::Exit => self.exit_requested = true,
            GuiShellAction::NewPart => {
                self.wire_exec(
                    METHOD_DOCUMENTS_CREATE,
                    &json!({ "type": "part", "name": "Part1" }),
                );
            }
            GuiShellAction::CreateDocument(tpl) => self.create_from_template(tpl),
            GuiShellAction::OpenDocument(args) => self.wire_exec(METHOD_DOCUMENTS_OPEN, args),
            GuiShellAction::ActivateDocument(args) => {
                self.active_sketch = None;
                self.wire_exec(METHOD_DOCUMENTS_ACTIVATE, args);
            }
            GuiShellAction::ActivateWindow(id) => {
                self.active_sketch = None;
                self.wire_exec(METHOD_DOCUMENTS_ACTIVATE, &json!({ "id": id }));
            }
            GuiShellAction::CloseDocument(args) => {
                self.active_sketch = None;
                self.wire_exec(METHOD_DOCUMENTS_CLOSE, args);
            }
            GuiShellAction::CloseDocumentWindow(id) => {
                self.active_sketch = None;
                self.wire_exec(METHOD_DOCUMENTS_CLOSE, &json!({ "id": id, "force": false }));
            }
            GuiShellAction::Save => self.save_active_doc(),
            GuiShellAction::SaveDocumentAs(args) => self.wire_exec(METHOD_DOCUMENTS_SAVE_AS, args),
            GuiShellAction::ShowHome => {
                self.active_sketch = None;
                self.show_home = true;
            }
            GuiShellAction::Undo => self.run_active_undo(true),
            GuiShellAction::Redo => self.run_active_undo(false),
            GuiShellAction::JumpHistoryTo { document, position } => {
                self.wire_exec(
                    METHOD_TRANSACTION_JUMP_TO,
                    &json!({ "document": document, "position": position }),
                );
            }
            GuiShellAction::UpdatePart => {
                let _ = self.sync_display_from_workspace();
            }
            GuiShellAction::Home => self.orient_camera_home(),
            GuiShellAction::OrientView { command, .. } => self.orient_camera(*command),
            GuiShellAction::SetViewProjection(proj) => self.set_camera_projection(*proj),
            GuiShellAction::ViewCommand(cmd) => self.handle_view_command(cmd),
            GuiShellAction::SetTheme(name) => self.set_active_theme(name),
            GuiShellAction::SetColorScheme(args) => {
                self.wire_exec(METHOD_COLOR_SCHEMES_SET_ACTIVE, args);
            }
            GuiShellAction::SetKeymap(prefs) => {
                let km = &mut self.workspace.preferences_mut().keymap;
                km.enable_default_aliases(prefs.default_aliases);
                self.wire_exec(METHOD_KEYMAP_IMPORT, &prefs.delta);
            }
            GuiShellAction::SetMarkingMenu(args) => {
                self.wire_exec(METHOD_UI_SET_MARKING_MENU, args);
            }
            GuiShellAction::SetDocumentUnits { request, .. } => {
                self.wire_exec(METHOD_DOCUMENTS_SET_UNITS, request);
            }
            GuiShellAction::SetDocumentProperty(args) => {
                self.wire_exec(METHOD_DOCUMENTS_SET_PROPERTY, args);
            }
            GuiShellAction::SetDocumentSketchSettings { settings, .. } => {
                self.wire_exec(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, settings);
            }
            GuiShellAction::StartSketchOn(plane) => self.start_sketch_on_plane(*plane),
            GuiShellAction::EditSketch { sketch, .. } => {
                self.active_sketch = Some(*sketch);
                self.wire_exec(METHOD_SKETCH_EDIT, &json!({ "sketchIndex": sketch.0 }));
            }
            GuiShellAction::FinishSketch => {
                if let Some(sk) = self.active_sketch.take() {
                    self.wire_exec(METHOD_SKETCH_EXIT_EDIT, &json!({ "sketchIndex": sk.0 }));
                }
            }
            GuiShellAction::SetSketchVisibility {
                sketch, visible, ..
            } => {
                self.wire_exec(
                    METHOD_SKETCH_SET_PROPERTY,
                    &json!({
                        "sketchIndex": sketch.0,
                        "property": "visible",
                        "value": if *visible { "true" } else { "false" }
                    }),
                );
            }
            GuiShellAction::OpenExtrude => {
                self.shell.request_extrusion();
            }
            GuiShellAction::Extrude {
                sketch,
                profile,
                distance,
                direction,
                ..
            } => {
                let dir = match direction {
                    GuiExtrudeDirection::Negative => "negative",
                    GuiExtrudeDirection::Symmetric => "symmetric",
                    GuiExtrudeDirection::Asymmetric => "asymmetric",
                    GuiExtrudeDirection::Positive => "positive",
                };
                self.wire_exec(
                    METHOD_FEATURES_ADD,
                    &json!({
                        "kind": "extrude",
                        "args": {
                            "sketchIndex": sketch.0,
                            "profileIndex": profile,
                            "distance": distance,
                            "direction": dir
                        }
                    }),
                );
            }
            GuiShellAction::CreateFillet(req) => {
                self.wire_exec(
                    METHOD_FEATURES_ADD,
                    &json!({ "kind": "fillet", "args": { "radius": req.radius } }),
                );
            }
            GuiShellAction::CreateChamfer(req) => {
                self.wire_exec(
                    METHOD_FEATURES_ADD,
                    &json!({ "kind": "chamfer", "args": { "distance": req.radius } }),
                );
            }
            GuiShellAction::Parameter { mutation, request } => {
                let method = match mutation {
                    GuiParameterMutation::Add => METHOD_PARAMETERS_ADD,
                    GuiParameterMutation::Set => METHOD_PARAMETERS_SET,
                };
                self.wire_exec(method, request);
            }
            GuiShellAction::BrowserChoice { choice, .. } => self.handle_browser_choice(choice),
            GuiShellAction::CreateSketchBlock(name) => {
                self.wire_exec(
                    METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
                    &json!({ "name": name }),
                );
            }
            GuiShellAction::PlaceSketchBlock(name) => {
                if let Some(sk) = self.active_sketch {
                    self.wire_exec(
                        METHOD_SKETCH_ADD_BLOCK_INSTANCE,
                        &json!({ "sketchIndex": sk.0, "definition": name, "position": [0.0, 0.0], "scale": 1.0 }),
                    );
                }
            }
            GuiShellAction::ExplodeSketchBlock {
                sketch, instance, ..
            } => {
                self.wire_exec(
                    METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
                    &json!({ "sketchIndex": sketch.0, "instanceId": instance.0 }),
                );
            }
            GuiShellAction::PlaceComponent { request, .. } => {
                self.wire_exec(METHOD_ASSEMBLY_PLACE, request);
            }
            GuiShellAction::CommandBar(oblikovati_gui::GuiCommandBarAction::Submit(line)) => {
                let res = self.workspace.submit_command_line(line);
                if !res.error.is_empty() {
                    self.status_message = res.error;
                } else if !res.prompt.is_empty() {
                    self.status_message = res.prompt;
                }
            }
            _ => {}
        }
        if !matches!(
            action,
            GuiShellAction::Save | GuiShellAction::SaveDocumentAs(_)
        ) {
            let _ = self.sync_display_from_workspace();
        }
    }

    /// Apply one [`GuiParameterAction`] emitted by the Parameter Editor panel.
    pub(super) fn handle_parameter_action(&mut self, action: &GuiParameterAction) {
        match action {
            GuiParameterAction::Add(add) => {
                let expr = match &add.value {
                    oblikovati_gui::GuiParameterInitialValue::Numeric(s)
                    | oblikovati_gui::GuiParameterInitialValue::Text(s) => s.clone(),
                    oblikovati_gui::GuiParameterInitialValue::Boolean(b) => b.to_string(),
                };
                self.wire_exec(
                    METHOD_PARAMETERS_ADD,
                    &json!({ "name": add.name, "expression": expr }),
                );
            }
            GuiParameterAction::ExportXml {
                filename, key_only, ..
            } => {
                self.wire_exec(
                    METHOD_PARAMETERS_EXPORT,
                    &json!({ "filename": filename, "keyOnly": key_only }),
                );
            }
            _ => {}
        }
        let _ = self.sync_display_from_workspace();
    }

    fn create_from_template(&mut self, tpl: &GuiDocumentTemplate) {
        let (kind, name) = match tpl.kind {
            GuiTemplateKind::Part | GuiTemplateKind::SheetMetal => ("part", "Part1"),
            GuiTemplateKind::Assembly => ("assembly", "Assembly1"),
            GuiTemplateKind::Drawing => ("drawing", "Drawing1"),
            GuiTemplateKind::Presentation => ("presentation", "Presentation1"),
        };
        let sub_type = if tpl.kind == GuiTemplateKind::SheetMetal {
            oblikovati_api::types::SUB_TYPE_SHEET_METAL_PART.0.as_ref()
        } else {
            ""
        };
        self.active_sketch = None;
        self.show_home = false;
        self.wire_exec(
            METHOD_DOCUMENTS_CREATE,
            &json!({ "type": kind, "name": name, "subType": sub_type }),
        );
    }

    fn save_active_doc(&mut self) {
        let Some(id) = self.workspace.active_document_id() else {
            return;
        };
        if let Err(err) = self
            .workspace
            .save_document(id, &self.version, &mut self.guids)
        {
            self.status_message = err.to_string();
        }
    }

    fn run_active_undo(&mut self, is_undo: bool) {
        let Some(id) = self.workspace.active_document_id() else {
            return;
        };
        let res = if is_undo {
            self.workspace.undo(id)
        } else {
            self.workspace.redo(id)
        };
        if let Err(err) = res {
            self.status_message = err.to_string();
        }
    }

    fn start_sketch_on_plane(&mut self, plane: GuiOriginPlaneKind) {
        let plane_str = match plane {
            GuiOriginPlaneKind::Xy => "xy",
            GuiOriginPlaneKind::Xz => "xz",
            GuiOriginPlaneKind::Yz => "yz",
        };
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        let req = serde_json::to_vec(&json!({ "plane": plane_str })).unwrap_or_default();
        if let Ok(bytes) = host.call(METHOD_SKETCH_CREATE, &req)
            && let Ok(res) = serde_json::from_slice::<CreateSketchResult>(&bytes)
        {
            self.active_sketch = Some(DocumentSketchId(res.sketch_index.max(0) as u64));
        }
    }

    fn handle_browser_choice(&mut self, choice: &GuiBrowserChoice) {
        match choice {
            GuiBrowserChoice::CopyPartView(id) => {
                self.wire_exec(METHOD_PART_DESIGN_VIEWS_COPY, &json!({ "id": id }));
            }
            GuiBrowserChoice::RenamePartView { id, name } => {
                self.wire_exec(
                    METHOD_PART_DESIGN_VIEWS_RENAME,
                    &json!({ "id": id, "name": name }),
                );
            }
            GuiBrowserChoice::ActivatePartView(id) => {
                self.wire_exec(METHOD_PART_DESIGN_VIEWS_ACTIVATE, &json!({ "id": id }));
            }
            _ => {}
        }
    }

    pub(super) fn orient_camera_home(&mut self) {
        let cam = self.workspace.camera_mut();
        cam.eye = [12.0, 12.0, 12.0];
        cam.target = [0.0, 0.0, 0.0];
        cam.up = [0.0, 0.0, 1.0];
        self.camera_dirty = true;
    }

    fn orient_camera(&mut self, cmd: GuiOrientCommand) {
        let (eye, up) = match cmd {
            GuiOrientCommand::Face(GuiCubeFace::Front) => ([0.0, -20.0, 0.0], [0.0, 0.0, 1.0]),
            GuiOrientCommand::Face(GuiCubeFace::Back) => ([0.0, 20.0, 0.0], [0.0, 0.0, 1.0]),
            GuiOrientCommand::Face(GuiCubeFace::Left) => ([-20.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            GuiOrientCommand::Face(GuiCubeFace::Right) => ([20.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            GuiOrientCommand::Face(GuiCubeFace::Top) => ([0.0, 0.0, 20.0], [0.0, 1.0, 0.0]),
            GuiOrientCommand::Face(GuiCubeFace::Bottom) => ([0.0, 0.0, -20.0], [0.0, -1.0, 0.0]),
            _ => ([12.0, 12.0, 12.0], [0.0, 0.0, 1.0]),
        };
        let cam = self.workspace.camera_mut();
        cam.eye = eye;
        cam.target = [0.0, 0.0, 0.0];
        cam.up = up;
        self.camera_dirty = true;
    }

    fn set_camera_projection(&mut self, proj: GuiViewProjection) {
        self.workspace.camera_mut().orthographic = proj == GuiViewProjection::Orthographic;
        self.camera_dirty = true;
    }

    fn handle_view_command(&mut self, cmd: &GuiViewCommand) {
        if let GuiViewCommand::Prompt(Some(text)) = cmd {
            self.status_message = (*text).to_owned();
        }
    }

    fn set_active_theme(&mut self, name: &str) {
        if !self.theme_library.set_active(name) {
            self.status_message = format!("unknown theme {name:?}");
        }
    }

    fn wire_exec<Req: Serialize>(&mut self, method: &str, req: &Req) {
        let Ok(body) = serde_json::to_vec(req) else {
            return;
        };
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        if let Err(err) = host.call(method, &body) {
            self.status_message = err.0;
        }
    }

    /// Dispatch any canonical wire method via [`DisplayHost`] (complete [`WorkspaceHost`] + viewport methods).
    pub fn dispatch_wire(
        &mut self,
        method: &str,
        request: &[u8],
        capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        if method == METHOD_COMMANDS_EXECUTE
            && let Ok(args) =
                oblikovati_workspace::decode_wire_arguments::<ExecuteCommandArgs>(method, request)
        {
            if args.id == "Help.CheckForUpdates" {
                self.shell.open_software_update();
                return oblikovati_workspace::encode_wire_reply(&OKResult { ok: true });
            }
            if args.id == "View.Home" {
                self.orient_camera_home();
                return oblikovati_workspace::encode_wire_reply(&OKResult { ok: true });
            }
        }
        let has_unsaved = self.has_unsaved_documents();
        let mut adapter = updater_wire::RuntimeDisplayAdapter::new(
            capture,
            &mut self.pending_events,
            &mut self.normal_debug,
            &mut self.mesh_colors,
            &mut self.updater,
            &mut self.shell,
            &mut self.exit_requested,
            has_unsaved,
        );
        let host = DisplayHost::new(
            &mut self.workspace,
            &mut self.guids,
            &mut adapter,
            &self.version,
        );
        let reply = Caller::call(&host, method, request);
        if reply.is_ok() {
            self.sync_post_wire_ui_state(method, reply.as_deref().ok());
        }
        reply
    }

    fn sync_post_wire_ui_state(&mut self, method: &str, reply_bytes: Option<&[u8]>) {
        if matches!(
            method,
            METHOD_DOCUMENTS_CREATE | METHOD_DOCUMENTS_OPEN | METHOD_DOCUMENTS_ACTIVATE
        ) {
            self.show_home = false;
            self.active_sketch = None;
        } else if method == METHOD_SKETCH_CREATE
            && let Some(bytes) = reply_bytes
            && let Ok(res) = serde_json::from_slice::<CreateSketchResult>(bytes)
        {
            self.active_sketch = Some(DocumentSketchId(res.sketch_index.max(0) as u64));
        } else if matches!(method, METHOD_SKETCH_EXIT_EDIT | METHOD_FEATURES_ADD) {
            self.active_sketch = None;
        }
        if !matches!(
            method,
            METHOD_DOCUMENTS_SAVE | METHOD_DOCUMENTS_SAVE_AS | METHOD_DOCUMENTS_SAVE_COPY_AS
        ) {
            let _ = self.sync_display_from_workspace();
        }
    }
}
