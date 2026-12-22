// SPDX-License-Identifier: GPL-2.0-only
//! Exact nearest surface point of a view line, inside its visible parts.
use super::snapshot::{PICK_TOLERANCE, sight_line};
use super::*;
use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::Orientation};
use martensite_tkmath::gp::Line3;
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
        [point, direction]: [[f64; 3]; 2],
        span: [f64; 2],
    ) -> Result<Option<NamedSurfaceHit>, String> {
        let line = sight_line(point, direction)?;
        let mut best: Option<NamedSurfaceHit> = None;
        for key in self.face_reference_keys(history, document)? {
            let face = self.native_face(history, document, &key)?;
            let Some(hit) = face_hit(face, &line, span, &key)? else {
                continue;
            };
            let order = |b: &NamedSurfaceHit| {
                (hit.distance.total_cmp(&b.distance)).then(hit.face_key.cmp(&b.face_key))
            };
            if best.as_ref().is_none_or(|b| order(b).is_lt()) {
                best = Some(hit);
            }
        }
        Ok(best)
    }
}

fn face_hit(
    face: &Shape,
    line: &Line3,
    [enter, leave]: [f64; 2],
    key: &[u8],
) -> Result<Option<NamedSurfaceHit>, String> {
    let mut hits = IntCurvesFaceShapeIntersector::new();
    let text = |cause: martensite_tkernel::standard::Failure| cause.to_string();
    hits.load(face, PICK_TOLERANCE).map_err(text)?;
    hits.perform_nearest(line, enter, leave.min(f64::MAX / 2.0))
        .map_err(text)?;
    if hits.nb_pnt() == 0 {
        return Ok(None);
    }
    let [u, v] = [
        hits.u_parameter(1).map_err(text)?,
        hits.v_parameter(1).map_err(text)?,
    ];
    let surface = BRepAdaptorSurface::with_face(&topods::face(face).map_err(text)?, true);
    let frame = surface.map_err(text)?.d1(u, v).map_err(text)?;
    let normal = frame.d1u.crossed(frame.d1v);
    let sign = if face.orientation() == Orientation::Reversed {
        -1.0
    } else {
        1.0
    };
    let length = normal.magnitude();
    Ok(Some(NamedSurfaceHit {
        face_key: key.to_vec(),
        distance: hits.w_parameter(1).map_err(text)?,
        point: [frame.point.x(), frame.point.y(), frame.point.z()],
        uv: [u, v],
        normal: (length > crate::tolerances::SINGULARITY_TOL)
            .then(|| [normal.x(), normal.y(), normal.z()].map(|c| sign * c / length)),
    }))
}
