// SPDX-License-Identifier: GPL-2.0-only
//! Clicks in the view that select parts of a control cage for an open Freeform panel (#4405).
//!
//! The view draws the smooth surface, not its cage. Thus a click selects the part of a cage that is
//! nearest to the place on the surface. The panel then takes it as `model.select` gives it.
mod cut_points;

use super::{next_unfilled_selector, preview::ALIGN_FORM, selector_kinds};
use crate::runtime::{
    DesktopRuntime, freeform_commands::shown_choice, part_panel_picks::SelectorField,
};
use oblikovati_api::wire::FreeformGetCageResult;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::Vec3;
use oblikovati_workspace::DocumentFiles;

/// A click beside the surface at most this far from a border of the cage selects the border.
const BORDER_PIXELS: f64 = 8.0;

/// The panel of the subdivision tools.
const EDIT_SUBDIV: &str = "Surface.EditSubdiv";
/// Its field that takes places on edges.
const CUT_POINTS: &str = "cutPoints";

/// Where a click is: on the surface in cm, or beside it in pixels of the window.
enum Place {
    Surface([f64; 3]),
    Window([i32; 2]),
}

/// A part of a cage: its reference and its corners. A vertex has one, and an edge has two.
type CagePart = (String, Vec<[f64; 3]>);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give a click in the view to the open Freeform panel. False when no such panel is open, or
    /// when the click is not on an item that its active selection takes.
    ///
    /// A second click on an item takes it out, thus a click with Ctrl does the same.
    pub(in crate::runtime) fn offer_click_to_freeform_panel(&mut self, pixel: [i32; 2]) -> bool {
        let Some((kind, is_other)) = self.freeform_pick_kind() else {
            return false;
        };
        let found = match is_other || !is_cage_kind(kind) {
            true => self.item_at(kind, pixel),
            false => self.cage_part_at(kind, pixel),
        };
        match found {
            Ok(Some(item)) => self.toggle_freeform_ref(item),
            Ok(None) => return false,
            Err(reason) => self.status_message = reason,
        }
        true
    }

    /// What the active selection takes, and whether it is an item of another body.
    fn freeform_pick_kind(&self) -> Option<(SelectorKind, bool)> {
        if !self.is_head_owned_contextual_panel() {
            return None;
        }
        let panel = self.shell.property_panel();
        let spec = panel.active_spec()?;
        if !spec.command_id.starts_with("Freeform.") {
            return None;
        }
        let kinds = selector_kinds(spec);
        let active = panel.active_selector().map(str::to_owned);
        let active = active.or_else(|| next_unfilled_selector(spec));
        let chosen = kinds.iter().find(|(id, _)| Some(id) == active.as_ref());
        let (id, kind) = chosen.or(kinds.first())?;
        let is_other = spec.command_id == "Freeform.MatchEdge" && id == "target";
        Some((*kind, is_other))
    }

    /// The item at a pixel, or the nearest part of a form when the field takes one.
    pub(in crate::runtime) fn cage_vertex_or_item_at(
        &mut self,
        field: &SelectorField,
        pixel: [i32; 2],
    ) -> Result<Option<String>, String> {
        match self.cage_kind(field) {
            Some(_) if field.id == CUT_POINTS => self.cut_point_at(pixel),
            Some(kind) => self.cage_part_at(kind, pixel),
            None => self.item_at(field.kind, pixel),
        }
    }

    /// The part of a form that the field takes, which the view does not draw.
    fn cage_kind(&self, field: &SelectorField) -> Option<SelectorKind> {
        let spec = self.shell.property_panel().active_spec()?;
        match spec.command_id.as_str() {
            // The surface to align to is not a part of a form, and a form has no curve or plane.
            EDIT_SUBDIV => {
                let is_part = is_cage_kind(field.kind) && field.id != "surface";
                is_part.then_some(field.kind)
            }
            ALIGN_FORM if field.id == "geometry" => {
                let is_vertex = shown_choice(spec, "mode") == Some("Vertex");
                is_vertex.then_some(SelectorKind::Vertex)
            }
            _ => None,
        }
    }

    /// The part of a form that is nearest to a click.
    pub(in crate::runtime) fn cage_part_at(
        &mut self,
        kind: SelectorKind,
        pixel: [i32; 2],
    ) -> Result<Option<String>, String> {
        let hit = self.pick_surface_at(pixel)?;
        let place = hit.map_or(Place::Window(pixel), |hit| Place::Surface(hit.point));
        let mut parts = Vec::new();
        for id in self.freeform_feature_ids() {
            let cage = self.query_freeform_cage(id)?;
            parts.extend(cage_parts(id, kind, &cage));
        }
        let far = parts
            .into_iter()
            .filter_map(|(item, corners)| Some((self.distance_from(&place, &corners)?, item)));
        let nearest = far.min_by(|a, b| a.0.total_cmp(&b.0));
        Ok(nearest.map(|(_, item)| item))
    }

    /// Distance of a cage part from a click; nothing when the part is too far from it.
    fn distance_from(&self, place: &Place, corners: &[[f64; 3]]) -> Option<f64> {
        let pixel = match place {
            Place::Surface(at) => return Some(polygon_distance(*at, corners)),
            Place::Window(pixel) => pixel,
        };
        let flat = |at: [i32; 2]| [f64::from(at[0]), f64::from(at[1]), 0.0];
        let shown: Option<Vec<[f64; 3]>> = corners
            .iter()
            .map(|corner| self.view_pixel(*corner).map(flat))
            .collect();
        let far = polygon_distance(flat(*pixel), &shown?);
        (far <= BORDER_PIXELS).then_some(far)
    }
}

