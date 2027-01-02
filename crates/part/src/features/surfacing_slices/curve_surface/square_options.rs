// SPDX-License-Identifier: GPL-2.0-only
//! The options of the square surface: the continuity of each boundary, and the blend between the
//! opposite boundaries (#4405).
use super::{
    super::{
        curve_input::CurveInputs,
        panel_parts::{choice, number, quantity, shown_choice, toggle},
        source_args::SourceArgs,
    },
    panel::curve,
    rail_add::side_constraint,
};
use crate::{
    feature::surfacing_feature::{
        SquareBoundaryCurveSegment, SquareBoundaryOptions, SurfacingGeometryRef,
    },
    features::{panel_input::PanelInput, spec::prelude::*},
    surfacing::{
        ContinuityOrder,
        primary_surfaces::{SquareBlendType, SquareFill},
        symmetry::SurfaceBoundaryEdge,
    },
};
use ContinuityOrder::{FreeBoundary, G0Position, ImpliedCurvature, ImpliedTangent};
use serde_json::{Value, json};

/// The arguments of one boundary. Boundaries 1 and 3 are opposite, and 2 and 4 also.
struct Boundary {
    curve: &'static str,
    continuity: &'static str,
    angle: &'static str,
    rebuild: &'static str,
    side: SurfaceBoundaryEdge,
}

/// In the order of the curves of the operation, which is not the order in the panel.
const BOUNDARIES: [Boundary; 4] = [
    Boundary {
        curve: "c0",
        continuity: "c0Continuity",
        angle: "c0TangentAngle",
        rebuild: "c0Rebuild",
        side: SurfaceBoundaryEdge::VMin,
    },
    Boundary {
        curve: "c1",
        continuity: "c1Continuity",
        angle: "c1TangentAngle",
        rebuild: "c1Rebuild",
        side: SurfaceBoundaryEdge::VMax,
    },
    Boundary {
        curve: "d0",
        continuity: "d0Continuity",
        angle: "d0TangentAngle",
        rebuild: "d0Rebuild",
        side: SurfaceBoundaryEdge::UMin,
    },
    Boundary {
        curve: "d1",
        continuity: "d1Continuity",
        angle: "d1TangentAngle",
        rebuild: "d1Rebuild",
        side: SurfaceBoundaryEdge::UMax,
    },
];

type Names = [(&'static str, &'static str)];
const G1: &str = "G1 Tangent";
const ORDERS: &Names = &[
    ("Free Boundary", "free"),
    ("G0 Position", "g0"),
    (G1, "g1"),
    ("G2 Curvature", "g2"),
    ("Implied Tangent", "impliedTangent"),
    ("Implied Curvature", "impliedCurvature"),
];
/// In the order of [`ORDERS`].
const ORDER_VALUES: [ContinuityOrder; 6] = [
    ContinuityOrder::FreeBoundary,
    ContinuityOrder::G0Position,
    ContinuityOrder::G1Tangent,
    ContinuityOrder::G2Curvature,
    ContinuityOrder::ImpliedTangent,
    ContinuityOrder::ImpliedCurvature,
];
const BLEND: &str = "blendType";
const CUBIC: &str = "Cubic";
const BLENDS: &Names = &[("Linear", "linear"), (CUBIC, "cubic")];
const WEIGHTS: [&str; 2] = ["blend13", "blend24"];
const INFLUENCES: [&str; 2] = ["influence13", "influence24"];
const MIDPOINT: &str = "insertAtMidpoint";

pub(super) const TEXT_ARGS: &[&str] = &[
    "crown",
    BOUNDARIES[0].continuity,
    BOUNDARIES[1].continuity,
    BOUNDARIES[2].continuity,
    BOUNDARIES[3].continuity,
    BOUNDARIES[0].angle,
    BOUNDARIES[1].angle,
    BOUNDARIES[2].angle,
    BOUNDARIES[3].angle,
    BLEND,
];
pub(super) const NUMBER_ARGS: &[&str] = &[WEIGHTS[0], WEIGHTS[1], INFLUENCES[0], INFLUENCES[1]];
pub(super) const SWITCH_ARGS: &[&str] = &[
    BOUNDARIES[0].rebuild,
    BOUNDARIES[1].rebuild,
    BOUNDARIES[2].rebuild,
    BOUNDARIES[3].rebuild,
    MIDPOINT,
];

const fn order_row(at: usize, label: &'static str) -> FieldBlueprint {
    let names = &[
        "Free Boundary",
        "G0 Position",
        G1,
        "G2 Curvature",
        "Implied Tangent",
        "Implied Curvature",
    ];
    choice(BOUNDARIES[at].continuity, label, names, "Free Boundary")
}

