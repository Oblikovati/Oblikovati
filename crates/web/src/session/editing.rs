// SPDX-License-Identifier: GPL-2.0-only
//! Parameter edits, undo/redo, and BRep-to-WebGPU scene refresh for `WebSession`.

use super::{DEFAULT_BODY_COLOR, WebSession};
use crate::{WebCommand, WebFeatureSummary, WebTheme, navigation::oriented_camera};
use oblikovati_viewport::{ViewportNavigation, ViewportScene, ViewportTriangle};
use oblikovati_workspace::WorkspaceDisplaySnapshot;
use std::collections::BTreeSet;

impl WebSession {
    pub(super) fn execute_view_command(&mut self, command: WebCommand) -> Result<(), String> {
        match command {
            WebCommand::Orient { view } => self.orient_view(view),
            WebCommand::Fit => {
                self.navigate_with_status(ViewportNavigation::Fit { margin: 0.12 }, "Fitted view")
            }
            WebCommand::Home => self.navigate_with_status(
                ViewportNavigation::Home { margin: 0.12 },
                "Reset to Home view",
            ),
            WebCommand::SetProjection { perspective } => self.set_projection(perspective),
            WebCommand::SetTheme { theme } => self.set_theme(theme),
            WebCommand::SetNormalDebug { enabled } => self.set_normal_debug(enabled),
            other => self.execute_camera_command(other),
        }
    }

    fn execute_camera_command(&mut self, command: WebCommand) -> Result<(), String> {
        let step = match command {
            WebCommand::Orbit { yaw, pitch } => ViewportNavigation::Orbit { yaw, pitch },
            WebCommand::Pan { dx, dy } => ViewportNavigation::Pan([dx, dy]),
            WebCommand::Zoom { factor, anchor } => ViewportNavigation::Zoom { factor, anchor },
            _ => return Ok(()),
        };
        self.viewport.navigate(step).map(|_| ())
    }

    fn orient_view(&mut self, view: crate::WebViewOrientation) -> Result<(), String> {
        let next = oriented_camera(self.viewport.camera_state()?, view);
        self.viewport.set_camera(next)?;
        let _ = self
            .viewport
            .navigate(ViewportNavigation::Fit { margin: 0.12 });
        self.status_message = format!("Oriented view: {view:?}");
        Ok(())
    }

    fn navigate_with_status(
        &mut self,
        step: ViewportNavigation,
        status: &str,
    ) -> Result<(), String> {
        let _ = self.viewport.navigate(step);
        self.status_message = status.into();
        Ok(())
    }

    fn set_projection(&mut self, perspective: bool) -> Result<(), String> {
        let mut camera = self.viewport.camera_state()?;
        camera.perspective = perspective;
        self.viewport.set_camera(camera)?;
        self.status_message = if perspective {
            "Projection: Perspective".into()
        } else {
            "Projection: Orthographic".into()
        };
        Ok(())
    }

    fn set_theme(&mut self, theme: WebTheme) -> Result<(), String> {
        self.theme = theme;
        self.viewport.set_background(theme.viewport_background())?;
        self.status_message = format!("Theme: {theme:?}");
        Ok(())
    }

    fn set_normal_debug(&mut self, enabled: bool) -> Result<(), String> {
        self.normal_debug = enabled;
        self.viewport
            .set_normal_debug(self.current_scene.as_ref(), enabled)?;
        self.status_message = if enabled {
            "Normal debug enabled".into()
        } else {
            "Normal debug disabled".into()
        };
        Ok(())
    }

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
        self.cached_features = summarize_features(&display);
        self.visible_bodies = visible_bodies;
        self.apply_scene_to_viewport(scene, fit_camera)
    }

    fn apply_scene_to_viewport(
        &mut self,
        scene: ViewportScene,
        fit_camera: bool,
    ) -> Result<(), String> {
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
            dotted_faces: Default::default(),
            edge_colors: Default::default(),
            triangles: Vec::new(),
        };
        self.viewport.submit(&empty)?;
        self.current_scene = Some(empty);
        self.cached_features.clear();
        self.visible_bodies = 0;
        Ok(())
    }
}

fn summarize_features(display: &WorkspaceDisplaySnapshot) -> Vec<WebFeatureSummary> {
    display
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
        .collect()
}

fn build_web_scene(
    display: &WorkspaceDisplaySnapshot,
    background: [f64; 3],
) -> (ViewportScene, usize) {
    let mut triangles = Vec::new();
    let mut bodies = BTreeSet::new();
    for (face_index, face) in display.faces.iter().enumerate() {
        bodies.insert(face.feature_id.raw());
        push_face_triangles(&mut triangles, face_index, &face.triangles, &face.normals);
    }
    let scene = ViewportScene {
        background,
        dotted_faces: Default::default(),
        edge_colors: Default::default(),
        triangles,
    };
    (scene, bodies.len())
}

fn push_face_triangles(
    triangles: &mut Vec<ViewportTriangle>,
    face_index: usize,
    face_triangles: &[[[f64; 3]; 3]],
    face_normals: &[[[f64; 3]; 3]],
) {
    for (tri_idx, positions) in face_triangles.iter().enumerate() {
        let normals = face_normals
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
