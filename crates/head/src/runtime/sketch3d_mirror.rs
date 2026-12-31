// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch -> Mirror: the palette takes geometry and a plane, and the view shows the copies
//! before Apply makes them as one Undo entry (#4430).

use super::super::super::{
    DesktopRuntime,
    sketch3d_panels_commit::{commit_text, encode_wire_cmd},
    sketch3d_panels_helpers::Sketch3DPicks,
};
use oblikovati_api::wire::{METHOD_SKETCH3_D_TRANSFORM, Transform3DArgs};
use oblikovati_command_core::{ModelItem, OriginItem, SelectorKind};
use oblikovati_foundation::{DatumFeatureId, Vec3};
use oblikovati_gui::{GuiModelBrowser, Sketch3DPanelKind};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};
use std::collections::BTreeSet;

const KIND: Sketch3DPanelKind = Sketch3DPanelKind::Mirror;
const UNDO: &str = "3D Mirror";
const GEOMETRY: &str = "entities";
const PLANE: &str = "plane";
const PLANE_PROMPT: &str = "Select plane to mirror about";

type Lines = Vec<[[f64; 3]; 2]>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn is_spatial_mirror(&self) -> bool {
        self.sketch3d_panels.active_panel() == Some(KIND)
    }

    /// What the field with the focus takes.
    pub(in crate::runtime) fn spatial_mirror_prompt(&self) -> &'static str {
        match self.shell.property_panel().active_selector() {
            Some(PLANE) => PLANE_PROMPT,
            _ => KIND.prompt(),
        }
    }

    /// The user chose a field of the palette; a different panel has its own prompts.
    pub(in crate::runtime) fn tell_spatial_mirror_field(&mut self) {
        if self.is_spatial_mirror() {
            let prompt = self.spatial_mirror_prompt();
            self.status_message = prompt.into();
            self.workspace.set_status_text(prompt);
        }
    }

    /// Only the plane field takes a row of the browser, thus the row goes there also while the
    /// user selects geometry.
    pub(in crate::runtime) fn take_mirror_plane_row(&mut self, reference: &str) -> bool {
        let is_plane = ModelItem::of(reference).datum_kind()
            == Some(oblikovati_command_core::WorkFeatureKind::Plane);
        if is_plane {
            let panel = self.shell.property_panel_mut();
            panel.set_active_selector(Some(PLANE.into()));
            self.handle_sketch3d_viewport_pick(reference, [0.0; 3]);
        }
        is_plane
    }

    /// The cue names what a click gave to the geometry field.
    pub(in crate::runtime) fn note_mirrored_pick(
        &mut self,
        field: &str,
        position: [i32; 2],
        item: &str,
    ) {
        if self.is_spatial_mirror() && field == GEOMETRY {
            self.note_panel_geometry_pick(KIND, position, item);
        }
    }

    /// The point or the curve of a 3D sketch at the pixel; a curve wins.
    pub(in crate::runtime) fn pick_spatial_geometry(
        &mut self,
        position: [i32; 2],
    ) -> Result<Option<(String, [f64; 3])>, String> {
        let found = match self.pick_spatial_at(SelectorKind::SketchEntity, position)? {
            Some(found) => Some(found),
            None => self.pick_spatial_at(SelectorKind::Vertex, position)?,
        };
        let is_sketch_item = |item: &str| item.starts_with("entity:") || item.starts_with("point:");
        Ok(found.filter(|(item, _)| is_sketch_item(item)))
    }

    /// Make the copies as one Undo entry; the palette stays open for the next ones.
    pub(in crate::runtime) fn commit_spatial_mirror(
        &mut self,
        picks: &Sketch3DPicks<'_>,
    ) -> Result<String, String> {
        let entities = entities_of(&picks.non_empty_refs(GEOMETRY))?;
        let planes = picks.non_empty_refs(PLANE);
        let plane = planes.first().ok_or("Mirror: expected a mirror plane")?;
        let [origin, normal] = self.mirror_plane_of(plane)?;
        let request = Transform3DArgs {
            op: "mirror".into(),
            entities: Some(entities),
            center: Some(origin.to_vec()),
            axis: Some(normal.to_vec()),
            ..Default::default()
        };
        let build = |index| encode_mirror(request, index);
        let made = self.workspace.commit_sketch3d_batch(UNDO, false, build);
        let made = made.map_err(|cause| cause.to_string())?;
        Ok(commit_text(KIND, &made))
    }

    /// The outlines of the copies that Apply makes. There is none before the plane is known.
    pub(in crate::runtime) fn mirrored_outlines(&mut self) -> Vec<Lines> {
        let Some([origin, normal]) = self.mirror_plane() else {
            return Vec::new();
        };
        let picks = self.sketch3d_panels.selector_picks(GEOMETRY);
        let items: Vec<String> = picks.iter().map(|(_, item)| item.clone()).collect();
        let outlines = items.iter().filter_map(|item| self.outline_of(item).ok());
        let opposite = |at| opposite_place(at, origin, normal);
        outlines
            .map(|lines| lines.iter().map(|line| line.map(opposite)).collect())
            .collect()
    }

    /// A position on the plane and its unit normal. Apply reports a plane that is not there; the
    /// preview only stays away.
    fn mirror_plane(&mut self) -> Option<[[f64; 3]; 2]> {
        let plane = self.mirror_plane_item();
        let plane = plane.filter(|_| self.is_spatial_mirror())?;
        self.mirror_plane_of(&plane).ok()
    }

    fn mirror_plane_of(&mut self, item: &str) -> Result<[[f64; 3]; 2], String> {
        let axes = self.workspace.item_axes(item);
        let [origin, x_axis, y_axis] = axes.map_err(|cause| cause.to_string())?;
        let normal = Vec3::normalize(Vec3::cross(x_axis, y_axis), f64::EPSILON);
        let normal = normal.ok_or_else(|| format!("Mirror: expected a plane, got {item:?}"))?;
        Ok([origin, normal])
    }

    fn mirror_plane_item(&self) -> Option<String> {
        let picks = self.sketch3d_panels.selector_picks(PLANE);
        picks.first().map(|(_, item)| item.clone())
    }

    /// The row of the mirror plane reads as chosen, also after a click on the plane in the view.
    pub(in crate::runtime) fn mark_mirror_plane_row(&self, browser: &mut GuiModelBrowser) {
        let Some(plane) = self
            .mirror_plane_item()
            .filter(|_| self.is_spatial_mirror())
        else {
            return;
        };
        let mut origin = OriginItem::ALL.into_iter();
        if let Some(row) = origin.position(|item| item.reference() == plane) {
            browser.selected_origin_rows = vec![row];
        } else if let Some(Ok(id)) = plane.strip_prefix("plane/").map(str::parse) {
            browser.selected_feature = Some(DatumFeatureId(id));
            browser.selected_features = vec![DatumFeatureId(id)];
        }
    }
}

fn encode_mirror(
    request: Transform3DArgs,
    sketch_index: i64,
) -> Result<Vec<(String, Vec<u8>)>, WorkspaceError> {
    let request = Transform3DArgs {
        sketch_index,
        ..request
    };
    let encoded = encode_wire_cmd(METHOD_SKETCH3_D_TRANSFORM, &request);
    encoded.map(|it| vec![it]).map_err(WorkspaceError::Invalid)
}

/// Each item one time, in the order of the identities.
fn entities_of(items: &[String]) -> Result<Vec<u64>, String> {
    let ids: Result<BTreeSet<u64>, String> = items.iter().map(|item| entity_of(item)).collect();
    ids.map(|ids| ids.into_iter().collect())
}

fn entity_of(item: &str) -> Result<u64, String> {
    let number = item.strip_prefix("entity:").or(item.strip_prefix("point:"));
    let id = number.and_then(|number| number.parse().ok());
    id.ok_or_else(|| format!("Mirror: expected a point or a curve of the 3D sketch, got {item:?}"))
}

fn opposite_place(at: [f64; 3], origin: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
    let distance = Vec3::dot(Vec3::sub(at, origin), normal);
    Vec3::sub(at, Vec3::scale(normal, 2.0 * distance))
}
