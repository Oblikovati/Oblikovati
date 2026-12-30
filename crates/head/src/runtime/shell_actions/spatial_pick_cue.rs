// SPDX-License-Identifier: GPL-2.0-only
//! A click in the open 3D sketch without a command: it selects the relation mark, the point, or
//! the curve there, and the cue beside the click offers the other ones (#4431).

use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_command_core::{SelectorKind, SketchAnnotation};
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_gui::{GuiPickCueChoice, GuiSketchPickCue, Sketch3DPanelKind};
use oblikovati_workspace::DocumentFiles;

#[path = "spatial_pick_panel_cues.rs"]
mod panel_cues;

#[derive(Clone, Debug, PartialEq)]
enum SpatialItem {
    Mark(u64),
    /// A point or a curve, in the text of the model selection.
    Entity(String),
    /// A viewport face/geometry cue owned by an active 3D Sketch panel.
    PanelPick(Sketch3DPanelKind),
}

pub(in crate::runtime) struct SpatialPick {
    /// An edit or an undo can remove the items, thus the cue is only for this document state.
    state: (DocumentId, u64),
    pixel: [i32; 2],
    items: Vec<(SpatialItem, String)>,
    active: usize,
    list_open: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Select the first item of the open 3D sketch at `pixel`; false when no item is there.
    pub(in crate::runtime) fn select_in_spatial_sketch(
        &mut self,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<bool, String> {
        if self.open_spatial_sketch().is_none() || self.panel_takes_items() {
            return Ok(false);
        }
        let items = self.spatial_items_at(pixel)?;
        let kept = self.selected_spatial_item_index(&items);
        if self.keeps_spatial_selection(mode, kept.is_none(), !items.is_empty()) {
            return Ok(true);
        }
        let active = kept.filter(|_| mode == ClickMode::Keep).unwrap_or(0);
        let Some((item, _)) = items.get(active).cloned() else {
            self.clear_empty_spatial_pick(mode);
            return Ok(false);
        };
        Ok(self.apply_spatial_pick(pixel, items, active, item, mode))
    }

    fn selected_spatial_item_index(&self, items: &[(SpatialItem, String)]) -> Option<usize> {
        items
            .iter()
            .position(|(item, _)| self.is_selected_item(item))
    }

    fn apply_spatial_pick(
        &mut self,
        pixel: [i32; 2],
        items: Vec<(SpatialItem, String)>,
        active: usize,
        item: SpatialItem,
        mode: ClickMode,
    ) -> bool {
        self.choose_spatial_item(item, mode);
        self.store_spatial_pick(pixel, items, active);
        true
    }

    fn keeps_spatial_selection(&self, mode: ClickMode, miss: bool, hit_item: bool) -> bool {
        mode == ClickMode::Keep
            && miss
            && (!self.selected_model_items().is_empty()
                || (hit_item && self.selected_spatial_mark().is_some()))
    }

    pub(in crate::runtime) fn has_multiple_spatial_pick_candidates(&self) -> bool {
        self.shown_spatial_pick()
            .is_some_and(|pick| pick.items.len() >= 2)
    }

    fn clear_empty_spatial_pick(&mut self, mode: ClickMode) {
        // The context menu on empty space is for the selected item.
        if mode != ClickMode::Keep {
            self.frame.spatial_pick = None;
            self.drop_spatial_mark();
        }
    }

    fn store_spatial_pick(
        &mut self,
        pixel: [i32; 2],
        items: Vec<(SpatialItem, String)>,
        active: usize,
    ) {
        self.frame.spatial_pick = self.document_state().map(|state| SpatialPick {
            state,
            pixel,
            items,
            active,
            list_open: false,
        });
    }

    /// The cue names the face picked by an active 3D Sketch panel (e.g. `"1. Face"`).
    pub(in crate::runtime) fn note_panel_face_pick(&mut self, kind: Sketch3DPanelKind) {
        self.frame.spatial_pick = self.document_state().map(|state| SpatialPick {
            state,
            pixel: [400, 300],
            items: vec![(SpatialItem::PanelPick(kind), "Face".to_owned())],
            active: 0,
            list_open: false,
        });
    }

    /// Select an included curve and show its `"1. Curve (3D Sketch*)"` cue after exiting Include Geometry.
    pub(in crate::runtime) fn note_included_curve_cue(&mut self, id: u64) {
        self.click_model_item(format!("entity:{id}"), ClickMode::Replace);
        self.note_relation_pick([400, 300], (id, false));
    }

    /// Show a `"1. Point (3D Sketch*)"` pick cue after placing a Point/Line at a 3D sketch endpoint.
    pub(in crate::runtime) fn note_point_vertex_cue(&mut self, id: u64) {
        let key = format!("point:{id}");
        self.click_model_item(key.clone(), ClickMode::Replace);
        let label = format!("Point ({})", self.spatial_sketch_name());
        self.frame.spatial_pick = self.document_state().map(|state| SpatialPick {
            state,
            pixel: [400, 300],
            items: vec![(SpatialItem::Entity(key), label)],
            active: 0,
            list_open: false,
        });
    }

    /// The cue names the item that the running relation command took.
    pub(in crate::runtime) fn note_relation_pick(
        &mut self,
        pixel: [i32; 2],
        (id, is_point): (u64, bool),
    ) {
        let (prefix, word) = if is_point {
            ("point", "Point")
        } else {
            ("entity", "Curve")
        };
        let item = SpatialItem::Entity(format!("{prefix}:{id}"));
        let label = format!("{word} ({})", self.spatial_sketch_name());
        self.frame.spatial_pick = self.document_state().map(|state| SpatialPick {
            state,
            pixel,
            items: vec![(item, label)],
            active: 0,
            list_open: false,
        });
    }

    /// The cue names the constraints that Show Constraints found at `pixel`.
    pub(in crate::runtime) fn note_explained_marks(
        &mut self,
        pixel: [i32; 2],
        marks: &std::collections::BTreeSet<u64>,
    ) {
        let items: Vec<_> = marks
            .iter()
            .map(|&id| (SpatialItem::Mark(id), "Constraint".to_owned()))
            .collect();
        self.frame.spatial_pick = (!items.is_empty())
            .then(|| self.document_state())
            .flatten()
            .map(|state| SpatialPick {
                state,
                pixel,
                items,
                active: 0,
                list_open: false,
            });
    }

    fn spatial_items_at(&mut self, pixel: [i32; 2]) -> Result<Vec<(SpatialItem, String)>, String> {
        let sketch = self.spatial_sketch_name();
        let point = self.own_spatial_item(SelectorKind::Vertex, "point:", pixel)?;
        let mut items: Vec<_> = self
            .spatial_dimension_at(pixel)
            .into_iter()
            .map(|id| entity_item("occurrence:dim:", "Dimension", &sketch, id))
            .collect();
        items.extend(
            self.spatial_marks_at(pixel, point)
                .into_iter()
                .map(|id| (SpatialItem::Mark(id), "Constraint".to_owned())),
        );
        items.extend(point.map(|id| entity_item("point:", "Point", &sketch, id)));
        self.append_spatial_curves(pixel, &sketch, &mut items)?;
        self.append_planar_curve_items(pixel, &mut items);
        Ok(items)
    }

    fn append_spatial_curves(
        &mut self,
        pixel: [i32; 2],
        sketch: &str,
        items: &mut Vec<(SpatialItem, String)>,
    ) -> Result<(), String> {
        for id in self.spatial_curves_at(pixel)? {
            items.push(entity_item("entity:", "Curve", sketch, id));
        }
        self.append_spatial_aux_curves(pixel, sketch, items)
    }

    fn append_spatial_aux_curves(
        &mut self,
        pixel: [i32; 2],
        sketch: &str,
        items: &mut Vec<(SpatialItem, String)>,
    ) -> Result<(), String> {
        let hits = [
            self.spatial_helix_axis_at(pixel)?,
            self.spatial_spline_polygon_at(pixel)?,
            self.spatial_spline_handle_at(pixel)?,
        ];
        items.extend(
            AUX_CURVE_KEYS
                .into_iter()
                .zip(hits)
                .filter_map(|(k, id)| Some(entity_item(k, "Curve", sketch, id?))),
        );
        Ok(())
    }

    fn spatial_curves_at(&mut self, pixel: [i32; 2]) -> Result<Vec<u64>, String> {
        let ((ray, _), aperture) = self.pick_sight(pixel)?;
        let Some(part) = self.workspace.active_document().and_then(|it| it.as_part()) else {
            return Ok(Vec::new());
        };
        let line = [ray.origin, ray.direction];
        let hits = part
            .document()
            .sketches()
            .spatial_curves_at(line, |pt| ray_near(line, aperture, pt));
        Ok(hits.into_iter().map(|(id, _)| id).collect())
    }

    fn spatial_helix_axis_at(&mut self, pixel: [i32; 2]) -> Result<Option<u64>, String> {
        let ((ray, _), aperture) = self.pick_sight(pixel)?;
        let Some(part) = self.workspace.active_document().and_then(|it| it.as_part()) else {
            return Ok(None);
        };
        let line = [ray.origin, ray.direction];
        let hit = part
            .document()
            .sketches()
            .spatial_helix_axis_at(line, |pt| ray_near(line, aperture, pt));
        Ok(hit.map(|(id, _)| id))
    }

    fn spatial_spline_polygon_at(&mut self, pixel: [i32; 2]) -> Result<Option<u64>, String> {
        let ((ray, _), aperture) = self.pick_sight(pixel)?;
        let Some(part) = self.workspace.active_document().and_then(|it| it.as_part()) else {
            return Ok(None);
        };
        let line = [ray.origin, ray.direction];
        let hit = part
            .document()
            .sketches()
            .spatial_spline_polygon_at(line, |pt| ray_near(line, aperture, pt));
        Ok(hit.map(|(id, _)| id))
    }

    fn spatial_spline_handle_at(&mut self, pixel: [i32; 2]) -> Result<Option<u64>, String> {
        let ((ray, _), aperture) = self.pick_sight(pixel)?;
        let Some(part) = self.workspace.active_document().and_then(|it| it.as_part()) else {
            return Ok(None);
        };
        let line = [ray.origin, ray.direction];
        let hit = part
            .document()
            .sketches()
            .spatial_spline_handle_at(line, |pt| ray_near(line, aperture, pt));
        Ok(hit.map(|(id, _)| id))
    }

    fn spatial_dimension_at(&self, pixel: [i32; 2]) -> Option<u64> {
        let open = self.edited_spatial_sketch()?.0;
        let ((ray, _), aperture) = self.pick_sight(pixel).ok()?;
        let line = [ray.origin, ray.direction];
        let wide = [aperture[0] * 3.0, aperture[1] * 3.0];
        self.frame.annotations.iter().find_map(|row| match row {
            SketchAnnotation::Dimension(label) if label.sketch == open => {
                ray_near(line, wide, label.at).map(|_| label.constraint)
            }
            _ => None,
        })
    }

    fn append_planar_curve_items(
        &mut self,
        pixel: [i32; 2],
        items: &mut Vec<(SpatialItem, String)>,
    ) {
        let Ok(((ray, _), aperture)) = self.pick_sight(pixel) else {
            return;
        };
        let line = [ray.origin, ray.direction];
        for (key, name) in self.workspace.pick_visible_planar_curves(line, aperture) {
            items.push((SpatialItem::Entity(key), format!("Curve ({name})")));
        }
    }

    fn spatial_sketch_name(&self) -> String {
        self.name_of_spatial_sketch(self.edited_spatial_sketch())
    }

    pub(super) fn name_of_spatial_sketch(&self, open: Option<DocumentSketchId>) -> String {
        let browser = self.frame.projection.browser();
        let mut rows = browser.iter().flat_map(|browser| &browser.sketches);
        if let Some(row) = rows.find(|row| Some(row.id) == open) {
            return row.name.clone();
        }
        let sketches = self.spatial_sketches();
        let pos = open.and_then(|id| sketches.iter().position(|(known, _, _)| *known == id));
        pos.map_or_else(|| "3D Sketch".into(), |i| format!("3D Sketch{}", i + 1))
    }

    fn is_selected_item(&self, item: &SpatialItem) -> bool {
        match item {
            SpatialItem::Mark(id) => self.selected_spatial_mark() == Some(*id),
            SpatialItem::Entity(item) => match self.relation_items() {
                Some(items) => items.contains(item),
                None => self.selected_model_items().contains(item),
            },
            SpatialItem::PanelPick(kind) => self.active_sketch3d_panel() == Some(*kind),
        }
    }

    fn is_chosen(&self, item: &SpatialItem) -> bool {
        match item {
            SpatialItem::Mark(id) => {
                self.is_spatial_mark_focused(*id) || self.is_spatial_mark_visible(*id)
            }
            SpatialItem::Entity(item) => match self.relation_items() {
                Some(items) => items.contains(item),
                None => self.selected_model_items().contains(item),
            },
            SpatialItem::PanelPick(kind) => self.active_sketch3d_panel() == Some(*kind),
        }
    }

    fn choose_spatial_item(&mut self, item: SpatialItem, mode: ClickMode) {
        match item {
            SpatialItem::Mark(id) => self.choose_spatial_mark(id),
            SpatialItem::Entity(item) => {
                let is_reposition = item.starts_with("occurrence:dim:")
                    || (mode == ClickMode::Replace && self.is_spatial_line_item(&item));
                self.drop_spatial_mark();
                self.click_model_item(item, mode);
                if is_reposition {
                    self.status_message = "Release to accept position, press ESC to cancel".into();
                }
            }
            SpatialItem::PanelPick(_) => {}
        }
    }

    /// The point or the curve that the last click selected.
    pub(in crate::runtime) fn clicked_spatial_entity(&self) -> Option<u64> {
        let pick = self.shown_spatial_pick()?;
        match &pick.items[pick.active].0 {
            SpatialItem::Entity(item) => item.rsplit_once(':')?.1.parse().ok(),
            SpatialItem::Mark(_) | SpatialItem::PanelPick(_) => None,
        }
    }

    fn shown_spatial_pick(&self) -> Option<&SpatialPick> {
        let pick = self.frame.spatial_pick.as_ref()?;
        let (item, _) = pick.items.get(pick.active)?;
        let current = Some(pick.state) == self.document_state() && self.is_chosen(item);
        pick.items.first().filter(|_| current).map(|_| pick)
    }

    pub(in crate::runtime) fn spatial_pick_cue(&self) -> Option<GuiSketchPickCue> {
        let pick = self.shown_spatial_pick()?;
        let rows = pick.items.iter().enumerate();
        Some(GuiSketchPickCue {
            pixel: pick.pixel,
            candidates: rows
                .map(|(index, (_, label))| format!("{}. {label}", index + 1))
                .collect(),
            active: pick.active,
            list_open: pick.list_open,
        })
    }

    /// Use the cue of the 3D sketch; `None` when it does not show.
    pub(in crate::runtime) fn use_spatial_pick_cue(
        &mut self,
        choice: GuiPickCueChoice,
    ) -> Option<Result<(), String>> {
        let count = self.shown_spatial_pick()?.items.len();
        let pick = self.frame.spatial_pick.as_mut()?;
        let index = match choice {
            GuiPickCueChoice::ShowList(open) => {
                pick.list_open = open;
                return Some(Ok(()));
            }
            GuiPickCueChoice::Choose(index) => index,
        };
        Some(self.choose_spatial_pick_index(index, count))
    }

    fn choose_spatial_pick_index(&mut self, index: usize, count: usize) -> Result<(), String> {
        let pick = self
            .frame
            .spatial_pick
            .as_mut()
            .ok_or_else(|| format!("sketch candidate {index}: expected an active pick"))?;
        let Some((item, _)) = pick.items.get(index).cloned() else {
            return Err(format!(
                "sketch candidate {index}: expected a number below {count}"
            ));
        };
        (pick.active, pick.list_open) = (index, false);
        if matches!(item, SpatialItem::PanelPick(Sketch3DPanelKind::Line)) {
            self.frame.spatial_pick = None;
        } else if self.relation_items().is_none() {
            self.choose_spatial_item(item, ClickMode::Replace);
        }
        Ok(())
    }

    /// Escape closes the list before it clears the selection; false when no list is open.
    pub(in crate::runtime) fn close_spatial_pick_list(&mut self) -> bool {
        let open = self.shown_spatial_pick().is_some_and(|pick| pick.list_open);
        if let Some(pick) = self.frame.spatial_pick.as_mut() {
            pick.list_open = false;
        }
        open
    }

    /// Drop an active constraint pick cue; false when none is shown.
    pub(in crate::runtime) fn clear_spatial_mark_cue(&mut self) -> bool {
        let is_mark = self
            .shown_spatial_pick()
            .is_some_and(|pick| matches!(pick.items[pick.active].0, SpatialItem::Mark(_)));
        if is_mark {
            self.frame.spatial_pick = None;
        }
        is_mark
    }
}

const AUX_CURVE_KEYS: [&str; 3] = [
    "occurrence:helix_axis:",
    "occurrence:spline_polygon:",
    "occurrence:spline_handle:",
];

fn entity_item(prefix: &str, word: &str, sketch: &str, id: u64) -> (SpatialItem, String) {
    (
        SpatialItem::Entity(format!("{prefix}{id}")),
        format!("{word} ({sketch})"),
    )
}

fn ray_near(line: [[f64; 3]; 2], aperture: [f64; 2], pt: [f64; 3]) -> Option<f64> {
    let [origin, dir] = line;
    let rel = [pt[0] - origin[0], pt[1] - origin[1], pt[2] - origin[2]];
    let t = rel[0] * dir[0] + rel[1] * dir[1] + rel[2] * dir[2];
    if t < 0.0 {
        return None;
    }
    let perp = [
        rel[0] - t * dir[0],
        rel[1] - t * dir[1],
        rel[2] - t * dir[2],
    ];
    let dist = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
    let radius = aperture[0] + t * aperture[1];
    (dist <= radius).then_some(dist)
}