const fn angle_row(at: usize, label: &'static str) -> FieldBlueprint {
    quantity(BOUNDARIES[at].angle, label, Dimension::Angle, "0 deg")
}

const fn rebuild_row(at: usize, label: &'static str) -> FieldBlueprint {
    toggle(BOUNDARIES[at].rebuild, label, false)
}

const fn factor(id: &'static str, label: &'static str, default: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Unitless, default)
}

/// The boundaries go around the surface.
pub(super) const ROWS: &[FieldBlueprint] = &[
    curve(BOUNDARIES[0].curve, "Boundary 1"),
    curve(BOUNDARIES[2].curve, "Boundary 2"),
    curve(BOUNDARIES[1].curve, "Boundary 3"),
    curve(BOUNDARIES[3].curve, "Boundary 4"),
    order_row(0, "Boundary 1 Continuity"),
    angle_row(0, "Boundary 1 Tangent Angle"),
    rebuild_row(0, "Boundary 1 Rebuild"),
    order_row(2, "Boundary 2 Continuity"),
    angle_row(2, "Boundary 2 Tangent Angle"),
    rebuild_row(2, "Boundary 2 Rebuild"),
    order_row(1, "Boundary 3 Continuity"),
    angle_row(1, "Boundary 3 Tangent Angle"),
    rebuild_row(1, "Boundary 3 Rebuild"),
    order_row(3, "Boundary 4 Continuity"),
    angle_row(3, "Boundary 4 Tangent Angle"),
    rebuild_row(3, "Boundary 4 Rebuild"),
    choice(BLEND, "Blend Type", &["Linear", CUBIC], "Linear"),
    factor(WEIGHTS[0], "1-3 Boundary Blend", "0.5"),
    factor(WEIGHTS[1], "2-4 Boundary Blend", "0.5"),
    factor(INFLUENCES[0], "1-3 Influence Factor", "1"),
    factor(INFLUENCES[1], "2-4 Influence Factor", "1"),
    toggle(MIDPOINT, "Insert at Midpoint", true),
    super::panel::CROWN,
];

/// True when the panel shows `field`: an angle needs a tangent boundary, and a factor a cubic blend.
pub(crate) fn square_shows(field: &str, values: &InitialPanelValues) -> bool {
    let is_chosen = |id: &str, label| values.get(id) == Some(&choice_value(label));
    let angle = BOUNDARIES.iter().find(|it| it.angle == field);
    match angle {
        Some(boundary) => is_chosen(boundary.continuity, G1),
        None if INFLUENCES.contains(&field) => is_chosen(BLEND, CUBIC),
        None => true,
    }
}

pub(super) fn add_fill(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    for boundary in &BOUNDARIES {
        add_boundary(input, args, boundary)?;
    }
    args[BLEND] = json!(input.choice_as(BLEND, BLENDS)?);
    args[MIDPOINT] = json!(input.toggle(MIDPOINT)?);
    input.not_applicable(&INFLUENCES);
    let is_cubic = args[BLEND] == BLENDS[1].1;
    let factors = INFLUENCES.into_iter().filter(|_| is_cubic);
    for id in WEIGHTS.into_iter().chain(factors) {
        args[id] = json!(input.number(id)?);
    }
    Ok(())
}

fn add_boundary(
    input: &mut PanelInput<'_>,
    args: &mut Value,
    boundary: &Boundary,
) -> Result<(), DomainError> {
    let order = input.choice_as(boundary.continuity, ORDERS)?;
    args[boundary.continuity] = json!(order);
    args[boundary.rebuild] = json!(input.toggle(boundary.rebuild)?);
    input.not_applicable(&[boundary.angle]);
    if order == ORDERS[2].1 {
        args[boundary.angle] = json!(input.expression(boundary.angle)?);
    }
    Ok(())
}

/// The options that the arguments give; an absent one has the value of a surface without options.
pub(super) fn read_fill(
    source: SourceArgs<'_>,
    doc: &PartDocument,
) -> Result<SquareFill, DomainError> {
    let mut fill = read_blend(source)?;
    for (at, boundary) in BOUNDARIES.iter().enumerate() {
        let angle = source.text(boundary.angle).unwrap_or_default();
        let label = source.label(boundary.angle);
        fill.orders[at] = read_order(source, boundary)?;
        fill.tangent_angles[at] = eval_angle_expr_rad(doc, angle, &label, 0.0)?;
        fill.rebuild[at] = source.args.get(boundary.rebuild) == Some(&Value::Bool(true));
    }
    require_tangent_sides(source, &fill)?;
    let limits = fill.require_limits();
    limits.map_err(|cause| wire_err(source.kind, cause))?;
    Ok(fill)
}

