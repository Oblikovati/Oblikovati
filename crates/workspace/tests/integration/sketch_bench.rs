// SPDX-License-Identifier: GPL-2.0-only
//! One part with an open sketch, driven through the API and the Command Window.

use crate::seq_guids::SeqGuids;
use oblikovati_api::{client::Caller, types::SKETCH_ENVIRONMENT, wire::*};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

pub struct SketchBench {
    pub workspace: Workspace<MemoryDocumentFiles>,
    pub guids: SeqGuids,
    pub document: DocumentId,
    pub sketch: i64,
}

impl SketchBench {
    /// A part with one sketch on the XY plane; the sketch is not open.
    pub fn new() -> Self {
        let mut workspace = Workspace::new(MemoryDocumentFiles::default());
        let mut guids = SeqGuids::default();
        let document = workspace
            .create_document(DocumentKind::Part, "Part", "0.1.0", &mut guids)
            .expect("part");
        // The host window sets this environment while a sketch is open.
        workspace.set_active_environment(SKETCH_ENVIRONMENT);
        let mut bench = Self {
            workspace,
            guids,
            document,
            sketch: 0,
        };
        let created = bench.ok(METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
        bench.sketch = created["sketchIndex"].as_i64().expect("sketch index");
        bench
    }

    /// The identity of the sketch, which its reference texts and tool fields use.
    pub fn sketch_id(&self) -> u64 {
        let identity = self.workspace.sketch_at_wire_index(self.sketch);
        identity.expect("the sketch of the bench")
    }

    pub fn open() -> Self {
        let mut bench = Self::new();
        bench.ok(METHOD_SKETCH_EDIT, json!({"sketchIndex": bench.sketch}));
        bench
    }

    pub fn call(&mut self, method: &str, body: Value) -> Result<Value, String> {
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, "0.1.0");
        let raw = host
            .call(method, body.to_string().as_bytes())
            .map_err(|cause| cause.0)?;
        Ok(serde_json::from_slice(&raw).unwrap_or(Value::Null))
    }

    pub fn ok(&mut self, method: &str, body: Value) -> Value {
        self.call(method, body.clone())
            .unwrap_or_else(|cause| panic!("{method} {body}: {cause}"))
    }

    /// Add an entity through the API and return its identity; plain numbers are centimetres.
    pub fn add(&mut self, kind: &str, fields: Value) -> u64 {
        self.add_with_points(kind, fields).0
    }

    /// The identity of a new entity, and those of its defining points.
    pub fn add_with_points(&mut self, kind: &str, fields: Value) -> (u64, Vec<u64>) {
        let mut body = json!({"sketchIndex": self.sketch, "kind": kind});
        for (key, value) in fields.as_object().expect("entity fields") {
            body[key] = value.clone();
        }
        let created = self.ok(METHOD_SKETCH_ADD_ENTITY, body);
        let points = created["pointIds"].as_array().expect("points").iter();
        let points = points.map(|id| id.as_u64().expect("id")).collect();
        (created["entityId"].as_u64().expect("id"), points)
    }

    pub fn entities(&mut self) -> Vec<Value> {
        let body = json!({"sketchIndex": self.sketch});
        let listed = self.ok(METHOD_SKETCH_ENTITIES, body);
        listed["entities"].as_array().cloned().unwrap_or_default()
    }

    pub fn of_kind(&mut self, kind: &str) -> Vec<Value> {
        let mut rows = self.entities();
        rows.retain(|row| row["kind"] == kind);
        rows
    }

    /// Change some sketch settings of the document.
    pub fn change_settings(&mut self, change: Value) {
        let mut view = self.ok(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, json!({}));
        for (key, value) in change.as_object().expect("settings") {
            view["settings"][key] = value.clone();
        }
        self.ok(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, view);
    }

    /// Submit one line of the Command Window; panics on an error.
    pub fn type_line(&mut self, line: &str) {
        let result = self.workspace.submit_command_line(line);
        assert_eq!(result.error, "", "{line}");
    }

    /// Start a tool, select entities, and finish it.
    pub fn apply(&mut self, word: &str, entities: &[u64]) -> Result<String, String> {
        self.type_line(word);
        let ids = entities.iter().map(u64::to_string).collect();
        let selected = self
            .workspace
            .edit_active_tool_field("entities", PanelValue::Selection(ids));
        assert_eq!(selected.error, "", "{word}");
        self.workspace
            .commit_active_tool(false)
            .map_err(|cause| cause.to_string())
    }
}
