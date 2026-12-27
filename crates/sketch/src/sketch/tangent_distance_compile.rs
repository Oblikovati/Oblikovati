// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PlanarConstraint, Sketch2D, SketchConstraint, SketchEntityId, SketchError,
    TangentDistanceContact, TangentDistanceOptions, TangentLean,
};
use super::{
    compile::{self, DimensionDomain},
    residual::PlanarEquation,
};
use crate::{parameter::ParameterCollection, quantity::Dimension};
use std::f64::consts::PI;
pub(super) fn prepare_distance(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<PlanarEquation, SketchError> {
    let (line, curve, parameter, options, contact) = extract_tangent_distance(constraint)?;
    let target = linear_target(constraint, parameter, parameters, options)?;
    let at_b = sketch.shared_line_contact(line, curve)?;
    if let Some(at_b) = at_b
        && let Some(radius) = driving_radius(sketch, curve, parameters)?
    {
        return pinned_tangent_distance(constraint, target, radius, options, contact, at_b);
    }
    Ok(PlanarEquation::TangentDistance {
        target,
        far_side: options.far_side,
        contact,
        at_b,
    })
}

type TangentDistanceParts = (
    SketchEntityId,
    SketchEntityId,
    u64,
    TangentDistanceOptions,
    TangentDistanceContact,
);

fn extract_tangent_distance(
    constraint: &SketchConstraint,
) -> Result<TangentDistanceParts, SketchError> {
    match constraint.relation {
        PlanarConstraint::TangentDistance {
            line,
            curve,
            parameter,
            options,
            contact,
        } => Ok((line, curve, parameter, options, contact)),
        _ => Err(SketchError::Definition(format!(
            "sketch constraint {:?} relation {:?}: expected a tangent-distance dimension",
            constraint.id, constraint.relation
        ))),
    }
}

fn pinned_tangent_distance(
    constraint: &SketchConstraint,
    target: f64,
    radius: f64,
    options: TangentDistanceOptions,
    contact: TangentDistanceContact,
    at_b: bool,
) -> Result<PlanarEquation, SketchError> {
    let ratio = pinned_ratio(target, radius, options.far_side);
    let target = shared_angle(
        constraint,
        ratio,
        require_retained_lean(constraint, contact)?,
    )?;
    Ok(PlanarEquation::PinnedTangentDistance {
        target,
        at_b,
        side: contact.side,
    })
}

fn pinned_ratio(target: f64, radius: f64, far_side: bool) -> f64 {
    if far_side {
        target / radius - 1.0
    } else {
        1.0 + target / radius
    }
}

fn require_retained_lean(
    constraint: &SketchConstraint,
    contact: TangentDistanceContact,
) -> Result<TangentLean, SketchError> {
    contact.lean.ok_or_else(|| {
        SketchError::Definition(format!(
            "sketch constraint {:?} shared contact {contact:?}: expected a retained lean",
            constraint.id
        ))
    })
}

fn linear_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
    options: TangentDistanceOptions,
) -> Result<f64, SketchError> {
    let value = raw_linear_target(constraint, parameter, parameters, options.far_side)?;
    if options.linear_diameter {
        compile::half_dimension(
            constraint,
            parameter,
            value,
            "a representable half-dimension",
        )
    } else {
        Ok(value)
    }
}

fn raw_linear_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
    far_side: bool,
) -> Result<f64, SketchError> {
    if far_side {
        compile::positive_length_target(constraint, parameter, parameters, "far offset")
    } else {
        near_offset_target(constraint, parameter, parameters)
    }
}

fn near_offset_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, SketchError> {
    let domain = DimensionDomain {
        kind: Dimension::Length,
        minimum: f64::NEG_INFINITY,
        maximum: f64::INFINITY,
        label: "near offset",
        expected: "a healthy finite signed working-unit length",
    };
    compile::dimensional_target(constraint, parameter, parameters, domain)
}

fn driving_radius(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<f64>, SketchError> {
    let mut radii = Vec::new();
    for constraint in &sketch.constraints {
        if let Some(radius) = constraint_curve_radius(constraint, curve, parameters)? {
            radii.push(radius);
        }
    }
    radii.sort_by(f64::total_cmp);
    radii.dedup();
    Ok((radii.len() == 1).then(|| radii[0]))
}

fn constraint_curve_radius(
    constraint: &SketchConstraint,
    curve: SketchEntityId,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<f64>, SketchError> {
    use PlanarConstraint as C;
    match constraint.relation {
        C::Radius {
            curve: o,
            parameter,
        } if o == curve => {
            compile::positive_length_target(constraint, parameter, parameters, "radius").map(Some)
        }
        C::Diameter {
            curve: o,
            parameter,
        } if o == curve => compile::diameter_radius(constraint, parameter, parameters).map(Some),
        _ => Ok(None),
    }
}
fn shared_angle(
    constraint: &SketchConstraint,
    ratio: f64,
    lean: TangentLean,
) -> Result<f64, SketchError> {
    if !(0.0..=1.0).contains(&ratio) {
        return Err(SketchError::Definition(format!(
            "sketch constraint {:?} shared offset/radius ratio {ratio:?}: expected [0, 1] for a line through the defining contact",
            constraint.id
        )));
    }
    // Fixed radius permits a simple angular root without perturbing the contact (#3714).
    let angle = ratio.atan2(((1.0 - ratio) * (1.0 + ratio)).sqrt());
    Ok(if lean == TangentLean::Positive {
        angle
    } else {
        PI - angle
    })
}
