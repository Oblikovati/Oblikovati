// SPDX-License-Identifier: GPL-2.0-only
//! The color of the selection on the surface of a selected face (#4429).

use super::DesktopRuntime;
use oblikovati_command_core::ModelItem;
use oblikovati_foundation::{DocumentId, FaceKey};
use oblikovati_viewport::ViewportTriangle;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

/// How much of the color of the selection a face gets. The rest is its own color, thus the user
/// still sees the material.
const SHARE: f32 = 0.5;

/// The faces and the document state for which the scene has the color.
#[derive(Clone, Default, PartialEq)]
struct TintKey {
    document: Option<(DocumentId, u64)>,
    faces: Vec<String>,
    color: Option<[f32; 4]>,
}

/// The colored triangles of the scene, to give them their own color again.
#[derive(Default)]
pub(super) struct FaceTint {
    key: TintKey,
    /// The numbers of the faces in the scene.
    numbers: BTreeSet<usize>,
    colored: Vec<ColoredTriangle>,
}

struct ColoredTriangle {
    index: usize,
    own: [f32; 4],
    shown: [f32; 4],
}

impl FaceTint {
    /// A new scene already has its own colors, thus only a triangle with the given color changes.
    fn restore(&mut self, triangles: &mut [ViewportTriangle]) {
        for colored in self.colored.drain(..) {
            let triangle = triangles.get_mut(colored.index);
            if let Some(triangle) = triangle.filter(|it| it.color == colored.shown) {
                triangle.color = colored.own;
            }
        }
    }

    fn apply(&mut self, triangles: &mut [ViewportTriangle]) {
        let Some(color) = self.key.color else { return };
        for (index, triangle) in triangles.iter_mut().enumerate() {
            let is_selected = |face| self.numbers.contains(&face);
            if !triangle.face_index.is_some_and(is_selected) {
                continue;
            }
            let own = triangle.color;
            let shown = mixed(own, color);
            triangle.color = shown;
            self.colored.push(ColoredTriangle { index, own, shown });
        }
    }
}

/// The transparency of a face does not change with the selection.
fn mixed(own: [f32; 4], color: [f32; 4]) -> [f32; 4] {
    let mix = |part: usize| own[part] + (color[part] - own[part]) * SHARE;
    [mix(0), mix(1), mix(2), own[3]]
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Color the selected faces when the selection or the scene is a new one.
    pub(super) fn refresh_face_tint(&mut self) {
        let key = self.tint_key();
        let is_same = self.frame.outlines.tint.key == key;
        if is_same && (key.faces.is_empty() || !self.frame.scene_dirty) {
            return;
        }
        if !is_same {
            self.frame.outlines.tint.numbers = self.scene_numbers(&key.faces);
            self.frame.outlines.tint.key = key;
        }
        let tint = &mut self.frame.outlines.tint;
        tint.restore(&mut self.current_scene.triangles);
        tint.apply(&mut self.current_scene.triangles);
        self.frame.scene_dirty = true;
    }

    /// A panel of a part shows its own preview colors, thus the faces have no selection color then.
    /// A panel of a 3D sketch has no such colors, and its picks are the selection (#4430).
    fn tinted_items(&self) -> Vec<String> {
        if self.sketch3d_panels.active_panel().is_some() {
            return self.sketch3d_outlined_items();
        }
        if self.part_panel.is_active() || self.panel_takes_items() {
            return Vec::new();
        }
        self.selected_model_items().to_vec()
    }

    fn tint_key(&self) -> TintKey {
        let mut faces = self.tinted_items();
        faces.retain(|item| ModelItem::of(item).is_own_face());
        if faces.is_empty() {
            return TintKey::default();
        }
        let document = self.workspace.active_document();
        let scheme = self.color_scheme().ok();
        TintKey {
            document: document.map(|document| (document.id(), document.generation())),
            faces,
            color: scheme.map(|scheme| scheme.geometry_selection(true)),
        }
    }

    fn scene_numbers(&mut self, faces: &[String]) -> BTreeSet<usize> {
        if faces.is_empty() {
            return BTreeSet::new();
        }
        let items = faces
            .iter()
            .filter_map(|item| ModelItem::of(item).geometry());
        let keys: Vec<_> = items
            .filter_map(|it| FaceKey::decode_hex(it.key).ok())
            .collect();
        let shown = self.workspace.active_display_snapshot().ok().flatten();
        let meshes = shown
            .iter()
            .flat_map(|shown| shown.faces.iter().enumerate());
        let is_selected = |bytes: &[u8]| keys.iter().any(|key| key.as_bytes() == bytes);
        let numbers = meshes.filter(|(_, face)| is_selected(&face.face_key));
        numbers.map(|(number, _)| number).collect()
    }
}

#[cfg(test)]
#[path = "face_tint_tests.rs"]
mod tests;
