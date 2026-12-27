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
        require_finite_plane(plane)?;
        if is_world_xy(plane) {
            return Ok(Self::Identity);
        }
        let target = build_target_axis(plane, resolution)?;
        Ok(Self::from_target_axis(target))
    }

    fn from_target_axis(target: Axis3) -> Self {
        Self::Rigid {
            x: *target.x_direction().coordinates(),
            y: *target.y_direction().coordinates(),
            z: *target.direction().coordinates(),
            transform: Transform3::displacement(Axis3::default(), target),
        }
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
        place_rigid_prism(solid, lineage, sources, subentities, (*transform, maximum)).map(Some)
    }
}

fn is_world_xy(plane: &ProfilePlane) -> bool {
    plane.origin == [0., 0., 0.]
        && plane.x_direction == [1., 0., 0.]
        && plane.normal == [0., 0., 1.]
}

fn place_rigid_prism(
    solid: &Shape,
    lineage: &[(PrismFaceRole, Shape)],
    sources: &[Shape],
    subentities: &mut PrismSubentityHistory,
    (transform, maximum): (Transform3, f64),
) -> Result<PlacedPrism, EvaluationFailure> {
    let (mut moved, solid) = transform_solid(solid, transform)?;
    let lineage = map_placed_lineage(&mut moved, lineage)?;
    let sources = map_placed_sources(&mut moved, sources)?;
    transform_subentity_points(subentities, transform);
    let achieved =
        crate::kernel::checked_shape::measured_tolerances(&solid, maximum, "extrusion placement")?;
    Ok(PlacedPrism {
        solid,
        lineage,
        sources,
        achieved,
    })
}

fn require_finite_plane(plane: &ProfilePlane) -> Result<(), EvaluationFailure> {
    let ok = |v: [f64; 3]| v.iter().all(|c| c.is_finite());
    if ok(plane.origin) && ok(plane.x_direction) && ok(plane.normal) {
        return Ok(());
    }
    let msg = "profile plane: expected finite origin, x_direction, and normal".into();
    Err(Phase::Placement.refused(Kind::InvalidInput, Entity::Body, msg))
}

fn build_target_axis(
    plane: &ProfilePlane,
    resolution: Resolution,
) -> Result<Axis3, EvaluationFailure> {
    let normal_dir = plane_dir(plane.normal, "profile plane normal")?;
    let x_dir = plane_dir(plane.x_direction, "profile plane x_direction")?;
    require_orthogonal_basis(normal_dir, x_dir, resolution)?;
    let origin = Point3::new(plane.origin[0], plane.origin[1], plane.origin[2]);
    Axis3::new(origin, normal_dir, x_dir).map_err(|c| {
        let msg = "profile plane frame: expected right-handed orthonormal basis".into();
        Phase::Placement.native(Entity::Body, msg, c)
    })
}

fn plane_dir(v: [f64; 3], label: &str) -> Result<Direction3, EvaluationFailure> {
    Direction3::new(v[0], v[1], v[2]).map_err(|c| {
        Phase::Placement.native(
            Entity::Body,
            format!("{label}: expected nonzero direction"),
            c,
        )
    })
}

fn require_orthogonal_basis(
    normal: Direction3,
    x_dir: Direction3,
    res: Resolution,
) -> Result<(), EvaluationFailure> {
    let dot = normal.dot(x_dir).abs();
    let limit = if res.angular.is_finite() && res.angular > 0. {
        res.angular.sin().max(crate::tolerances::SINGULARITY_TOL)
    } else {
        crate::tolerances::DIRECTION_TOL
    };
    if dot <= limit {
        return Ok(());
    }
    let msg =
        format!("profile plane x_direction and normal dot {dot:.3e}: expected orthogonal basis");
    Err(Phase::Placement.refused(Kind::InvalidInput, Entity::Body, msg))
}

fn transform_solid(
    solid: &Shape,
    transform: Transform3,
) -> Result<(BRepBuilderAPITransform, Shape), EvaluationFailure> {
    let mut moved = BRepBuilderAPITransform::with_shape(solid, transform, true, false)
        .map_err(|c| placement_err("extrusion placement: expected rigid transform", c))?;
    let placed = moved
        .shape()
        .map_err(|c| placement_err("extrusion placement: expected placed solid", c))?
        .clone();
    Ok((moved, placed))
}

fn placement_err(msg: &str, cause: martensite_tkernel::standard::Failure) -> EvaluationFailure {
    Phase::Placement.native(Entity::Body, msg.into(), cause)
}

fn map_placed_lineage(
    moved: &mut BRepBuilderAPITransform,
    lineage: &[(PrismFaceRole, Shape)],
) -> Result<Vec<(PrismFaceRole, Shape)>, EvaluationFailure> {
    lineage
        .iter()
        .map(|(role, face)| {
            let mapped = moved.modified_shape(face).map_err(|c| {
                let msg = format!("extrusion placement face {role:?}: expected mapped face");
                Phase::History.native(Entity::Face(*role), msg, c)
            })?;
            Ok((*role, mapped))
        })
        .collect()
}

fn map_placed_sources(
    moved: &mut BRepBuilderAPITransform,
    sources: &[Shape],
) -> Result<Vec<Shape>, EvaluationFailure> {
    sources
        .iter()
        .enumerate()
        .map(|(i, shape)| {
            moved.modified_shape(shape).map_err(|c| {
                let msg = format!("extrusion placement subentity {i}: expected mapped shape");
                Phase::History.native(Entity::Body, msg, c)
            })
        })
        .collect()
}

fn transform_subentity_points(subentities: &mut PrismSubentityHistory, transform: Transform3) {
    for record in subentities
        .edges
        .iter_mut()
        .chain(&mut subentities.vertices)
    {
        let [px, py, pz] = record.point;
        let mapped = Point3::new(px, py, pz).transformed(transform);
        record.point = [mapped.x(), mapped.y(), mapped.z()];
    }
}

use crate::vec3::dot as dot3;
