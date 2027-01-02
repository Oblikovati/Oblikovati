// SPDX-License-Identifier: GPL-2.0-only
//! Clicks that give Subdiv Cut a place on an edge of a cage (#4405).
use super::{BORDER_PIXELS, segment_share};
use crate::runtime::{DesktopRuntime, freeform_commands::cage_edges_list};
use oblikovati_api::wire::FreeformGetCageResult;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::Vec3;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The place on the edge that is nearest to a click: an end or the middle of the edge when the
    /// click is near it, or else the nearest point.
    pub(super) fn cut_point_at(&mut self, pixel: [i32; 2]) -> Result<Option<String>, String> {
        let Some(edge) = self.cage_part_at(SelectorKind::Edge, pixel)? else {
            return Ok(None);
        };
        let Some((id, number)) = feature_and_number(&edge) else {
            return Ok(None);
        };
        let cage = self.query_freeform_cage(id)?;
        let Some((ends, corners)) = edge_ends(&cage, number) else {
            return Ok(None);
        };
        let at = self.pick_surface_at(pixel)?.map(|hit| hit.point);
        Ok(Some(match self.share_at(pixel, at, corners) {
            Share::End(end) => format!("freeform/{id}/vertex/{}", ends[end]),
            Share::Middle => edge,
            Share::Between(share) => format!("{edge}@{share}"),
        }))
    }

    fn share_at(
        &self,
        pixel: [i32; 2],
        on_surface: Option<[f64; 3]>,
        corners: [[f64; 3]; 2],
    ) -> Share {
        let flat = |at: [i32; 2]| [f64::from(at[0]), f64::from(at[1]), 0.0];
        let middle = Vec3::scale(Vec3::add(corners[0], corners[1]), 0.5);
        let shown = [corners[0], middle, corners[1]].map(|at| self.view_pixel(at).map(flat));
        let [Some(start), Some(middle), Some(end)] = shown else {
            return Share::Middle;
        };
        let pixel = flat(pixel);
        // Beside the surface there is no place in the part, only one in the window.
        let in_window = || segment_share(pixel, [start, end]);
        let nearest = on_surface.map_or_else(in_window, |at| segment_share(at, corners));
        snapped(pixel, [start, middle, end], nearest)
    }
}

/// The numbers and the places of the two vertices of an edge.
fn edge_ends(cage: &FreeformGetCageResult, number: usize) -> Option<([i64; 2], [[f64; 3]; 2])> {
    let ends = cage_edges_list(cage).get(number).copied()?;
    let places = cage.vertices.as_deref()?;
    let corner = |end: i64| places.get(usize::try_from(end).ok()?).copied();
    Some((ends, [corner(ends[0])?, corner(ends[1])?]))
}

/// Where a cut point is on its edge.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Share {
    /// At the first or second end.
    End(usize),
    Middle,
    Between(f64),
}

/// An end comes before the middle, because a short edge has both near the click.
fn snapped(pixel: [f64; 3], [start, middle, end]: [[f64; 3]; 3], nearest: f64) -> Share {
    let far = [start, end].map(|at| Vec3::dist(pixel, at));
    let nearer = usize::from(far[1] < far[0]);
    if far[nearer] <= BORDER_PIXELS {
        return Share::End(nearer);
    }
    match Vec3::dist(pixel, middle) <= BORDER_PIXELS {
        true => Share::Middle,
        false => Share::Between(nearest),
    }
}

/// The parts of `freeform/<feature>/edge/<number>`.
fn feature_and_number(edge: &str) -> Option<(u64, usize)> {
    let (id, number) = edge.strip_prefix("freeform/")?.split_once("/edge/")?;
    Some((id.parse().ok()?, number.parse().ok()?))
}

#[cfg(test)]
#[path = "cut_points_tests.rs"]
mod tests;
