// SPDX-License-Identifier: GPL-2.0-only
//! How smooth a surface is at the knots inside it (#4405).
//!
//! A knot is the only place inside a spline surface that can have a break. The two spans beside it
//! are exact patches, thus each side has its own derivatives there.

use super::{
    bezier_pieces::face_strips,
    edge_stations::{Spacing, parts_along},
    locator_geometry::nearest_place,
};
use crate::{
    surfacing::{
        primary_surfaces::NurbsSurfacePatch, surface_jet::SurfaceJet,
        surface_joint::JointDifference,
    },
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3::{cross, dist, normalize},
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    topods::{self, Shape},
};
use martensite_tkg3d::adaptor3d::Adaptor3dSurface;
use martensite_tkmath::geom_abs::SurfaceType;

type Vec3 = [f64; 3];

/// A line of constant `u` or `v` at a knot. For each span along it, the patch before and the patch
/// after the knot. `u` of a patch goes across the line, and `v` goes along it.
pub(crate) struct KnotLine(Vec<[NurbsSurfacePatch; 2]>);

/// A place on a knot line.
pub(crate) struct KnotStation {
    pub(crate) at: Vec3,
    pub(crate) gap_cm: f64,
    /// The unit normal before the knot.
    pub(crate) normal: Vec3,
    pub(crate) joint: JointDifference,
}

/// The lines at the knots inside the surface of a face, also outside its borders. A plane, a cylinder,
/// and the other surfaces without knots have none.
pub(crate) fn knot_lines(face: &Shape) -> Result<Vec<KnotLine>, String> {
    if !is_spline(face)? {
        return Ok(Vec::new());
    }
    let strips = face_strips(face)?;
    let spans_u = strips.first().map_or(0, Vec::len);
    let at_u = (1..spans_u).map(|u| {
        let sides = strips.iter().map(|strip| [&strip[u - 1], &strip[u]]);
        KnotLine(
            sides
                .map(|it| it.map(|piece| piece.turned().patch()))
                .collect(),
        )
    });
    let at_v = strips.array_windows().map(|[before, after]| {
        let sides = before.iter().zip(after);
        KnotLine(sides.map(|(a, b)| [a.patch(), b.patch()]).collect())
    });
    Ok(at_u.chain(at_v).collect())
}

fn is_spline(face: &Shape) -> Result<bool, String> {
    let face = topods::face(face).map_err(|cause| cause.to_string())?;
    let surface = BRepAdaptorSurface::with_face(&face, true).map_err(|cause| cause.to_string())?;
    let kind = surface.get_type().map_err(|cause| cause.to_string())?;
    Ok(!matches!(
        kind,
        SurfaceType::Plane
            | SurfaceType::Cylinder
            | SurfaceType::Cone
            | SurfaceType::Sphere
            | SurfaceType::Torus
    ))
}

impl KnotLine {
    /// The places on the line that are inside the borders of `face`. A place without a tangent plane
    /// is not in the list.
    pub(crate) fn stations(
        &self,
        face: &Shape,
        spacing: Spacing,
    ) -> Result<Vec<KnotStation>, String> {
        let mut found = Vec::new();
        for part in parts_along(&|part| Ok(self.place(part)), self.0.len(), spacing)? {
            let at = self.place(part);
            if dist(nearest_place(face, at)?, at) <= CONFUSION_TOL {
                found.extend(self.station(part));
            }
        }
        Ok(found)
    }

    /// The two patches at a part (0 to 1) of the line, and the part of their span.
    fn span(&self, part: f64) -> (&[NurbsSurfacePatch; 2], f64) {
        let along = part * self.0.len() as f64;
        let index = (along as usize).min(self.0.len() - 1);
        (&self.0[index], along - index as f64)
    }

    fn place(&self, part: f64) -> Vec3 {
        let ([before, _], v) = self.span(part);
        before.eval(1.0, v)
    }

    fn station(&self, part: f64) -> Option<KnotStation> {
        let ([before, after], v) = self.span(part);
        let (first, second) = (
            SurfaceJet::of_patch(before, [1.0, v]),
            SurfaceJet::of_patch(after, [0.0, v]),
        );
        let normal = first.normal()?;
        let across = normalize(cross(normal, first.first[1]), SINGULARITY_TOL)?;
        let at = before.eval(1.0, v);
        Some(KnotStation {
            at,
            gap_cm: dist(at, after.eval(0.0, v)),
            normal,
            joint: JointDifference::between(&first, &second, across)?,
        })
    }
}
