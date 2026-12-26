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
    pub(super) sizes: [Option<f64>; 6],
    pub(super) capped: bool,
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
        sizes: [None, None, width, depth, height, None],
        capped: false,
    })
}

type Flat = (&'static str, [f64; 3], Option<[f64; 3]>, [Option<f64>; 3]);

fn flat_inputs(operation: &Op) -> Option<Flat> {
    match *operation {
        Op::PrimitivePlane {
            origin,
            u_axis: u,
            v_axis: v,
            width,
            height: depth,
            ..
        } => {
            let center = middle(origin, [(u, width), (v, depth)]);
            let sizes = [Some(width), Some(depth), None];
            Some(("plane", center, Some(vec3::cross(u, v)), sizes))
        }
        Op::PrimitiveCube {
            origin,
            size_x,
            size_y,
            size_z,
            ..
        } => {
            let sizes = [size_x, size_y, size_z];
            let center = [0, 1, 2].map(|axis| origin[axis] + 0.5 * sizes[axis]);
            Some(("cube", center, None, sizes.map(Some)))
        }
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
    Some(ShownPrimitive {
        name,
        position,
        axis,
        sizes: [radius, second, None, None, height, sweep],
        capped: caps.is_some_and(|count| count > 0),
    })
}

fn round_inputs(operation: &Op) -> Option<Round> {
    Some(match *operation {
        Op::PrimitiveSphere {
            center,
            radius,
            sweep,
            ..
        } => (
            "sphere",
            center,
            None,
            [Some(radius), None, None],
            sweep,
            None,
        ),
        Op::PrimitiveTorus {
            center,
            axis,
            major_radius: major,
            minor_radius: minor,
            sweep,
            ..
        } => {
            let sizes = [Some(major), Some(minor), None];
            ("torus", center, Some(axis), sizes, sweep, None)
        }
        _ => return tapered_inputs(operation),
    })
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
