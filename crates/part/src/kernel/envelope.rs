// SPDX-License-Identifier: GPL-2.0-only
//! The box or the cylinder around shapes, for Simplify (#3918, #4433).

use super::prism::named::assembly_projection::transform_shape_mat4;
use crate::feature::simplify::SimplifyEnvelopeType;
use martensite_tkbrep::{
    brep::BRepBuilder,
    topods::{Compound, Shape},
};
use martensite_tkmath::{
    bnd::{BoundingBox3, OrientedBoundingBox},
    gp::{Axis2, Direction3, Point3, Xyz},
};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
};
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
use std::f64::consts::PI;

/// A box of these sizes with its center at the origin, and its place as a matrix of 4 rows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Envelope {
    pub(crate) sizes: [f64; 3],
    pub(crate) placement: [f64; 16],
}

/// The box around `shapes`. Example: `envelope_box(&[&shape], kind)?.sizes`.
pub(crate) fn envelope_box(
    shapes: &[&Shape],
    kind: SimplifyEnvelopeType,
) -> Result<Envelope, String> {
    let group = grouped(shapes)?;
    let around = match kind {
        SimplifyEnvelopeType::OrthogonalBoundingBox => orthogonal(&group)?,
        _ => oriented(&group)?,
    };
    let sizes = around.sizes;
    if sizes.iter().any(|size| !size.is_finite() || *size <= 0.0) {
        return Err(format!(
            "simplify envelope sizes {sizes:?}: expected positive sizes along all axes"
        ));
    }
    Ok(around)
}

/// The solid that replaces `shapes`. Example: `envelope_solid(&[&shape], kind)?`.
pub(crate) fn envelope_solid(
    shapes: &[&Shape],
    kind: SimplifyEnvelopeType,
) -> Result<Shape, String> {
    let around = envelope_box(shapes, kind)?;
    let solid = match kind {
        SimplifyEnvelopeType::OrientedMinimumBoundingCylinder => cylinder(around.sizes)?,
        _ => centered_box(around.sizes)?,
    };
    transform_shape_mat4(&solid, &around.placement)
}

fn grouped(shapes: &[&Shape]) -> Result<Shape, String> {
    if let [one] = shapes {
        return Ok((*one).clone());
    }
    let builder = BRepBuilder::default();
    let mut group = Compound::default();
    builder.make_compound(&mut group);
    for shape in shapes {
        let added = builder.add(&mut group, shape);
        added.map_err(|cause| format!("simplify envelope group: {cause}"))?;
    }
    Ok(Shape::from(group))
}

fn orthogonal(shape: &Shape) -> Result<Envelope, String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false)
        .map_err(|cause| format!("simplify bounds: {cause}"))?;
    let [x0, y0, z0, x1, y1, z1] = bounds
        .get()
        .map_err(|cause| format!("simplify bounds extent: {cause}"))?;
    let center = [0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (z0 + z1)];
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    Ok(Envelope {
        sizes: [x1 - x0, y1 - y0, z1 - z0],
        placement: placement(center, axes),
    })
}

fn oriented(shape: &Shape) -> Result<Envelope, String> {
    let mut around = OrientedBoundingBox::default();
    BRepBndLib::add_obb(shape, &mut around, false, true, false)
        .map_err(|cause| format!("simplify oriented bounds: {cause}"))?;
    let half = [around.x_h_size(), around.y_h_size(), around.z_h_size()];
    let cells = |it: Xyz| [it.x(), it.y(), it.z()];
    let x = cells(around.x_direction());
    let y = cells(around.y_direction());
    // The third axis comes from the others, because a left-handed place would mirror the solid.
    let z = [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ];
    Ok(Envelope {
        sizes: half.map(|half| 2.0 * half),
        placement: placement(cells(around.center()), [x, y, z]),
    })
}

fn placement(center: [f64; 3], axes: [[f64; 3]; 3]) -> [f64; 16] {
    std::array::from_fn(|cell| match (cell / 4, cell % 4) {
        (3, column) => f64::from(u8::from(column == 3)),
        (row, 3) => center[row],
        (row, column) => axes[column][row],
    })
}

fn centered_box(sizes: [f64; 3]) -> Result<Shape, String> {
    let corner = |sign: f64| {
        let [x, y, z] = sizes.map(|size| sign * 0.5 * size);
        Point3::new(x, y, z)
    };
    let mut maker = BRepPrimAPIMakeBox::from_points(corner(-1.0), corner(1.0))
        .map_err(|cause| format!("simplify box envelope: {cause}"))?;
    let solid = maker.solid();
    solid
        .map(Into::into)
        .map_err(|cause| format!("simplify box solid: {cause}"))
}

/// The axis that gives the smallest cylinder around the box.
fn cylinder(sizes: [f64; 3]) -> Result<Shape, String> {
    let radius = |axis: usize| 0.5 * sizes[(axis + 1) % 3].hypot(sizes[(axis + 2) % 3]);
    let volume = |axis: usize| PI * radius(axis).powi(2) * sizes[axis];
    // Z is first, thus equal volumes give an upright cylinder.
    let axis = [2, 0, 1]
        .into_iter()
        .min_by(|a, b| volume(*a).total_cmp(&volume(*b)))
        .unwrap_or(2);
    let unit: [f64; 3] = std::array::from_fn(|i| f64::from(u8::from(i == axis)));
    let [x, y, z] = unit.map(|cell| -0.5 * sizes[axis] * cell);
    let direction = Direction3::new(unit[0], unit[1], unit[2]).map_err(|it| it.to_string())?;
    let axes = Axis2::new(Point3::new(x, y, z), direction).map_err(|it| it.to_string())?;
    let mut maker = BRepPrimAPIMakeCylinder::with_axes(axes, radius(axis), sizes[axis]);
    let solid = maker.solid();
    solid
        .map(Into::into)
        .map_err(|cause| format!("simplify cylinder envelope: {cause}"))
}