/// The kinds of items that a control cage has.
const fn is_cage_kind(kind: SelectorKind) -> bool {
    matches!(
        kind,
        SelectorKind::Vertex | SelectorKind::Edge | SelectorKind::Face | SelectorKind::Body
    )
}

/// The parts of the cage of the feature `id` that a selection of `kind` takes. A body is selected
/// through its faces.
fn cage_parts(id: u64, kind: SelectorKind, cage: &FreeformGetCageResult) -> Vec<CagePart> {
    let vertices = cage.vertices.as_deref().unwrap_or_default();
    let corner = |vertex: &i64| vertices.get(usize::try_from(*vertex).ok()?).copied();
    let corners = |of: &[i64]| of.iter().filter_map(corner).collect::<Vec<_>>();
    let faces = cage.faces.as_deref().unwrap_or_default().iter();
    let faces = faces.map(|face| corners(face.vertices.as_deref().unwrap_or_default()));
    match kind {
        SelectorKind::Vertex => named(id, "vertex", vertices.iter().map(|at| vec![*at])),
        SelectorKind::Edge => {
            let edges = crate::runtime::freeform_commands::cage_edges_list(cage);
            named(id, "edge", edges.iter().map(|edge| corners(edge)))
        }
        SelectorKind::Face => named(id, "face", faces),
        _ => faces.map(|at| (format!("freeform/{id}"), at)).collect(),
    }
}

/// The parts with their references, which count from 0.
fn named(id: u64, part: &str, places: impl Iterator<Item = Vec<[f64; 3]>>) -> Vec<CagePart> {
    let numbered = places.enumerate();
    let name = |(index, at)| (format!("freeform/{id}/{part}/{index}"), at);
    numbered.map(name).collect()
}

/// Distance from `at` to a vertex, an edge, or a face with `corners` around it.
fn polygon_distance(at: [f64; 3], corners: &[[f64; 3]]) -> f64 {
    let Some((first, rest)) = corners.split_first() else {
        return f64::MAX;
    };
    match rest {
        [] => Vec3::dist(at, *first),
        [second] => segment_distance(at, [*first, *second]),
        _ => rest
            .windows(2)
            .map(|pair| triangle_distance(at, [*first, pair[0], pair[1]]))
            .fold(f64::MAX, f64::min),
    }
}

fn segment_distance(at: [f64; 3], [start, end]: [[f64; 3]; 2]) -> f64 {
    let share = segment_share(at, [start, end]);
    let along = Vec3::sub(end, start);
    Vec3::dist(at, Vec3::add(start, Vec3::scale(along, share)))
}

/// The part of the segment before its point that is nearest to `at`.
fn segment_share(at: [f64; 3], [start, end]: [[f64; 3]; 2]) -> f64 {
    let along = Vec3::sub(end, start);
    let length = Vec3::norm_sq(along);
    match length == 0.0 {
        true => 0.0,
        false => (Vec3::dot(Vec3::sub(at, start), along) / length).clamp(0.0, 1.0),
    }
}

fn triangle_distance(at: [f64; 3], corners: [[f64; 3]; 3]) -> f64 {
    let [a, b, c] = corners;
    let sides = [[a, b], [b, c], [c, a]];
    let normal = Vec3::cross(Vec3::sub(b, a), Vec3::sub(c, a));
    let is_inside = |[start, end]: &[[f64; 3]; 2]| {
        let inward = Vec3::cross(normal, Vec3::sub(*end, *start));
        Vec3::dot(inward, Vec3::sub(at, *start)) >= 0.0
    };
    let area = Vec3::norm(normal);
    if area > 0.0 && sides.iter().all(is_inside) {
        return Vec3::dot(normal, Vec3::sub(at, a)).abs() / area;
    }
    let far = sides.map(|side| segment_distance(at, side));
    far.into_iter().fold(f64::MAX, f64::min)
}

#[cfg(test)]
#[path = "view_picks_tests.rs"]
mod tests;
