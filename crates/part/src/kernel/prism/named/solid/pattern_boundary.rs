// SPDX-License-Identifier: GPL-2.0-only
//! Keep only the occurrences of a pattern that are inside its boundary face (#3918, #4432).
use super::{
    feature_pattern::tools::{add3, dot3, face_vertices, sub3},
    *,
};
use crate::{
    feature::{
        extrusion_pattern::{ExtrusionPatternOccurrence, ResolvedPatternBoundary},
        rectangular_pattern::PatternBoundaryInclusion,
    },
    identity::{DerivedReferenceName, ReferenceEnvelope},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use martensite_tkmath::bnd::BoundingBox3;
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;

/// A point that the pattern must keep on the plane of the boundary face can miss it by this.
const CONTACT_CM: f64 = 1.0e-3; // tol:pick

/// The kind number of a face in a reference name.
const FACE: u32 = 1;

/// The box of the boundary face in the axes of its plane, smaller by the offset.
struct BoundaryArea {
    origin: [f64; 3],
    axes: [[f64; 3]; 2],
    normal: [f64; 3],
    ranges: [[f64; 2]; 2],
}

impl BoundaryArea {
    fn contains(&self, point: [f64; 3]) -> bool {
        let from_origin = sub3(point, self.origin);
        let mut sides = self.axes.iter().zip(self.ranges);
        sides.all(|(axis, [low, high])| {
            let at = dot3(from_origin, *axis);
            at >= low - GEOMETRIC_COINCIDENCE_TOL && at <= high + GEOMETRIC_COINCIDENCE_TOL
        })
    }

    fn touches(&self, point: [f64; 3]) -> bool {
        dot3(sub3(point, self.origin), self.normal).abs() <= CONTACT_CM
    }
}

fn occurrence_fits_boundary(
    area: &BoundaryArea,
    points: &[[f64; 3]],
    occ: &ExtrusionPatternOccurrence,
    needs_contact: bool,
) -> bool {
    points.iter().all(|&pt| {
        let moved = occ.motion.moved(pt);
        area.contains(moved) && (!needs_contact || area.touches(moved))
    })
}

impl CertifiedNamedSolidEvaluator<'_> {
    /// The occurrences whose points are inside the boundary. `body` has the boundary face and the
    /// faces of the sources.
    pub(crate) fn occurrences_inside(
        &self,
        body: &NamedSolid,
        sources: &[FeatureId],
        boundary: &ResolvedPatternBoundary,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<ExtrusionPatternOccurrence>, String> {
        let area = self.boundary_area(body, boundary)?;
        let pts = self.tested_points(body, sources, boundary)?;
        let kept = filter_fitting_occurrences(&area, &pts, occurrences, boundary.needs_contact);
        if kept.is_empty() && !occurrences.is_empty() {
            return Err(boundary.failure(&format!(
                "no occurrences satisfy the selected boundary: expected the points {pts:?} inside {:?} after a motion",
                area.ranges
            )));
        }
        Ok(kept)
    }

    fn boundary_area(
        &self,
        body: &NamedSolid,
        boundary: &ResolvedPatternBoundary,
    ) -> Result<BoundaryArea, String> {
        let plane = body.face_plane(self.history, self.document, &boundary.face)?;
        let face = body.native_face(self.history, self.document, &boundary.face)?;
        let corners = face_vertices(face)?;
        if corners.is_empty() {
            return Err(boundary.failure("expected a boundary face with vertices"));
        }
        boundary_area_from_plane(plane, &corners, boundary)
    }
}

fn filter_fitting_occurrences(
    area: &BoundaryArea,
    pts: &[[f64; 3]],
    occurrences: &[ExtrusionPatternOccurrence],
    needs_contact: bool,
) -> Vec<ExtrusionPatternOccurrence> {
    occurrences
        .iter()
        .filter(|occ| occurrence_fits_boundary(area, pts, occ, needs_contact))
        .copied()
        .collect()
}

fn boundary_area_from_plane(
    plane: crate::sketch::SketchPlane,
    corners: &[[f64; 3]],
    b: &ResolvedPatternBoundary,
) -> Result<BoundaryArea, String> {
    let (origin, normal) = (plane.recipe().origin, plane.normal());
    let axes = [plane.recipe().x_axis, plane.recipe().y_axis];
    let ranges = axes.map(|ax| inset_range(range_along(corners, origin, ax), b.offset_cm));
    if ranges.iter().any(|[lo, hi]| lo > hi) {
        return Err(b.failure("boundary offset exceeds boundary face extent"));
    }
    Ok(BoundaryArea {
        origin,
        axes,
        normal,
        ranges,
    })
}

fn inset_range([lo, hi]: [f64; 2], offset: f64) -> [f64; 2] {
    [lo + offset, hi - offset]
}

impl CertifiedNamedSolidEvaluator<'_> {
    fn tested_points(
        &self,
        body: &NamedSolid,
        sources: &[FeatureId],
        boundary: &ResolvedPatternBoundary,
    ) -> Result<Vec<[f64; 3]>, String> {
        let missing = || boundary.failure("Occurrence Base requires a selected point");
        match boundary.inclusion {
            PatternBoundaryInclusion::OccurrenceBase => {
                Ok(vec![boundary.occurrence_base.ok_or_else(missing)?])
            }
            PatternBoundaryInclusion::Centroid => {
                self.source_center(body, sources).map(|at| vec![at])
            }
            PatternBoundaryInclusion::AllInside => self.source_corners(body, sources),
        }
    }

    fn source_center(&self, body: &NamedSolid, sources: &[FeatureId]) -> Result<[f64; 3], String> {
        match body.source_center(self.history, self.document, sources)? {
            Some(center) => Ok(center),
            None => {
                let body_key = body.body_reference_key(self.history, self.document)?;
                body.body_bounds_center(self.history, self.document, body_key)
            }
        }
    }

    /// The corners of the box around the sources; a round source has no vertices at its sides.
    fn source_corners(
        &self,
        body: &NamedSolid,
        sources: &[FeatureId],
    ) -> Result<Vec<[f64; 3]>, String> {
        let failed = |cause: String| format!("pattern sources {sources:?} bounds: {cause}");
        let mut around = BoundingBox3::default();
        for key in body.source_faces(self.history, self.document, sources)? {
            let face = body.native_face(self.history, self.document, &key)?;
            BRepBndLib::add_optimal(face, &mut around, false, false)
                .map_err(|cause| failed(cause.to_string()))?;
        }
        let around = around.get().map_err(|cause| failed(cause.to_string()))?;
        let corner = |at: usize| std::array::from_fn(|i| around[i + 3 * (at >> i & 1)]);
        Ok((0..8).map(corner).collect())
    }
}

