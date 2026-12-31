// SPDX-License-Identifier: GPL-2.0-only
//! Clicks and drags in the viewport for the 3D sketch tools (#4308).
//!
//! A click selects the point, curve, edge, or face that the window shows at the cursor. A click
//! beside each point gives the position on the plane that faces the view and goes through the
//! last point, thus the user can continue at the depth of the last click.

use super::{
    DesktopRuntime, part_panel_picks::kind_name, part_panels::point_hits_any_widget,
    sketch3d_panels_commit::SelectorSlot,
};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_gui::{Sketch3DPanelKind, Sketch3DTriadAxis};
use oblikovati_viewport::{
    VIEWPORT_PROJECTION_MIN_NORMAL_COSINE, ViewRay, ViewportButton, ViewportEvent, ViewportInput,
    ViewportModifiers,
};
use oblikovati_workspace::DocumentFiles;

#[path = "sketch3d_face_curve.rs"]
pub(super) mod face_curve;
#[path = "sketch3d_face_curve_preview.rs"]
mod face_curve_preview;
#[path = "sketch3d_helix_preview.rs"]
mod helix_preview;
#[path = "sketch3d_pick_strokes.rs"]
mod pick_strokes;

/// The text that a selector shows for an item, and the position of the item.
type SpatialPick = (String, [f64; 3]);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give a pointer event to the open 3D sketch panel; false when the event is not for it.
    pub(super) fn try_route_sketch3d_pointer_event(&mut self, event: &ViewportEvent) -> bool {
        let Some(kind) = self.sketch3d_panels.active_panel() else {
            return false;
        };
        let ViewportEvent::Input(input) = event else {
            return false;
        };
        self.route_sketch3d_input(kind, input)
    }

    fn route_sketch3d_input(&mut self, kind: Sketch3DPanelKind, input: &ViewportInput) -> bool {
        if kind == Sketch3DPanelKind::Transform {
            return self.route_spatial_transform(input);
        }
        match input {
            ViewportInput::Motion { position, .. } => self.drag_sketch3d_triad(*position),
            ViewportInput::Button {
                button,
                pressed,
                position,
                modifiers,
            } => self.route_sketch3d_button(kind, *button, *pressed, *position, *modifiers),
            _ => false,
        }
    }

    fn route_sketch3d_button(
        &mut self,
        kind: Sketch3DPanelKind,
        button: ViewportButton,
        pressed: bool,
        position: [i32; 2],
        modifiers: ViewportModifiers,
    ) -> bool {
        match (button, pressed) {
            (ViewportButton::Left, true) => self.press_sketch3d(kind, position, modifiers),
            (ViewportButton::Left, false) => self.end_sketch3d_triad_drag().is_some(),
            (ViewportButton::Right, true) => self.right_press_sketch3d(kind, position),
            _ => false,
        }
    }

    fn right_press_sketch3d(&mut self, kind: Sketch3DPanelKind, position: [i32; 2]) -> bool {
        if !matches!(
            kind,
            Sketch3DPanelKind::Spline | Sketch3DPanelKind::ControlPointSpline
        ) {
            return false;
        }
        if self.frame.popup_open || point_hits_any_widget(&self.frame.accessible_widgets, position)
        {
            return false;
        }
        if self.sketch3d_panels.selector_picks("points").len() >= 2 {
            self.commit_sketch3d_panel(false);
            return true;
        }
        false
    }

    fn drag_sketch3d_triad(&mut self, position: [i32; 2]) -> bool {
        let drag = self.sketch3d_panels.triad_drag().filter(|it| it.active);
        let Some((axis, origin)) = drag.map(|it| (it.axis, it.origin)) else {
            return false;
        };
        match self.view_line_at(position) {
            Ok((ray, _)) => {
                // A view along the axis or in the plane gives no position; the last one stays.
                let at = point_on_triad(&ray, axis, origin);
                at.is_some_and(|at| self.update_sketch3d_triad_drag(at).is_some())
            }
            Err(reason) => {
                self.status_message = reason;
                true
            }
        }
    }

    fn press_sketch3d(
        &mut self,
        kind: Sketch3DPanelKind,
        position: [i32; 2],
        modifiers: ViewportModifiers,
    ) -> bool {
        if self.frame.popup_open || point_hits_any_widget(&self.frame.accessible_widgets, position)
        {
            return false;
        }
        if kind == Sketch3DPanelKind::CurveOnFace && self.end_face_curve_at(position) {
            return true;
        }
        if let Err(reason) = self.apply_sketch3d_press(kind, position, modifiers) {
            self.status_message = reason;
        }
        true
    }

    fn apply_sketch3d_press(
        &mut self,
        kind: Sketch3DPanelKind,
        position: [i32; 2],
        modifiers: ViewportModifiers,
    ) -> Result<(), String> {
        if modifiers.shift {
            let (_, at) = self.free_sketch3d_point(position)?;
            self.begin_sketch3d_triad_drag(triad_axis_for_modifiers(modifiers), at);
            return Ok(());
        }
        self.click_sketch3d(kind, position)
    }

    fn click_sketch3d(
        &mut self,
        kind: Sketch3DPanelKind,
        position: [i32; 2],
    ) -> Result<(), String> {
        let field = self
            .active_sketch3d_selector()
            .ok_or_else(|| format!("{} has no selection field", kind.title()))?;
        let (item, at) = self.sketch3d_item(kind, &field, position)?;
        if field.id != "points" && self.deselect_sketch3d_pick(&field.id, &item) {
            return Ok(());
        }
        if kind == Sketch3DPanelKind::Circle {
            self.apply_sketch3d_field_edit(&field.id, PanelValue::Selection(Vec::new()));
        }
        self.handle_sketch3d_viewport_pick(&item, at);
        self.include_clicked_item(kind);
        self.note_clicked_item(kind, &field.id, position, (&item, at));
        self.start_face_curve_at(kind, &field.id, position)
    }

    fn note_clicked_item(
        &mut self,
        kind: Sketch3DPanelKind,
        field: &str,
        position: [i32; 2],
        (item, at): (&str, [f64; 3]),
    ) {
        self.note_mirrored_pick(field, position, item);
        self.maybe_note_line_overlap_cue(kind, position, at);
    }

    fn maybe_note_line_overlap_cue(
        &mut self,
        kind: Sketch3DPanelKind,
        position: [i32; 2],
        at: [f64; 3],
    ) {
        if kind == Sketch3DPanelKind::Line
            && self.sketch3d_panels.selector_picks("points").len() == 1
        {
            self.note_overlapping_line_point_candidates(position, at);
        }
    }

    fn deselect_sketch3d_pick(&mut self, field_id: &str, item: &str) -> bool {
        let mut rest: Vec<String> = self
            .sketch3d_panels
            .selector_picks(field_id)
            .iter()
            .map(|(_, picked)| picked.clone())
            .collect();
        if !rest.iter().any(|picked| picked == item) {
            return false;
        }
        rest.retain(|picked| picked != item);
        self.apply_sketch3d_field_edit(field_id, PanelValue::Selection(rest));
        true
    }

    pub(super) fn sketch3d_item(
        &mut self,
        kind: Sketch3DPanelKind,
        field: &SelectorSlot,
        position: [i32; 2],
    ) -> Result<SpatialPick, String> {
        if field.id == "points" && kind == Sketch3DPanelKind::CurveOnFace {
            return self.point_on_selected_face(position);
        }
        let wanted = pick_kind(field);
        if let Some(item) = self.spatial_item_for(kind, field, position)? {
            return Ok(item);
        }
        if field.id == "points" {
            return self.snap_or_free_sketch3d_point(kind, position);
        }
        Err(missing_spatial_item(&field.label, wanted))
    }

    /// Mirror copies the points and the curves of the sketch, but not the edges of a body.
    fn spatial_item_for(
        &mut self,
        kind: Sketch3DPanelKind,
        field: &SelectorSlot,
        position: [i32; 2],
    ) -> Result<Option<SpatialPick>, String> {
        match (kind, field.id.as_str()) {
            (Sketch3DPanelKind::Mirror, "entities") => self.pick_spatial_geometry(position),
            _ => self.pick_spatial_at(pick_kind(field), position),
        }
    }

    fn snap_or_free_sketch3d_point(
        &mut self,
        kind: Sketch3DPanelKind,
        position: [i32; 2],
    ) -> Result<SpatialPick, String> {
        if self.spatial_snap_object()
            && let Some(snapped) = self.snap_sketch3d_point(kind, position)?
        {
            return Ok(snapped);
        }
        self.free_sketch3d_point(position)
    }

    fn snap_sketch3d_point(
        &mut self,
        kind: Sketch3DPanelKind,
        position: [i32; 2],
    ) -> Result<Option<SpatialPick>, String> {
        if matches!(
            kind,
            Sketch3DPanelKind::Line
                | Sketch3DPanelKind::Spline
                | Sketch3DPanelKind::ControlPointSpline
        ) && let Some(planar) = self.snap_planar_point_at(position)?
        {
            return Ok(Some(planar));
        }
        if kind == Sketch3DPanelKind::Line {
            return self.pick_spatial_at(SelectorKind::SketchEntity, position);
        }
        Ok(None)
    }

    fn snap_planar_point_at(&mut self, position: [i32; 2]) -> Result<Option<SpatialPick>, String> {
        let ((ray, _), aperture) = self.pick_sight(position)?;
        let visible_ids = self.visible_planar_sketch_ids();
        if visible_ids.is_empty() {
            return Ok(None);
        }
        let line = [ray.origin, ray.direction];
        Ok(self
            .frame
            .sketches
            .nearest_planar_point_on_ray(line, aperture, &visible_ids)
            .map(|(sid, eid, at)| (format!("planar_point:{sid}:{eid}"), at)))
    }

    fn visible_planar_sketch_ids(&self) -> Vec<u64> {
        self.workspace
            .active_document()
            .and_then(|d| d.as_part())
            .map(|p| {
                p.document()
                    .sketches()
                    .sketches()
                    .iter()
                    .filter(|s| s.visible())
                    .map(|s| s.id().0)
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(super) fn pick_spatial_at(
        &mut self,
        wanted: SelectorKind,
        position: [i32; 2],
    ) -> Result<Option<SpatialPick>, String> {
        let ((ray, spans), aperture) = self.pick_sight(position)?;
        let line = [ray.origin, ray.direction];
        self.workspace
            .pick_spatial_item(wanted, line, &spans, aperture)
            .map_err(|cause| cause.to_string())
    }

    /// The parameters of a position on the selected face, which is the input of the command.
    fn point_on_selected_face(&mut self, position: [i32; 2]) -> Result<SpatialPick, String> {
        let selected = self.sketch3d_panels.selector_picks("face");
        let face = selected.first().map(|(_, face)| face.clone());
        let face = face.ok_or("Fit Points: select the target face first")?;
        let (ray, spans) = self.view_line_at(position)?;
        let hit = self
            .workspace
            .pick_active_surface([ray.origin, ray.direction], &spans)
            .map_err(|cause| cause.to_string())?;
        let on_face = hit.filter(|hit| face == format!("face:{}", hit.face_key));
        let hit = on_face.ok_or("Fit Points: click on the target face")?;
        let [u, v] = hit.uv;
        Ok((format!("uv:{u},{v}"), hit.point))
    }

    /// The panel refuses a field that it does not have.
    pub(super) fn set_shown_sketch3d_field(&mut self, field_id: &str, value: &PanelValue) -> bool {
        let panel = self.shell.property_panel_mut();
        let is_known = panel.edit_field(field_id, value.clone()).is_some();
        if is_known {
            panel.clear_diagnostics();
        }
        is_known
    }

    pub(super) fn sync_sketch3d_selection_field(&mut self, field_id: &str, value: &PanelValue) {
        let PanelValue::Selection(refs) = value else {
            return;
        };
        let max_count = self
            .shell
            .property_panel()
            .active_spec()
            .and_then(|s| {
                super::sketch3d_panels_commit::selector_slots(s)
                    .into_iter()
                    .find(|c| c.id == field_id)
            })
            .and_then(|c| c.max_count);
        self.sketch3d_panels
            .set_selector_picks(field_id, refs, max_count);
    }

    /// The selected items in the text of a panel item; a point is its position.
    pub(super) fn sketch3d_outlined_items(&self) -> Vec<String> {
        let fields = self.sketch3d_panels.all_selector_picks().iter();
        let items = fields.flat_map(|(field, picks)| {
            picks.iter().map(move |(at, item)| match field.as_str() {
                "points" => position_text(*at),
                _ => item.clone(),
            })
        });
        items.collect()
    }

    fn free_sketch3d_point(&self, position: [i32; 2]) -> Result<SpatialPick, String> {
        let (ray, _) = self.view_line_at(position)?;
        let last = self.sketch3d_panels.selector_picks("points").last();
        let base = last.map_or([0.0; 3], |(at, _)| *at);
        let at = match self.selected_guide_plane() {
            Some(normal) => point_on_selected_plane(&ray, normal, base)?,
            None => point_facing_view(&ray, base)
                .ok_or("Points: the work plane is behind the camera at this point")?,
        };
        Ok((position_text(at), at))
    }
}

fn position_text([x, y, z]: [f64; 3]) -> String {
    format!("{x},{y},{z}")
}

/// The 3D sketch commands name their own curves by number, thus an edge of a body is no input.
fn missing_spatial_item(label: &str, wanted: SelectorKind) -> String {
    let wanted = kind_name(wanted);
    format!("{label}: no {wanted} at this point. Select a {wanted}.")
}

fn pick_kind(field: &SelectorSlot) -> SelectorKind {
    match field.id.as_str() {
        "spline" | "curve" | "curves" | "lines" | "entities" => SelectorKind::SketchEntity,
        "secondSet" => SelectorKind::WorkPlane,
        _ => field.kind,
    }
}

/// The position on the plane that the user selected with Shift+Space. A small move of the pointer
/// would be a very large distance on a plane that the view shows as a line.
fn point_on_selected_plane(
    ray: &ViewRay,
    normal: usize,
    base: [f64; 3],
) -> Result<[f64; 3], String> {
    let is_line = ray.direction[normal].abs() < VIEWPORT_PROJECTION_MIN_NORMAL_COSINE;
    let at = point_on_level(ray, normal, base).filter(|_| !is_line);
    at.ok_or_else(|| {
        let plane = ["YZ", "XZ", "XY"][normal];
        format!("Points: the view shows the {plane} plane as a line. Press Shift+Space for a different plane")
    })
}

/// The position on the principal plane through `base` that is nearest to a right angle to the view.
pub(super) fn point_facing_view(ray: &ViewRay, base: [f64; 3]) -> Option<[f64; 3]> {
    let steepness = |axis: &usize| ray.direction[*axis].abs();
    let across = (0..3).max_by(|a, b| steepness(a).total_cmp(&steepness(b)))?;
    point_on_level(ray, across, base)
}

/// The position of a view line where the coordinate `axis` is the one of `base`.
fn point_on_level(ray: &ViewRay, axis: usize, base: [f64; 3]) -> Option<[f64; 3]> {
    let reach = (base[axis] - ray.origin[axis]) / ray.direction[axis];
    if !reach.is_finite() || reach < 0.0 {
        return None;
    }
    let mut at = std::array::from_fn(|i| ray.origin[i] + ray.direction[i] * reach);
    // The calculation can lose the last digits of a coordinate that is known exactly.
    at[axis] = base[axis];
    Some(at)
}

/// Where a drag along an axis or in a plane of the triad puts its origin.
pub(super) fn point_on_triad(
    ray: &ViewRay,
    axis: Sketch3DTriadAxis,
    origin: [f64; 3],
) -> Option<[f64; 3]> {
    use Sketch3DTriadAxis as T;
    match axis {
        T::X => point_on_axis(ray, 0, origin),
        T::Y => point_on_axis(ray, 1, origin),
        T::Z => point_on_axis(ray, 2, origin),
        T::Xy => point_on_level(ray, 2, origin),
        T::Yz => point_on_level(ray, 0, origin),
        T::Xz => point_on_level(ray, 1, origin),
    }
}

/// The position on an axis through `origin` that is nearest to the view line.
fn point_on_axis(ray: &ViewRay, axis: usize, origin: [f64; 3]) -> Option<[f64; 3]> {
    // Without its part along the axis, the view line shows the axis as one point.
    let (j, k) = ((axis + 1) % 3, (axis + 2) % 3);
    let (dj, dk) = (ray.direction[j], ray.direction[k]);
    let offset = [origin[j] - ray.origin[j], origin[k] - ray.origin[k]];
    let reach = offset[0].mul_add(dj, offset[1] * dk) / dj.mul_add(dj, dk * dk);
    let mut at = origin;
    at[axis] = ray.direction[axis].mul_add(reach, ray.origin[axis]);
    at[axis].is_finite().then_some(at)
}

const fn triad_axis_for_modifiers(mods: ViewportModifiers) -> Sketch3DTriadAxis {
    match (mods.control, mods.alt) {
        (true, true) => Sketch3DTriadAxis::Xy,
        (true, false) => Sketch3DTriadAxis::Z,
        (false, true) => Sketch3DTriadAxis::Y,
        (false, false) => Sketch3DTriadAxis::X,
    }
}
