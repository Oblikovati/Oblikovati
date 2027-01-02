// SPDX-License-Identifier: GPL-2.0-only
//! Exact nearest surface point of a view line, inside its visible parts.
use super::*;
use super::{sight_index::SightIndex, snapshot::PICK_TOLERANCE};
use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::Orientation};
use martensite_tkmath::{geom_abs::SurfaceType, gp::Line3};
use martensite_tktopalgo::int_curves_face::IntCurvesFaceShapeIntersector;

/// One named face point on a line, with the native surface parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedSurfaceHit {
    pub face_key: Vec<u8>,
    pub distance: f64,
    pub point: [f64; 3],
    pub uv: [f64; 2],
    /// The outward unit normal; `None` on a surface singularity such as a cone apex.
    pub normal: Option<[f64; 3]>,
}

impl NamedSolid {
    /// Find the nearest face point with a line parameter inside `span`. Two faces that meet at
    /// the point give the lower key, thus the answer is the same on each run.
    /// Example: `body.surface_hit_on_line(&history, document, [eye, view], [0.0, 100.0])?`.
    pub fn surface_hit_on_line(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        line: [[f64; 3]; 2],
        span: [f64; 2],
    ) -> Result<Option<NamedSurfaceHit>, String> {
        let found = self.counted_surface_hit((history, document), line, span)?;
        Ok(found.0)
    }

    /// [`Self::surface_hit_on_line`] with the number of exact intersections that it took.
    fn counted_surface_hit(
        &self,
        (history, document): (&DocumentEditHistory, DocumentGuid),
        line: [[f64; 3]; 2],
        span: [f64; 2],
    ) -> Result<(Option<NamedSurfaceHit>, usize), String> {
        if let Self::Derived(body) = self {
            return body.surface_hit((history, document), line, span);
        }
        let keys = self.face_reference_keys(history, document)?;
        let faces = keys
            .iter()
            .map(|key| self.native_face(history, document, key));
        let faces = faces.collect::<Result<Vec<_>, _>>()?;
        let index = SightIndex::new(faces.iter().copied().enumerate());
        index.nearest_hit(line, span, |at| Ok((keys[at].as_slice(), faces[at])))
    }

    /// The plane of a face as `[origin, u axis, v axis, outward normal]`; `None` when the face is
    /// not planar. A position `origin + u * axis + v * axis` has the parameters `[u, v]` of a hit.
    /// Example: `body.planar_face_frame(&history, document, &key)?`.
    pub fn planar_face_frame(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<Option<[[f64; 3]; 4]>, String> {
        let text = |c: martensite_tkernel::standard::Failure| c.to_string();
        let face = self.native_face(history, document, key)?;
        let surf = BRepAdaptorSurface::with_face(&topods::face(face).map_err(text)?, false)
            .map_err(text)?;
        if surf.get_type().map_err(text)? != SurfaceType::Plane {
            return Ok(None);
        }
        let plane = surf.plane().map_err(text)?;
        Ok(Some(planar_frame_axes(
            plane.position(),
            outward_sign(face),
        )))
    }
}

impl NamedSurfaceHit {
    /// A total order, thus the sequence of the intersections does not change the answer.
    pub(super) fn is_nearer(&self, than: Option<&Self>) -> bool {
        than.is_none_or(|best| {
            let order = self.distance.total_cmp(&best.distance);
            order.then(self.face_key.cmp(&best.face_key)).is_lt()
        })
    }
}

fn planar_frame_axes(frame: martensite_tkmath::gp::Axis3, sign: f64) -> [[f64; 3]; 4] {
    let [x, y] = [frame.x_direction(), frame.y_direction()].map(|a| *a.coordinates());
    let normal: [f64; 3] = std::array::from_fn(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        x[j].mul_add(y[k], -(x[k] * y[j]))
    });
    [
        *frame.location().coordinates(),
        x,
        y,
        normal.map(|p| sign * p),
    ]
}

pub(super) fn outward_sign(face: &Shape) -> f64 {
    if face.orientation() == Orientation::Reversed {
        -1.0
    } else {
        1.0
    }
}

pub(super) fn face_hit(
    face: &Shape,
    line: &Line3,
    [enter, leave]: [f64; 2],
    key: &[u8],
) -> Result<Option<NamedSurfaceHit>, String> {
    let text = |c: martensite_tkernel::standard::Failure| c.to_string();
    let mut hits = IntCurvesFaceShapeIntersector::new();
    hits.load(face, PICK_TOLERANCE).map_err(text)?;
    hits.perform_nearest(line, enter, leave.min(f64::MAX / 2.0))
        .map_err(text)?;
    if hits.nb_pnt() == 0 {
        return Ok(None);
    }
    let uv = [
        hits.u_parameter(1).map_err(text)?,
        hits.v_parameter(1).map_err(text)?,
    ];
    build_surface_hit(face, key, hits.w_parameter(1).map_err(text)?, uv).map(Some)
}

fn build_surface_hit(
    face: &Shape,
    key: &[u8],
    distance: f64,
    [u, v]: [f64; 2],
) -> Result<NamedSurfaceHit, String> {
    let text = |c: martensite_tkernel::standard::Failure| c.to_string();
    let surf =
        BRepAdaptorSurface::with_face(&topods::face(face).map_err(text)?, true).map_err(text)?;
    let frame = surf.d1(u, v).map_err(text)?;
    let normal = unit_outward_normal(face, frame.d1u.crossed(frame.d1v));
    Ok(NamedSurfaceHit {
        face_key: key.to_vec(),
        distance,
        point: [frame.point.x(), frame.point.y(), frame.point.z()],
        uv: [u, v],
        normal,
    })
}

fn unit_outward_normal(face: &Shape, normal: martensite_tkmath::gp::Vector3) -> Option<[f64; 3]> {
    let (sign, len) = (outward_sign(face), normal.magnitude());
    (len > crate::tolerances::SINGULARITY_TOL)
        .then(|| [normal.x(), normal.y(), normal.z()].map(|c| sign * c / len))
}

#[cfg(test)]
#[path = "surface_pick_count_tests.rs"]
mod count_tests;
