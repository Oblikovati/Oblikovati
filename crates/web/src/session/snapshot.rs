// SPDX-License-Identifier: GPL-2.0-only
//! Serializable UI snapshot extraction from the active `WebSession`.

use super::WebSession;
use crate::{WebCameraSnapshot, WebDocumentSummary, WebParameterSummary, WebStateSnapshot};
use oblikovati_viewport::web::web_worker_pool_size;

impl WebSession {
    /// Build a serializable UI state snapshot for the browser shell.
    /// Example: `let state = session.snapshot();`.
    pub fn snapshot(&self) -> WebStateSnapshot {
        WebStateSnapshot {
            active_document: self.workspace.active_document_id().map(|id| id.raw()),
            documents: self.document_summaries(),
            features: self.cached_features.clone(),
            parameters: self.parameter_summaries(),
            visible_bodies: self.visible_bodies,
            triangle_count: self.current_scene.as_ref().map_or(0, |s| s.triangles.len()),
            can_undo: self.can_undo(),
            can_redo: self.can_redo(),
            theme: self.theme,
            perspective: self.viewport.camera_state().unwrap_or_default().perspective,
            normal_debug: self.normal_debug,
            camera: WebCameraSnapshot::from(self.viewport.camera_state().unwrap_or_default()),
            device_name: self.runtime.device_name(),
            active_workers: web_worker_pool_size(),
            validation_errors: self.runtime.validation_errors().map_or(0, |v| v.len()),
            status_message: self.status_message.clone(),
        }
    }

    fn can_undo(&self) -> bool {
        self.workspace
            .active_document()
            .is_some_and(|doc| doc.can_undo())
    }

    fn can_redo(&self) -> bool {
        self.workspace
            .active_document()
            .is_some_and(|doc| doc.can_redo())
    }

    fn document_summaries(&self) -> Vec<WebDocumentSummary> {
        let active = self.workspace.active_document_id();
        self.workspace
            .documents()
            .iter()
            .map(|(&id, doc)| WebDocumentSummary {
                id: id.raw(),
                name: doc.display_name().to_owned(),
                active: active == Some(id),
                dirty: doc.is_dirty(),
            })
            .collect()
    }

    fn parameter_summaries(&self) -> Vec<WebParameterSummary> {
        self.workspace
            .active_parameter_rows()
            .into_iter()
            .map(|row| WebParameterSummary {
                id: row.id,
                name: row.name,
                expression: row.expression,
                value: row.value,
                unit: row.unit,
            })
            .collect()
    }

    /// Serialize the current UI state snapshot as JSON.
    /// Example: `let json = session.snapshot_json()?;`.
    pub fn snapshot_json(&self) -> Result<String, String> {
        serde_json::to_string(&self.snapshot()).map_err(|err| err.to_string())
    }
}