impl NamedSolid {
    /// Tell if one of the features made the face with this reference key.
    pub(crate) fn is_face_of(key: &[u8], features: &[FeatureId]) -> bool {
        is_made_by(key, features)
    }

    /// The faces that the sources made and that the body still has.
    fn source_faces(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        sources: &[FeatureId],
    ) -> Result<Vec<Vec<u8>>, String> {
        let mut keys = self.face_reference_keys(history, document)?;
        keys.retain(|key| is_made_by(key, sources));
        Ok(keys)
    }

    /// The middle of the faces of the sources; nothing when this body has none of them.
    pub(crate) fn source_center(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        sources: &[FeatureId],
    ) -> Result<Option<[f64; 3]>, String> {
        let keys = self.source_faces(history, document, sources)?;
        let mut sum = [0.0; 3];
        for key in &keys {
            sum = add3(sum, self.face_bounds_center(history, document, key)?);
        }
        Ok((!keys.is_empty()).then(|| sum.map(|part| part / keys.len() as f64)))
    }
}

/// A source also gives its name to a face of the body that it only cuts or continues. The parents
/// of such a name have a face of another feature.
fn is_made_by(key: &[u8], sources: &[FeatureId]) -> bool {
    let is_own = |key: &[u8]| {
        let name = ReferenceEnvelope::decode(key);
        name.is_ok_and(|name| sources.iter().any(|source| source.0 == name.context))
    };
    let is_other_face = |key: &Vec<u8>| {
        let is_face = ReferenceEnvelope::decode(key).is_ok_and(|name| name.kind == FACE);
        is_face && !is_made_by(key, sources)
    };
    let parents = DerivedReferenceName::decode(key);
    is_own(key) && !parents.is_ok_and(|name| name.parents().iter().any(is_other_face))
}

/// The least and the greatest distance of the points from `origin` along `axis`.
fn range_along(points: &[[f64; 3]], origin: [f64; 3], axis: [f64; 3]) -> [f64; 2] {
    let along = points.iter().map(|at| dot3(sub3(*at, origin), axis));
    along.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], at| {
        [low.min(at), high.max(at)]
    })
}
