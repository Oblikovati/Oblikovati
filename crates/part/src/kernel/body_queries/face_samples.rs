// SPDX-License-Identifier: GPL-2.0-only
//! The place of a face that is nearest to a point, with the shape of the surface there (#4405).

use super::{
    FaceCurvatureSample,
    differential_helpers::eval_face_curvature_at,
    face_curves::parameters_on_face,
    locator_geometry::{nearest_place, surface_and_range},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::Orientation;

type Vec3 = [f64; 3];

/// A place on a face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FacePlace {
    pub(crate) at: Vec3,
    /// The unit normal on the outer side.
    pub(crate) normal: Vec3,
    /// The largest curvature (1/cm) toward the normal. It is above zero where the outer side is
    /// hollow.
    pub(crate) hollow: f64,
}

impl FacePlace {
    pub(super) fn new(at: Vec3, normal: Vec3, shape: &FaceCurvatureSample) -> Self {
        Self {
            at,
            normal,
            hollow: shape.k1.max(shape.k2),
        }
    }
}

/// The place of `face` inside its borders that is nearest to `at`.
pub(crate) fn face_place_near(face: &Shape, at: Vec3) -> Result<FacePlace, String> {
    face_place_on(face, nearest_place(face, at)?)
}

/// The shape of `face` at the place `at` that is on it.
pub(crate) fn face_place_on(face: &Shape, at: Vec3) -> Result<FacePlace, String> {
    let (u, v) = parameters_on_face(face, at)?;
    let (surface, _) = surface_and_range(face)?;
    let is_turned = face.orientation() == Orientation::Reversed;
    let (_, normal, shape) = eval_face_curvature_at(&surface, is_turned, u, v)?;
    Ok(FacePlace::new(at, normal, &shape))
}
