// SPDX-License-Identifier: GPL-2.0-only
//! Clicks on the work planes, work axes, and work points that the window shows (#4308).

use super::{evaluated::EvaluatedPart, item_pick::Sight};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::SketchKernelService;

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// How a view line meets the display rectangle of a plane.
struct PlaneHit {
    reference: String,
    reach: f64,
    on_border: bool,
}

impl EvaluatedPart {
    /// The visible work plane or the planar face at the cursor.
    pub(super) fn plane_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        let face = self.planar_face_item(sight)?;
        self.plane_or(sight, face)
    }

    /// The visible work plane or the face at the cursor. A user could not select a cylinder below
    /// a work plane, because only a planar face was before the plane (#4432).
    pub(super) fn surface_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        let face = self.face_item(sight)?;
        self.plane_or(sight, face)
    }

    /// A point, or the visible work plane that no face covers. A face is not a place, because the
    /// object that the user moves is often below the cursor (#4405).
    pub(super) fn place_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        match self.point_item(sight)? {
            Some(point) => Ok(Some(point)),
            None => self.plane_or(sight, None),
        }
    }

    /// The border of a plane wins over `face`, and `face` wins over the inner area of a plane that
    /// covers it.
    fn plane_or(
        &self,
        sight: &Sight<'_>,
        face: Option<String>,
    ) -> Result<Option<String>, DomainError> {
        let front = self.nearest_pick(sight.part, sight.line, sight.spans)?;
        let front = front.map_or(f64::INFINITY, |pick| pick.hit.distance);
        let datums = self.shown_datums(sight.part);
        let hits = datums.into_iter().filter_map(|shape| meet(sight, shape));
        let seen = hits.filter(|hit| hit.reach <= front + sight.radius(hit.reach));
        let mut seen: Vec<PlaneHit> = seen.collect();
        seen.sort_by(|a, b| a.reach.total_cmp(&b.reach));
        if let Some(index) = seen.iter().position(|hit| hit.on_border) {
            return Ok(Some(seen.swap_remove(index).reference));
        }
        Ok(face.or_else(|| seen.into_iter().next().map(|hit| hit.reference)))
    }

    /// The visible work axis at the cursor. A window draws an axis also in front of a body.
    pub(super) fn axis_item(&self, sight: &Sight<'_>) -> Option<String> {
        let mut nearest: Option<(f64, String)> = None;
        for (reference, shape) in self.shown_datums(sight.part) {
            let [start, end] = shape.as_slice() else {
                continue;
            };
            let (reach, distance) = sight.measure(SketchKernelService::nearest_on_segment(
                sight.line, *start, *end,
            ));
            let closer = nearest.as_ref().is_none_or(|(best, _)| distance < *best);
            if closer && distance <= sight.radius(reach) && sight.shows(reach) {
                nearest = Some((distance, reference));
            }
        }
        nearest.map(|(_, reference)| reference)
    }

    /// The visible work point at the cursor.
    pub(super) fn work_point_item(&self, sight: &Sight<'_>) -> Option<String> {
        let datums = self.shown_datums(sight.part).into_iter();
        let points = datums.filter_map(|(reference, shape)| match shape.as_slice() {
            [at] => Some((sight.measure(*at), reference)),
            _ => None,
        });
        let near = points.filter(|((reach, distance), _)| {
            *distance <= sight.radius(*reach) && sight.shows(*reach)
        });
        let nearest = near.min_by(|(a, _), (b, _)| a.1.total_cmp(&b.1));
        nearest.map(|(_, reference)| reference)
    }
}

fn meet(sight: &Sight<'_>, (reference, shape): (String, Vec<[f64; 3]>)) -> Option<PlaneHit> {
    let &[corner, beside, _, above] = shape.as_slice() else {
        return None;
    };
    let (u, v) = (minus(beside, corner), minus(above, corner));
    let reach = plane_reach(sight, corner, crate::vec3::cross(u, v))?;
    let [origin, direction] = sight.line;
    let at = std::array::from_fn(|i| origin[i] + direction[i] * reach);
    let depth = edge_depth(at, corner, u).min(edge_depth(at, corner, v));
    let radius = sight.radius(reach);
    (depth >= -radius).then_some(PlaneHit {
        reference,
        reach,
        on_border: depth <= radius,
    })
}

fn plane_reach(sight: &Sight<'_>, corner: [f64; 3], normal: [f64; 3]) -> Option<f64> {
    let [origin, direction] = sight.line;
    let reach = dot(minus(corner, origin), normal) / dot(direction, normal);
    // A view along the plane gives a reach that is not a finite number.
    (reach.is_finite() && sight.shows(reach)).then_some(reach)
}

fn edge_depth(at: [f64; 3], corner: [f64; 3], side: [f64; 3]) -> f64 {
    let length = dot(side, side).sqrt();
    let along = dot(minus(at, corner), side) / length;
    along.min(length - along)
}
