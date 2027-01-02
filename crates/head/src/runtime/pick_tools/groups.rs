// SPDX-License-Identifier: GPL-2.0-only
//! The groups that one hit takes: CVs of a hull, and edges and faces of a subdivision body (#4405).

use super::{
    BodyKind, CvGroup, NO_LOOP,
    cv_net::{Cell, CvNet, Place, distance},
    loops::Boundary,
    pixel_window::{Pixel, gap_to_line, is_inside},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::BodyInfo;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

pub(super) const PICK_RADIUS_PIXELS: f64 = 8.0;
/// tol:contact - two ends of edges at one place (cm) are one vertex of the body.
const SAME_VERTEX_CM: f64 = 1e-6;
const FACE: &str = "face:";
const EDGE: &str = "edge:";

/// Items that go together, and where they are.
struct Group {
    items: Vec<String>,
    /// One point, the two ends of a line, or the corners of a face.
    corners: Vec<Place>,
}

/// The groups of a net. The CV cells of a hit can be more than its corners: a click on one segment
/// takes the complete row.
fn groups_of(net: &CvNet, group: CvGroup) -> Vec<Group> {
    let made = |corners: &[Cell], cells: &[Cell]| Group {
        items: cells.iter().map(|cell| net.item(*cell)).collect(),
        corners: corners.iter().map(|cell| net.place(*cell)).collect(),
    };
    let segments = || net.segments().into_iter();
    match group {
        CvGroup::One | CvGroup::EditPoint => {
            net.cells().iter().map(|it| made(&[*it], &[*it])).collect()
        }
        CvGroup::Segment => segments().map(|(ends, _)| made(&ends, &ends)).collect(),
        CvGroup::Face => net.faces().iter().map(|it| made(it, it)).collect(),
        CvGroup::Row => segments()
            .map(|(ends, axis)| made(&ends, &net.row_through(ends[0], axis)))
            .collect(),
    }
}

/// The distance in pixels to a group; a place in a face has no distance.
fn gap_to(at: Pixel, corners: &[Pixel]) -> f64 {
    match corners {
        [] => f64::INFINITY,
        [only] => gap_to_line(at, [*only; 2]),
        [from, to] => gap_to_line(at, [*from, *to]),
        _ if is_inside(at, corners) => 0.0,
        _ => f64::INFINITY,
    }
}

fn border(corners: &[Pixel]) -> Vec<[Pixel; 2]> {
    let next = corners.iter().cycle().skip(1);
    corners.iter().zip(next).map(|(a, b)| [*a, *b]).collect()
}

/// A CV of a seam is two times in a face or a row.
pub(super) fn without_repeats(items: Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut items = items;
    items.retain(|item| seen.insert(item.clone()));
    items
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    fn vertex_groups(&mut self, group: CvGroup) -> Result<Vec<(Group, Vec<Pixel>)>, String> {
        let nets = self.cv_nets()?;
        let wants_edit_points = group == CvGroup::EditPoint;
        let nets = nets
            .iter()
            .filter(|net| net.is_edit_points() == wants_edit_points);
        let groups = nets.flat_map(|net| groups_of(net, group));
        let shown = groups.filter_map(|group| {
            let corners = group.corners.iter().map(|at| self.view_pixel(*at));
            let corners = corners.collect::<Option<Vec<_>>>()?;
            Some((group, corners))
        });
        Ok(shown.collect())
    }

    pub(super) fn vertices_at(&mut self, group: CvGroup, at: Pixel) -> Result<Vec<String>, String> {
        if let Some(hit) = self.nearest_group(group, at)? {
            return Ok(without_repeats(hit.items));
        }
        match group {
            CvGroup::Segment => {
                let edge = self.subdivision_edge_at(at)?;
                Ok(edge.map(|(_, item)| item).into_iter().collect())
            }
            CvGroup::Face => self.subdivision_face_at(at),
            CvGroup::One | CvGroup::EditPoint | CvGroup::Row => Ok(Vec::new()),
        }
    }

    /// Of two groups behind each other, the user sees the one in front.
    fn nearest_group(&mut self, group: CvGroup, at: Pixel) -> Result<Option<Group>, String> {
        let eye = self.current_camera.eye;
        let gaps = self
            .vertex_groups(group)?
            .into_iter()
            .map(|(group, corners)| {
                let depth = group.corners.iter().map(|corner| distance(*corner, eye));
                let nearest = depth.fold(f64::INFINITY, f64::min);
                ([gap_to(at, &corners), nearest], group)
            });
        let nearest =
            gaps.min_by(|(a, _), (b, _)| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        let hit = nearest.filter(|(gap, _)| gap[0] <= PICK_RADIUS_PIXELS);
        Ok(hit.map(|(_, group)| group))
    }

    pub(super) fn vertices_in(
        &mut self,
        group: CvGroup,
        is_taken: impl Fn(&[[Pixel; 2]]) -> bool,
    ) -> Result<Vec<String>, String> {
        let groups = self.vertex_groups(group)?.into_iter();
        let hit = groups.filter(|(_, corners)| is_taken(&border(corners)));
        Ok(without_repeats(
            hit.flat_map(|(group, _)| group.items).collect(),
        ))
    }

    /// The nearest edge of a visible subdivision body at the pixel, with its body.
    fn subdivision_edge_at(&mut self, at: Pixel) -> Result<Option<(BodyInfo, String)>, String> {
        let bodies = self.bodies_of(BodyKind::Subdivision)?;
        let mut nearest: Option<(f64, BodyInfo, String)> = None;
        for body in bodies {
            for key in body.edge_keys.clone().unwrap_or_default() {
                let item = format!("{EDGE}{key}");
                let gap = self.gap_to_item(&item, at)?;
                if nearest.as_ref().is_none_or(|(known, _, _)| gap < *known) {
                    nearest = Some((gap, body.clone(), item));
                }
            }
        }
        let hit = nearest.filter(|(gap, _, _)| *gap <= PICK_RADIUS_PIXELS);
        Ok(hit.map(|(_, body, item)| (body, item)))
    }

    fn gap_to_item(&mut self, item: &str, at: Pixel) -> Result<f64, String> {
        let outline = self.outline_of(item)?;
        let gaps = outline.iter().filter_map(|[from, to]| {
            let [from, to] = [*from, *to].map(|end| self.view_pixel(end));
            Some(gap_to_line(at, [from?, to?]))
        });
        Ok(gaps.fold(f64::INFINITY, f64::min))
    }

    fn subdivision_face_at(&mut self, at: Pixel) -> Result<Vec<String>, String> {
        let hit = self.subdivision_hit(at)?;
        Ok(hit
            .map(|(_, face)| format!("{FACE}{face}"))
            .into_iter()
            .collect())
    }

    /// The first face at the pixel, when it belongs to a subdivision body.
    fn subdivision_hit(&mut self, at: Pixel) -> Result<Option<(BodyInfo, String)>, String> {
        let Some(hit) = self.pick_surface_at(at)? else {
            return Ok(None);
        };
        let bodies = self.bodies_of(BodyKind::Subdivision)?.into_iter();
        let own = bodies.into_iter().find(|body| body.key == hit.body_key);
        Ok(own.map(|body| (body, hit.face_key)))
    }

    /// The loop goes over the side of the clicked face that is nearest to the click.
    pub(super) fn face_loop_at(&mut self, at: Pixel) -> Result<Vec<String>, String> {
        let Some((body, face)) = self.subdivision_hit(at)? else {
            return Ok(Vec::new());
        };
        let boundary = self.boundary_of(&body)?;
        let mut nearest = (f64::INFINITY, None);
        for side in boundary.faces.get(&face).into_iter().flatten() {
            let gap = self.gap_to_item(&format!("{EDGE}{side}"), at)?;
            if gap < nearest.0 {
                nearest = (gap, Some(side));
            }
        }
        let side = nearest.1.ok_or(NO_LOOP)?;
        let faces = boundary.face_loop(&face, side).into_iter();
        Ok(faces.map(|key| format!("{FACE}{key}")).collect())
    }

    pub(super) fn edge_loop_at(&mut self, at: Pixel) -> Result<Vec<String>, String> {
        match self.subdivision_edge_at(at)? {
            Some((body, edge)) => self.edge_loop_of(&body, &edge),
            None => Ok(Vec::new()),
        }
    }

    fn edge_loop_of(&mut self, body: &BodyInfo, edge: &str) -> Result<Vec<String>, String> {
        let boundary = self.boundary_of(body)?;
        let edges = boundary
            .edge_loop(edge.trim_start_matches(EDGE))
            .into_iter();
        Ok(edges.map(|key| format!("{EDGE}{key}")).collect())
    }

    /// Replace each picked edge of a subdivision body by its loop.
    pub(super) fn extend_picked_edges(&mut self) -> Result<(), String> {
        let picked = self.selected_model_items().to_vec();
        let mut found = Vec::new();
        for body in self.bodies_of(BodyKind::Subdivision)? {
            let keys = body.edge_keys.clone().unwrap_or_default();
            let own = picked.iter().filter(|item| {
                let key = item.strip_prefix(EDGE);
                key.is_some_and(|key| keys.iter().any(|own| own == key))
            });
            for edge in own {
                found.extend(self.edge_loop_of(&body, edge)?);
            }
        }
        if found.is_empty() {
            return Err(NO_LOOP.into());
        }
        self.show_picked(without_repeats(found));
        Ok(())
    }

    /// Which edges each face of the body has, and which vertices each edge has.
    fn boundary_of(&mut self, body: &BodyInfo) -> Result<Boundary, String> {
        let mut boundary = Boundary::default();
        for face in body.face_keys.iter().flatten() {
            let item = [format!("{FACE}{face}")];
            let edges = self.workspace.edge_group(&item, "Loop", [0.0; 3]);
            let edges = edges.map_err(|cause| cause.to_string())?.into_iter();
            let keys = edges.map(|edge| edge.trim_start_matches(EDGE).to_owned());
            boundary.faces.insert(face.clone(), keys.collect());
        }
        let mut vertices = Vec::new();
        for edge in body.edge_keys.iter().flatten() {
            let outline = self.outline_of(&format!("{EDGE}{edge}"))?;
            let (Some(first), Some(last)) = (outline.first(), outline.last()) else {
                continue;
            };
            let ends = [first[0], last[1]].map(|at| vertex_number(&mut vertices, at));
            boundary.ends.insert(edge.clone(), ends);
        }
        Ok(boundary)
    }
}

/// The number of the vertex at `at`; a new place gets the next number.
fn vertex_number(vertices: &mut Vec<Place>, at: Place) -> usize {
    let is_same = |known: &Place| (0..3).all(|i| (known[i] - at[i]).abs() <= SAME_VERTEX_CM);
    vertices.iter().position(is_same).unwrap_or_else(|| {
        vertices.push(at);
        vertices.len() - 1
    })
}
