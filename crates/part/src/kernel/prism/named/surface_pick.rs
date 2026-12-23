// SPDX-License-Identifier: GPL-2.0-only
//! Exact nearest surface point of a view line, inside its visible parts.
use super::snapshot::{PICK_TOLERANCE, sight_line};
use super::*;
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

    /// The plane of a face as `[origin, u axis, v axis, outward normal]`; `None` when the face is
    /// not planar. A position `origin + u * axis + v * axis` has the parameters `[u, v]` of a hit.
    /// Example: `body.planar_face_frame(&history, document, &key)?`.
    pub fn planar_face_frame(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<Option<[[f64; 3]; 4]>, String> {
        let text = |cause: martensite_tkernel::standard::Failure| cause.to_string();
        let face = self.native_face(history, document, key)?;
        let surface = BRepAdaptorSurface::with_face(&topods::face(face).map_err(text)?, false);
        let surface = surface.map_err(text)?;
        if surface.get_type().map_err(text)? != SurfaceType::Plane {
            return Ok(None);
        }
        let plane = surface.plane().map_err(text)?;
        let frame = plane.position();
        let [x, y] = [frame.x_direction(), frame.y_direction()].map(|axis| *axis.coordinates());
        // A mirrored body can have a left-handed plane, thus the axes give the normal.
        let normal: [f64; 3] = std::array::from_fn(|i| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            x[j].mul_add(y[k], -(x[k] * y[j]))
        });
        let sign = outward_sign(face);
        let outward = normal.map(|part| sign * part);
        Ok(Some([*frame.location().coordinates(), x, y, outward]))
    }
}

fn outward_sign(face: &Shape) -> f64 {
    if face.orientation() == Orientation::Reversed {
        -1.0
    } else {
        1.0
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
    let sign = outward_sign(face);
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
