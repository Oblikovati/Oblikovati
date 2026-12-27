// SPDX-License-Identifier: GPL-2.0-only
//! Resolution of authored `Freeform` primitives and thicken operations into world-space frames.

use super::{
    FreeformBoxSpec, FreeformCylinderSpec, FreeformPlaneSpec, FreeformPrimitive,
    FreeformQuadballSpec, FreeformSphereSpec, FreeformThickenDirection, FreeformThickenOp,
    FreeformTorusSpec, ResolvedFreeformBox, ResolvedFreeformCylinder, ResolvedFreeformPlane,
    ResolvedFreeformPrimitive, ResolvedFreeformQuadball, ResolvedFreeformSphere,
    ResolvedFreeformThicken, ResolvedFreeformTorus,
};
use crate::feature::{work_axis::WorkAxisReference, work_plane::WorkPlaneReference};
use crate::sketch::SketchPlane;

pub(super) fn resolve_primitives<F>(
    primitives: &[FreeformPrimitive],
    resolve_plane: &mut F,
) -> Result<Vec<ResolvedFreeformPrimitive>, String>
where
    F: FnMut(&WorkPlaneReference) -> Result<SketchPlane, String>,
{
    primitives
        .iter()
        .map(|p| resolve_primitive(p, resolve_plane))
        .collect()
}

pub(super) fn resolve_thickens<G>(
    thickens: &[FreeformThickenOp],
    resolve_axis: &mut G,
) -> Result<Vec<ResolvedFreeformThicken>, String>
where
    G: FnMut(WorkAxisReference) -> Result<[f64; 3], String>,
{
    thickens
        .iter()
        .map(|op| resolve_thicken(op, resolve_axis))
        .collect()
}

pub(super) fn resolve_primitive<F>(
    primitive: &FreeformPrimitive,
    resolve_plane: &mut F,
) -> Result<ResolvedFreeformPrimitive, String>
where
    F: FnMut(&WorkPlaneReference) -> Result<SketchPlane, String>,
{
    Ok(match primitive {
        FreeformPrimitive::Box(s) => resolve_box(s, resolve_plane(&s.plane)?),
        FreeformPrimitive::Sphere(s) => resolve_sphere(s, resolve_plane(&s.plane)?),
        FreeformPrimitive::Quadball(s) => resolve_quadball(s, resolve_plane(&s.plane)?),
        FreeformPrimitive::Plane(s) => resolve_plane_prim(s, resolve_plane(&s.plane)?),
        FreeformPrimitive::Torus(s) => resolve_torus(s, resolve_plane(&s.plane)?),
        FreeformPrimitive::Cylinder(s) => resolve_cylinder(s, resolve_plane(&s.plane)?),
    })
}

pub(super) fn resolve_thicken<G>(
    op: &FreeformThickenOp,
    resolve_axis: &mut G,
) -> Result<ResolvedFreeformThicken, String>
where
    G: FnMut(WorkAxisReference) -> Result<[f64; 3], String>,
{
    let axis_direction = match op.direction {
        FreeformThickenDirection::Normal => None,
        FreeformThickenDirection::Axis(axis_ref) => Some(resolve_axis(axis_ref)?),
    };
    Ok(ResolvedFreeformThicken {
        body_index: op.body_index,
        thicken_type: op.thicken_type,
        thickness_cm: op.thickness_cm,
        axis_direction,
        reverse: op.reverse,
    })
}

fn resolve_box(s: &FreeformBoxSpec, plane: SketchPlane) -> ResolvedFreeformPrimitive {
    ResolvedFreeformPrimitive::Box(ResolvedFreeformBox {
        plane,
        center_cm: s.center_cm,
        length_cm: s.length_cm,
        width_cm: s.width_cm,
        height_cm: s.height_cm,
        length_faces: s.length_faces,
        width_faces: s.width_faces,
        height_faces: s.height_faces,
        direction: s.direction,
        symmetry_length: s.symmetry_length,
        symmetry_width: s.symmetry_width,
        symmetry_height: s.symmetry_height,
    })
}

fn resolve_sphere(s: &FreeformSphereSpec, plane: SketchPlane) -> ResolvedFreeformPrimitive {
    ResolvedFreeformPrimitive::Sphere(ResolvedFreeformSphere {
        plane,
        center_cm: s.center_cm,
        radius_cm: s.radius_cm,
        longitude: s.longitude,
        latitude: s.latitude,
        symmetry_x: s.symmetry_x,
        symmetry_y: s.symmetry_y,
        symmetry_z: s.symmetry_z,
    })
}

fn resolve_quadball(s: &FreeformQuadballSpec, plane: SketchPlane) -> ResolvedFreeformPrimitive {
    ResolvedFreeformPrimitive::Quadball(ResolvedFreeformQuadball {
        plane,
        center_cm: s.center_cm,
        radius_cm: s.radius_cm,
        faces: s.faces,
        symmetry_x: s.symmetry_x,
        symmetry_y: s.symmetry_y,
        symmetry_z: s.symmetry_z,
    })
}

fn resolve_plane_prim(s: &FreeformPlaneSpec, plane: SketchPlane) -> ResolvedFreeformPrimitive {
    ResolvedFreeformPrimitive::Plane(ResolvedFreeformPlane {
        plane,
        center_cm: s.center_cm,
        length_cm: s.length_cm,
        width_cm: s.width_cm,
        length_faces: s.length_faces,
        width_faces: s.width_faces,
        symmetry_length: s.symmetry_length,
        symmetry_width: s.symmetry_width,
    })
}

fn resolve_torus(s: &FreeformTorusSpec, plane: SketchPlane) -> ResolvedFreeformPrimitive {
    ResolvedFreeformPrimitive::Torus(ResolvedFreeformTorus {
        plane,
        center_cm: s.center_cm,
        radius_cm: s.radius_cm,
        ring_cm: s.ring_cm,
        radius_faces: s.radius_faces,
        ring_faces: s.ring_faces,
        symmetry_x: s.symmetry_x,
        symmetry_y: s.symmetry_y,
        symmetry_z: s.symmetry_z,
    })
}

fn resolve_cylinder(s: &FreeformCylinderSpec, plane: SketchPlane) -> ResolvedFreeformPrimitive {
    ResolvedFreeformPrimitive::Cylinder(ResolvedFreeformCylinder {
        plane,
        center_cm: s.center_cm,
        radius_cm: s.radius_cm,
        height_cm: s.height_cm,
        diameter_faces: s.diameter_faces,
        height_faces: s.height_faces,
        direction: s.direction,
        capped: s.capped,
        symmetry_x: s.symmetry_x,
        symmetry_y: s.symmetry_y,
        symmetry_z: s.symmetry_z,
    })
}
