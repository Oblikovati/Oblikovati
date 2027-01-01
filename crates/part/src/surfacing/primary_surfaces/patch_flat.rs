// SPDX-License-Identifier: GPL-2.0-only
//! The plane of a NURBS patch that is flat.
use super::NurbsSurfacePatch;
use crate::{
    tolerances::{PLANARITY_SEW_TOL, SINGULARITY_TOL},
    vec3,
};

type Vec3 = [f64; 3];

/// The plane of a flat patch. The directions are unit vectors.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FlatFrame {
    pub(crate) origin: Vec3,
    /// The direction of U at the origin.
    pub(crate) along: Vec3,
    pub(crate) normal: Vec3,
}

impl NurbsSurfacePatch {
    /// The plane that has all control points, thus also the complete patch; `None` for a patch
    /// that is not flat.
    ///
    /// # Example
    /// `let normal = patch.flat_frame().map(|frame| frame.normal);`
    pub(crate) fn flat_frame(&self) -> Option<FlatFrame> {
        let ((u0, u1), (v0, v1)) = (self.u_domain(), self.v_domain());
        let origin = self.eval(u0, v0);
        let sides = [self.eval(u1, v0), self.eval(u0, v1)];
        let [along, across] = sides.map(|at| vec3::sub(at, origin));
        let normal = vec3::normalize(vec3::cross(along, across), SINGULARITY_TOL)?;
        let along = vec3::normalize(along, SINGULARITY_TOL)?;
        let height = |pole: &Vec3| vec3::dot(vec3::sub(*pole, origin), normal).abs();
        let mut poles = self.cv_grid.iter().flatten();
        poles
            .all(|pole| height(pole) <= PLANARITY_SEW_TOL)
            .then_some(FlatFrame {
                origin,
                along,
                normal,
            })
    }
}
