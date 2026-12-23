// SPDX-License-Identifier: GPL-2.0-only
//! Parameter edits, undo/redo, and BRep-to-WebGPU scene refresh for `WebSession`.

use super::{DEFAULT_BODY_COLOR, WebSession};
use crate::WebFeatureSummary;
use oblikovati_viewport::{ViewportNavigation, ViewportScene, ViewportTriangle};
use oblikovati_workspace::WorkspaceDisplaySnapshot;
use std::collections::BTreeSet;

impl WebSession {
    pub(super) fn edit_parameter(&mut self, name: &str, expression: &str) -> Result<(), String> {
        self.workspace
            .set_active_part_parameter(name, expression)
            .map_err(|err| err.to_string())?;
        self.status_message = format!("Set {name} = {expression}");
        self.refresh_active_scene(false)
    }

    pub(super) fn apply_undo(&mut self) -> Result<(), String> {
        let id = self
            .workspace
            .active_document_id()
            .ok_or_else(|| "undo: expected an active document".to_owned())?;
        self.workspace.undo(id).map_err(|err| err.to_string())?;
        self.status_message = "Undid last edit".into();
        self.refresh_active_scene(false)
    }

    pub(super) fn apply_redo(&mut self) -> Result<(), String> {
        let id = self
            .workspace
            .active_document_id()
            .ok_or_else(|| "redo: expected an active document".to_owned())?;
        self.workspace.redo(id).map_err(|err| err.to_string())?;
        self.status_message = "Redid edit".into();
        self.refresh_active_scene(false)
    }

    pub(super) fn refresh_active_scene(&mut self, fit_camera: bool) -> Result<(), String> {
        let Some(display) = self
            .workspace
            .active_display_snapshot()
            .map_err(|err| err.to_string())?
        else {
            return self.submit_empty_scene();
        };
        let (scene, visible_bodies) = build_web_scene(&display, self.theme.scene_background());
        self.cached_features = display
            .browser_features
            .iter()
            .map(|feat| WebFeatureSummary {
                id: feat.id.raw(),
                name: feat.name.clone(),
                kind: feat.kind.to_owned(),
                status: if feat.suppressed {
                    "Suppressed"
                } else {
                    "Active"
                }
                .into(),
            })
            .collect();
        self.visible_bodies = visible_bodies;
        self.viewport.submit(&scene)?;
        if self.normal_debug {
            self.viewport.set_normal_debug(Some(&scene), true)?;
        }
        self.current_scene = Some(scene);
        if fit_camera && self.visible_bodies > 0 {
            let _ = self
                .viewport
                .navigate(ViewportNavigation::Home { margin: 0.14 });
        }
        Ok(())
    }

    fn submit_empty_scene(&mut self) -> Result<(), String> {
        let empty = ViewportScene {
            background: self.theme.scene_background(),
            triangles: Vec::new(),
        };
        self.viewport.submit(&empty)?;
        self.current_scene = Some(empty);
        self.cached_features.clear();
        self.visible_bodies = 0;
        Ok(())
    }
}

fn build_web_scene(
    display: &WorkspaceDisplaySnapshot,
    background: [f64; 3],
) -> (ViewportScene, usize) {
    let mut triangles = Vec::new();
    let mut bodies = BTreeSet::new();
    for (face_index, face) in display.faces.iter().enumerate() {
        bodies.insert(face.feature_id.raw());
        for (tri_idx, positions) in face.triangles.iter().enumerate() {
            let normals = face
                .normals
                .get(tri_idx)
                .map(|n| n.map(|v| [v[0] as f32, v[1] as f32, v[2] as f32]));
            triangles.push(ViewportTriangle {
                positions: positions.map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]),
                normals,
                color: DEFAULT_BODY_COLOR,
                face_index: Some(face_index),
            });
        }
    }
    (
        ViewportScene {
            background,
            triangles,
        },
        bodies.len(),
    )
}
