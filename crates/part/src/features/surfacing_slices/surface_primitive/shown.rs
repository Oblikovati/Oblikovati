// SPDX-License-Identifier: GPL-2.0-only
//! The inputs that made a primitive, as the panel and the API name them.
use super::super::panel_parts::operation;
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation as Op},
    vec3,
};

pub(super) struct ShownPrimitive {
    pub(super) name: &'static str,
    pub(super) position: [f64; 3],
    pub(super) axis: Option<[f64; 3]>,
    /// The sizes in the order of [`super::SCALARS`].
    pub(super) sizes: [Option<f64>; 8],
    pub(super) capped: bool,
    pub(super) no_poles: bool,
}

pub(super) fn shown_primitive(def: &PartFeatureDefinition) -> Option<ShownPrimitive> {
    let operation = operation(def)?;
    shown_flat(operation).or_else(|| shown_round(operation))
}

/// The middle of the sides that start at `origin`.
fn middle<const N: usize>(origin: [f64; 3], sides: [([f64; 3], f64); N]) -> [f64; 3] {
    let half = |axis: usize| {
        sides
            .iter()
            .map(move |(side, size)| 0.5 * size * side[axis])
    };
    [0, 1, 2].map(|axis| origin[axis] + half(axis).sum::<f64>())
}

fn shown_flat(operation: &Op) -> Option<ShownPrimitive> {
    let (name, position, axis, [width, depth, height]) = flat_inputs(operation)?;
    Some(ShownPrimitive {
        name,
        position,
        axis,
        sizes: [None, None, width, depth, height, None, None, None],
        capped: false,
        no_poles: false,
    })
}

type Flat = (&'static str, [f64; 3], Option<[f64; 3]>, [Option<f64>; 3]);

fn plane_inputs(origin: [f64; 3], u: [f64; 3], v: [f64; 3], width: f64, depth: f64) -> Flat {
    let center = middle(origin, [(u, width), (v, depth)]);
    let sizes = [Some(width), Some(depth), None];
    ("plane", center, Some(vec3::cross(u, v)), sizes)
}

fn cube_inputs(origin: [f64; 3], sizes: [f64; 3]) -> Flat {
    let center = [0, 1, 2].map(|axis| origin[axis] + 0.5 * sizes[axis]);
    ("cube", center, None, sizes.map(Some))
}

fn flat_inputs(operation: &Op) -> Option<Flat> {
    match *operation {
        Op::PrimitivePlane {
            origin,
            u_axis,
            v_axis,
            width,
            height,
            ..
        } => Some(plane_inputs(origin, u_axis, v_axis, width, height)),
        Op::PrimitiveCube {
            origin,
            size_x,
            size_y,
            size_z,
            ..
        } => Some(cube_inputs(origin, [size_x, size_y, size_z])),
        _ => None,
    }
}

type Round = (
    &'static str,
    [f64; 3],
    Option<[f64; 3]>,
    [Option<f64>; 3],
    Option<f64>,
    Option<u8>,
);

fn shown_round(operation: &Op) -> Option<ShownPrimitive> {
    let (name, position, axis, [radius, second, height], sweep, caps) = round_inputs(operation)?;
    let sweep = Some(sweep.unwrap_or(360.0));
    let sizes = match operation {
        Op::PrimitiveTorus { .. } => [None, None, None, None, None, radius, second, sweep],
        _ => [radius, second, None, None, height, None, None, sweep],
    };
    Some(ShownPrimitive {
        name,
        position,
        axis,
        sizes,
        capped: caps.is_some_and(|count| count > 0),
        no_poles: matches!(operation, Op::PrimitiveSphere { no_poles: true, .. }),
    })
}

fn torus_inputs(operation: &Op) -> Option<Round> {
    let Op::PrimitiveTorus {
        center,
        axis,
        major_radius,
        minor_radius,
        sweep,
        ..
    } = *operation
    else {
        return tapered_inputs(operation);
    };
    let sizes = [Some(major_radius), Some(minor_radius), None];
    Some(("torus", center, Some(axis), sizes, sweep, None))
}

fn round_inputs(operation: &Op) -> Option<Round> {
    let Op::PrimitiveSphere {
        center,
        radius,
        sweep,
        ..
    } = *operation
    else {
        return torus_inputs(operation);
    };
    Some((
        "sphere",
        center,
        None,
        [Some(radius), None, None],
        sweep,
        None,
    ))
}

fn tapered_inputs(operation: &Op) -> Option<Round> {
    let Op::PrimitiveCone {
        origin,
        axis,
        bottom_radius,
        top_radius,
        height,
        sweep,
        caps,
        ..
    } = *operation
    else {
        return cylinder_inputs(operation);
    };
    let sizes = [Some(bottom_radius), Some(top_radius), Some(height)];
    Some(("cone", origin, Some(axis), sizes, sweep, caps))
}

fn cylinder_inputs(operation: &Op) -> Option<Round> {
    let Op::PrimitiveCylinder {
        origin,
        axis,
        radius,
        height,
        sweep,
        caps,
        ..
    } = *operation
    else {
        return None;
    };
    let sizes = [Some(radius), None, Some(height)];
    Some(("cylinder", origin, Some(axis), sizes, sweep, caps))
}
