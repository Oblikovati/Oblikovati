// SPDX-License-Identifier: GPL-2.0-only
//! Symmetry planes, surface boundary edges, and B-Rep mirroring (#4249).

use super::{
    ObjectPivot,
    transform::{SurfacingTransform, transform_brep_body},
};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::vec3;
use serde::{Deserialize, Serialize};

const PLANE_EPS: f64 = 1e-9;

/// Plane used to mirror B-Rep bodies and surfaces across a symmetry axis.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymmetryPlane {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl SymmetryPlane {
    /// Create a validated symmetry plane with unit normal.
    pub fn new(origin: [f64; 3], normal: [f64; 3]) -> Result<Self, String> {
        if !origin.iter().all(|c| c.is_finite()) || !normal.iter().all(|c| c.is_finite()) {
            return Err("symmetry plane origin and normal must be finite".into());
        }
        let unit = vec3::normalize(normal, PLANE_EPS)
            .ok_or_else(|| "symmetry plane normal must be non-zero".to_string())?;
        Ok(Self {
            origin,
            normal: unit,
            name: None,
        })
    }

    /// The distance of `at` from the plane, positive on the side of the normal.
    pub(crate) fn height(&self, at: [f64; 3]) -> f64 {
        vec3::dot(vec3::sub(at, self.origin), self.normal)
    }

    /// Convert this plane into a `SurfacingTransform::MirrorPlane`.
    pub fn to_transform(&self) -> SurfacingTransform {
        SurfacingTransform::MirrorPlane {
            origin: self.origin,
            normal: self.normal,
        }
    }
}

/// Natural parametric boundary edge of a NURBS surface patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceBoundaryEdge {
    UMin,
    UMax,
    VMin,
    VMax,
}

/// Evaluate the mirrored `BrepBodyModel` across `plane`, reversing surface U-parameterization so normals stay valid.
/// Example: `mirror_brep_body_across_plane(&body, &SymmetryPlane::new([0.;3], [0.,1.,0.])?)?`.
pub fn mirror_brep_body_across_plane(
    body: &BrepBodyModel,
    plane: &SymmetryPlane,
) -> Result<BrepBodyModel, String> {
    let validated = SymmetryPlane::new(plane.origin, plane.normal)?;
    transform_brep_body(body, &ObjectPivot::default(), validated.to_transform())
}