fn read_blend(source: SourceArgs<'_>) -> Result<SquareFill, DomainError> {
    let mut fill = SquareFill {
        keeps_spans: source.args.get(MIDPOINT) == Some(&Value::Bool(false)),
        ..SquareFill::default()
    };
    if source.choice_or_first(BLEND, BLENDS)? == BLENDS[1].1 {
        fill.blend_type = SquareBlendType::Cubic;
    }
    for pair in 0..2 {
        fill.weights[pair] = source.number(WEIGHTS[pair], fill.weights[pair])?;
        fill.influence[pair] = source.number(INFLUENCES[pair], fill.influence[pair])?;
    }
    Ok(fill)
}

fn read_order(source: SourceArgs<'_>, boundary: &Boundary) -> Result<ContinuityOrder, DomainError> {
    let name = source.choice_or_first(boundary.continuity, ORDERS)?;
    let at = ORDERS.iter().position(|(_, own)| *own == name);
    Ok(ORDER_VALUES[at.unwrap_or(0)])
}

fn require_tangent_sides(source: SourceArgs<'_>, fill: &SquareFill) -> Result<(), DomainError> {
    let sides = BOUNDARIES.iter().zip(fill.orders).zip(fill.tangent_angles);
    for ((boundary, order), angle) in sides {
        if angle != 0.0 && order != ContinuityOrder::G1Tangent {
            let expected = format!("{} = g1", boundary.continuity);
            return Err(wire_err(source.label(boundary.angle), expected));
        }
    }
    Ok(())
}

/// The neighbours of the tangent boundaries, and the boundaries on the symmetry plane.
pub(super) fn neighbours(
    curves: &mut CurveInputs<'_>,
    fill: &SquareFill,
    references: &[SurfacingGeometryRef],
) -> Result<SquareBoundaryOptions, DomainError> {
    let mut made = SquareBoundaryOptions::default();
    for (at, (boundary, order)) in BOUNDARIES.iter().zip(fill.orders).enumerate() {
        if matches!(order, ImpliedTangent | ImpliedCurvature) {
            let own = mirrored(boundary, order, references.get(at))?;
            made.side_curve_refs.push(own);
        } else if !matches!(order, FreeBoundary | G0Position) {
            let side = side_constraint(curves, (boundary.curve, order), boundary.side)?;
            made.constraints.push(side);
        }
    }
    Ok(made)
}

fn mirrored(
    boundary: &Boundary,
    order: ContinuityOrder,
    own: Option<&SurfacingGeometryRef>,
) -> Result<SquareBoundaryCurveSegment, DomainError> {
    let expected = "a curve of the part for an implied continuity";
    let own = own.ok_or_else(|| wire_err(boundary.curve, expected))?;
    Ok(SquareBoundaryCurveSegment {
        slave_edge: boundary.side,
        param_range: None,
        source_param_range: None,
        curve_ref: own.clone(),
        implied: Some(order),
        implied_scale: 1.0,
    })
}

pub(super) fn shown(fill: &SquareFill) -> InitialPanelValues {
    let blend = usize::from(fill.blend_type == SquareBlendType::Cubic);
    let mut shown = panel_map([
        (BLEND, shown_choice(BLENDS, BLENDS[blend].1)),
        (WEIGHTS[0], number(fill.weights[0])),
        (WEIGHTS[1], number(fill.weights[1])),
        (INFLUENCES[0], number(fill.influence[0])),
        (INFLUENCES[1], number(fill.influence[1])),
        (MIDPOINT, PanelValue::Toggle(!fill.keeps_spans)),
    ]);
    shown.extend((0..BOUNDARIES.len()).flat_map(|at| shown_boundary(fill, at)));
    shown
}

fn shown_boundary(fill: &SquareFill, at: usize) -> InitialPanelValues {
    let boundary = &BOUNDARIES[at];
    let order = ORDER_VALUES.iter().position(|own| *own == fill.orders[at]);
    let angle = fill.tangent_angles[at].to_degrees();
    panel_map([
        (
            boundary.continuity,
            shown_choice(ORDERS, ORDERS[order.unwrap_or(0)].1),
        ),
        (boundary.angle, expr_val(angle, "deg")),
        (boundary.rebuild, PanelValue::Toggle(fill.rebuild[at])),
    ])
}

#[cfg(test)]
#[path = "square_options_tests.rs"]
mod tests;
