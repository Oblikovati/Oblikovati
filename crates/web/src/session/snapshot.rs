// SPDX-License-Identifier: GPL-2.0-only
//! Serializable UI snapshot extraction from the active `WebSession`.

use super::WebSession;
use crate::{WebCameraSnapshot, WebDocumentSummary, WebParameterSummary, WebStateSnapshot};
use oblikovati_viewport::web::web_worker_pool_size;

impl WebSession {
    /// Build a serializable UI state snapshot for the browser shell.
    /// Example: `let state = session.snapshot();`.
    pub fn snapshot(&self) -> WebStateSnapshot {
        let active = self.workspace.active_document_id();
        let documents = self
            .workspace
            .documents()
            .iter()
            .map(|(&id, doc)| WebDocumentSummary {
                id: id.raw(),
                name: doc.display_name().to_owned(),
                active: active == Some(id),
                dirty: doc.is_dirty(),
            })
            .collect();
        let parameters = self
            .workspace
            .active_parameter_rows()
            .into_iter()
            .map(|row| WebParameterSummary {
                id: row.id,
                name: row.name,
                expression: row.expression,
                value: row.value,
                unit: row.unit,
            })
            .collect();
        let (can_undo, can_redo) = self
            .workspace
            .active_document()
            .map_or((false, false), |doc| (doc.can_undo(), doc.can_redo()));
        let camera = self.viewport.camera_state().unwrap_or_default();
        let validation_errors = self.runtime.validation_errors().map_or(0, |v| v.len());
        WebStateSnapshot {
            active_document: active.map(|id| id.raw()),
            documents,
            features: self.cached_features.clone(),
            parameters,
            visible_bodies: self.visible_bodies,
            triangle_count: self
                .current_scene
                .as_ref()
                .map_or(0, |scene| scene.triangles.len()),
            can_undo,
            can_redo,
            theme: self.theme,
            perspective: camera.perspective,
            normal_debug: self.normal_debug,
            camera: WebCameraSnapshot::from(camera),
            device_name: self.runtime.device_name(),
            active_workers: web_worker_pool_size(),
            validation_errors,
            status_message: self.status_message.clone(),
        }
    }

    /// Serialize the current UI state snapshot as JSON.
    /// Example: `let json = session.snapshot_json()?;`.
    pub fn snapshot_json(&self) -> Result<String, String> {
        serde_json::to_string(&self.snapshot()).map_err(|err| err.to_string())
    }
}
