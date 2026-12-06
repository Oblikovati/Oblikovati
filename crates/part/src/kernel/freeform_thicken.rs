// SPDX-License-Identifier: GPL-2.0-only
//! Martensite certified B-rep solid builder for Part Freeform Thicken (#3918).
use crate::feature::freeform::{ResolvedFreeformPlane, ResolvedFreeformThicken};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::message::ProgressRange;
use martensite_tkmath::gp::Vector3;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

/// Compute the 3D sweep vector (in cm) for thickening a planar Freeform surface.
/// When an explicit axis is coplanar with the surface (e.g. X Axis on XY Plane),
/// combines the directional shift with a normal offset so the resulting solid
/// retains positive thickness and reverses direction cleanly.
pub(super) fn plane_thicken_vector(
    spec: &ResolvedFreeformPlane,
    op: &ResolvedFreeformThicken,
) -> [f64; 3] {
    let normal = spec.plane.normal();
    let sign = if op.reverse { -1.0 } else { 1.0 };
    let t = op.thickness_cm;
    match op.axis_direction {
        None => [
            normal[0] * t * sign,
            normal[1] * t * sign,
            normal[2] * t * sign,
        ],
        Some(raw) => {
            let len = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
            let dir = if len > crate::tolerances::DIRECTION_TOL {
                [raw[0] / len, raw[1] / len, raw[2] / len]
            } else {
                normal
            };
            let dot = dir[0] * normal[0] + dir[1] * normal[1] + dir[2] * normal[2];
            if dot.abs() > 1.0e-3 {
                [dir[0] * t * sign, dir[1] * t * sign, dir[2] * t * sign]
            } else {
                [
                    (dir[0] + normal[0]) * t * sign,
                    (dir[1] + normal[1]) * t * sign,
                    (dir[2] + normal[2]) * t * sign,
                ]
            }
        }
    }
}

/// Build a certified B-rep solid by thickening a resolved Freeform Plane shell.
pub(super) fn build_thickened_plane_solid(
    spec: &ResolvedFreeformPlane,
    op: &ResolvedFreeformThicken,
) -> Result<Shape, String> {
    let face = super::plane::build_freeform_plane_face(spec, "freeform thicken")?;
    let vec = plane_thicken_vector(spec, op);
    let mut prism = BRepPrimAPIMakePrism::new(
        &face.into_shape(),
        Vector3::new(vec[0], vec[1], vec[2]),
        false,
        true,
    )
    .map_err(|cause| format!("freeform thicken prism init: {cause}"))?;
    prism
        .build(&ProgressRange::default())
        .map_err(|cause| format!("freeform thicken prism build: {cause}"))?;
    if !prism.is_done() {
        return Err("freeform thicken prism: expected completed solid".into());
    }
    let solid = prism
        .shape()
        .map_err(|cause| format!("freeform thicken prism shape: {cause}"))?
        .clone();
    super::validate_freeform_solid(&solid, "freeform thicken")?;
    Ok(solid)
}
