// SPDX-License-Identifier: GPL-2.0-only
//! Canonical XY certification and rigid 3D placement for certified sketch prisms.
use super::*;
use martensite_tkbo::profile_extrusion::{ProfilePlane, Resolution, SketchProfile};
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Axis3, Direction3, Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};

/// Rigid placement from canonical XY (`ProfilePlane::world_xy`) onto the authored sketch plane.
pub(super) enum CertifiedPlanePlacement {
    Identity,
    Rigid {
        x: [f64; 3],
        y: [f64; 3],
        z: [f64; 3],
        transform: Transform3,
    },
}

pub(super) struct PlacedPrism {
    pub(super) solid: Shape,
    pub(super) lineage: Vec<(PrismFaceRole, Shape)>,
    pub(super) sources: Vec<Shape>,
    pub(super) achieved: PrismAchievedTolerance,
}

impl CertifiedPlanePlacement {
    pub(super) fn new(
        plane: &ProfilePlane,
        resolution: Resolution,
    ) -> Result<Self, EvaluationFailure> {
        let finite = |v: [f64; 3]| v.iter().all(|c| c.is_finite());
        if !finite(plane.origin) || !finite(plane.x_direction) || !finite(plane.normal) {
            return Err(Phase::Placement.refused(
                Kind::InvalidInput,
                Entity::Body,
                "profile plane: expected finite origin, x_direction, and normal".into(),
            ));
        }
        if plane.origin == [0., 0., 0.]
            && plane.x_direction == [1., 0., 0.]
            && plane.normal == [0., 0., 1.]
        {
            return Ok(Self::Identity);
        }
        let normal_dir = Direction3::new(plane.normal[0], plane.normal[1], plane.normal[2])
            .map_err(|cause| {
                Phase::Placement.native(
                    Entity::Body,
                    "profile plane normal: expected nonzero direction".into(),
                    cause,
                )
            })?;
        let x_dir = Direction3::new(
            plane.x_direction[0],
            plane.x_direction[1],
            plane.x_direction[2],
        )
        .map_err(|cause| {
            Phase::Placement.native(
                Entity::Body,
                "profile plane x_direction: expected nonzero direction".into(),
                cause,
            )
        })?;
        let dot = normal_dir.dot(x_dir).abs();
        let angular_limit = if resolution.angular.is_finite() && resolution.angular > 0. {
            resolution
                .angular
                .sin()
                .max(crate::tolerances::SINGULARITY_TOL)
        } else {
            crate::tolerances::DIRECTION_TOL
        };
        if dot > angular_limit {
            return Err(Phase::Placement.refused(
                Kind::InvalidInput,
                Entity::Body,
                format!(
                    "profile plane x_direction and normal dot {dot:.3e}: expected orthogonal basis"
                ),
            ));
        }
        let origin = Point3::new(plane.origin[0], plane.origin[1], plane.origin[2]);
        let target = Axis3::new(origin, normal_dir, x_dir).map_err(|cause| {
            Phase::Placement.native(
                Entity::Body,
                "profile plane frame: expected right-handed orthonormal basis".into(),
                cause,
            )
        })?;
        let x = *target.x_direction().coordinates();
        let y = *target.y_direction().coordinates();
        let z = *target.direction().coordinates();
        let transform = Transform3::displacement(Axis3::default(), target);
        Ok(Self::Rigid { x, y, z, transform })
    }

    /// Return a canonical XY copy of `profile` when rigid placement is active.
    pub(super) fn canonical_profile(&self, profile: &SketchProfile) -> Option<SketchProfile> {
        match self {
            Self::Identity => None,
            Self::Rigid { .. } => Some(SketchProfile {
                plane: ProfilePlane::world_xy(),
                vertices: profile.vertices.clone(),
                curves: profile.curves.clone(),
            }),
        }
    }

    /// Express a world-space extrusion vector in canonical XY coordinates.
    pub(super) fn to_local_vector(&self, vector: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Identity => vector,
            Self::Rigid { x, y, z, .. } => [dot3(vector, *x), dot3(vector, *y), dot3(vector, *z)],
        }
    }

    /// Rigidly place a canonical XY extrusion solid, its face lineage, and its subentities
    /// onto the authored world plane.
    pub(super) fn apply(
        &self,
        solid: &Shape,
        lineage: &[(PrismFaceRole, Shape)],
        sources: &[Shape],
        subentities: &mut PrismSubentityHistory,
        maximum: f64,
    ) -> Result<Option<PlacedPrism>, EvaluationFailure> {
        let Self::Rigid { transform, .. } = self else {
            return Ok(None);
        };
        let mut moved = BRepBuilderAPITransform::with_shape(solid, *transform, true, false)
            .map_err(|cause| {
                Phase::Placement.native(
                    Entity::Body,
                    "extrusion placement: expected rigid transform".into(),
                    cause,
                )
            })?;
        let placed_solid = moved
            .shape()
            .map_err(|cause| {
                Phase::Placement.native(
                    Entity::Body,
                    "extrusion placement: expected placed solid".into(),
                    cause,
                )
            })?
            .clone();
        let placed_lineage = lineage
            .iter()
            .map(|(role, face)| {
                let mapped = moved.modified_shape(face).map_err(|cause| {
                    Phase::History.native(
                        Entity::Face(*role),
                        format!("extrusion placement face {role:?}: expected mapped face"),
                        cause,
                    )
                })?;
                Ok((*role, mapped))
            })
            .collect::<Result<Vec<_>, EvaluationFailure>>()?;
        let placed_sources = sources
            .iter()
            .enumerate()
            .map(|(index, shape)| {
                moved.modified_shape(shape).map_err(|cause| {
                    Phase::History.native(
                        Entity::Body,
                        format!("extrusion placement subentity {index}: expected mapped shape"),
                        cause,
                    )
                })
            })
            .collect::<Result<Vec<_>, EvaluationFailure>>()?;
        for record in subentities
            .edges
            .iter_mut()
            .chain(&mut subentities.vertices)
        {
            let [px, py, pz] = record.point;
            let mapped = Point3::new(px, py, pz).transformed(*transform);
            record.point = [mapped.x(), mapped.y(), mapped.z()];
        }
        let achieved = crate::kernel::checked_shape::measured_tolerances(
            &placed_solid,
            maximum,
            "extrusion placement",
        )?;
        Ok(Some(PlacedPrism {
            solid: placed_solid,
            lineage: placed_lineage,
            sources: placed_sources,
            achieved,
        }))
    }
}

use crate::vec3::dot as dot3;
