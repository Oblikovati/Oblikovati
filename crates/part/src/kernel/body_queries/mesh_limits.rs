// SPDX-License-Identifier: GPL-2.0-only
//! The limits of the distance from a corner of a mesh to a face near a measured corner (#4405).
//!
//! A place of the surface beside a corner limits its distance from above, and the hull of the control
//! points limits it from below. For a flat surface the two limits are the distance itself.

use crate::{
    kernel::body_queries::{
        FaceProjector,
        bezier_pieces::{Piece, face_pieces},
        collect_unique_shapes,
        deviation_range::Deviation,
        evaluate_helpers::eval_d1,
        face_curves::parameters_on_face,
        locator_geometry::{nearest_place, surface_and_range},
    },
    tolerances::{SINGULARITY_TOL, SQUARED_SOLVER_TOL},
    vec3::{dist, dot, normalize, sub},
};
use martensite_tkbrep::{
    brep::BRepBuilder,
    brep_adaptor::BRepAdaptorSurface,
    topods::{Compound, Shape},
};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::ShapeEnum};

type Vec3 = [f64; 3];

/// What the limits need of a face, one time for all corners.
pub(super) struct FaceLimits<'a> {
    pub(super) face: &'a Shape,
    pub(super) places: FaceProjector,
    surface: BRepAdaptorSurface,
    range: [f64; 4],
    /// All borders as one shape.
    border: Compound,
    /// The face is in the hull of these points.
    hull: Vec<Vec3>,
}

/// The limits near one measured corner.
pub(super) struct NearLimits<'a> {
    all: &'a FaceLimits<'a>,
    found: Deviation,
    /// The unit direction from the surface to the corner, and the height of the hull along it.
    away: Option<(Vec3, f64)>,
    tangent: Option<Tangent>,
}

/// The surface at the foot of the measured corner.
struct Tangent {
    at: [f64; 2],
    slopes: [Vec3; 2],
    /// The surface has no border nearer to the foot than this.
    reach: f64,
}

impl<'a> FaceLimits<'a> {
    pub(super) fn new(face: &'a Shape) -> Result<Self, String> {
        let (surface, range) = surface_and_range(face)?;
        let pieces = face_pieces(face)?;
        let hull = pieces.iter().flat_map(Piece::control_points).collect();
        let border = border_of(face)?;
        Ok(Self {
            face,
            places: FaceProjector::new(face)?,
            surface,
            range,
            border,
            hull,
        })
    }

    pub(super) fn near(&self, found: &Deviation) -> NearLimits<'_> {
        let away = normalize(sub(found.at, found.foot), SINGULARITY_TOL).map(|away| {
            let heights = self.hull.iter().map(|point| dot(*point, away));
            (away, heights.fold(f64::NEG_INFINITY, f64::max))
        });
        // Without a tangent plane the other limits stay.
        let tangent = self.tangent_at(found.foot).ok();
        NearLimits {
            all: self,
            found: *found,
            away,
            tangent,
        }
    }

    fn tangent_at(&self, foot: Vec3) -> Result<Tangent, String> {
        let (u, v) = parameters_on_face(self.face, foot)?;
        let (_, along_u, along_v) = eval_d1(&self.surface, u, v)?;
        let border = Shape::from(self.border.clone());
        let reach = dist(nearest_place(&border, foot)?, foot);
        Ok(Tangent {
            at: [u, v],
            slopes: [along_u, along_v],
            reach,
        })
    }
}

impl NearLimits<'_> {
    /// The smallest and the largest distance that the corner at `at` can have. The distance changes not
    /// more than the place.
    pub(super) fn of(&self, at: Vec3) -> [f64; 2] {
        let by_place = self.found.distance - dist(at, self.found.at);
        let by_hull = self
            .away
            .map_or(0.0, |(away, height)| dot(at, away) - height);
        let beside = self.place_beside(at).unwrap_or(self.found.foot);
        [
            by_place.max(by_hull),
            dist(at, beside).min(dist(at, self.found.foot)),
        ]
    }

    /// The place of the face that is as far from the foot as `at` is from the measured corner. It is
    /// inside the borders, because it is nearer to the foot than each border.
    fn place_beside(&self, at: Vec3) -> Option<Vec3> {
        let tangent = self.tangent.as_ref()?;
        let [u, v] = tangent.moved(sub(at, self.found.at))?;
        let [u0, u1, v0, v1] = self.all.range;
        let place = self
            .all
            .surface
            .value(u.clamp(u0, u1), v.clamp(v0, v1))
            .ok()?;
        let place = [place.x(), place.y(), place.z()];
        (dist(place, self.found.foot) < tangent.reach).then_some(place)
    }
}

impl Tangent {
    /// The parameters after a step on the tangent plane.
    fn moved(&self, step: Vec3) -> Option<[f64; 2]> {
        let [along_u, along_v] = self.slopes;
        let (e, f, g) = (
            dot(along_u, along_u),
            dot(along_u, along_v),
            dot(along_v, along_v),
        );
        let (a, b) = (dot(step, along_u), dot(step, along_v));
        let area = e * g - f * f;
        let steps = [(g * a - f * b) / area, (e * b - f * a) / area];
        (area > SQUARED_SOLVER_TOL).then(|| [self.at[0] + steps[0], self.at[1] + steps[1]])
    }
}

fn border_of(face: &Shape) -> Result<Compound, String> {
    let builder = BRepBuilder::default();
    let mut border = Compound::default();
    builder.make_compound(&mut border);
    for edge in collect_unique_shapes(face, ShapeEnum::Edge, ShapeEnum::Shape)? {
        builder
            .add(&mut border, &edge)
            .map_err(|cause| cause.to_string())?;
    }
    Ok(border)
}
