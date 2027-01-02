// SPDX-License-Identifier: GPL-2.0-only
//! The axis of a surface of revolution: a fixed line, or a work axis that the surface follows
//! (#4405).
use super::super::{curve_input::CurveInputs, source_args::SourceArgs};
use crate::{
    feature::{FeatureId, surfacing_feature::SurfacingOperation, work_axis::WorkAxisReference},
    features::{
        panel_input::PanelInput,
        panel_values::axis_values,
        spec::{prelude::*, sel_val},
        wire_helpers::{axis_ref, dto::format_axis_ref},
    },
};
use serde_json::{Value, json};

const REFERENCE: &str = "axisRef";
const ORIGIN: &str = "axisOrigin";
const DIRECTION: &str = "axisDirection";

/// A line, and the work axis that gives it.
pub(super) struct RevolveAxis {
    pub(super) origin: [f64; 3],
    pub(super) direction: [f64; 3],
    pub(super) feature: Option<FeatureId>,
}

impl RevolveAxis {
    fn of_part(direction: [f64; 3]) -> Self {
        Self {
            origin: [0.0; 3],
            direction,
            feature: None,
        }
    }
}

/// The axis of the request. An axis of the part does not move, thus it is a fixed line.
pub(super) fn read_axis(curves: &mut CurveInputs<'_>) -> Result<RevolveAxis, DomainError> {
    let source = curves.source();
    let Some(text) = source.text(REFERENCE) else {
        return Ok(RevolveAxis {
            origin: source.vector(ORIGIN)?.unwrap_or_default(),
            direction: source.vector(DIRECTION)?.unwrap_or([0.0, 0.0, 1.0]),
            feature: None,
        });
    };
    refuse_fixed_line(&source, text)?;
    let wrong = |cause| wire_err(format!("{} {text:?}", source.label(REFERENCE)), cause);
    match axis_ref(text).map_err(wrong)? {
        WorkAxisReference::OriginX => Ok(RevolveAxis::of_part([1.0, 0.0, 0.0])),
        WorkAxisReference::OriginY => Ok(RevolveAxis::of_part([0.0, 1.0, 0.0])),
        WorkAxisReference::OriginZ => Ok(RevolveAxis::of_part([0.0, 0.0, 1.0])),
        WorkAxisReference::Feature(feature) => followed(curves, feature, text),
    }
}

/// A request has one source of the axis. A second one is not ignored.
fn refuse_fixed_line(source: &SourceArgs<'_>, text: &str) -> Result<(), DomainError> {
    let is_given = |key: &&&str| !source.args.get(**key).is_none_or(Value::is_null);
    let Some(key) = [ORIGIN, DIRECTION].iter().find(is_given) else {
        return Ok(());
    };
    let subject = format!("{} {}", source.label(key), source.args[*key]);
    let expected = format!("no value together with {REFERENCE} {text:?}");
    Err(wire_err(subject, expected))
}

fn followed(
    curves: &mut CurveInputs<'_>,
    feature: FeatureId,
    text: &str,
) -> Result<RevolveAxis, DomainError> {
    let label = curves.source().label(REFERENCE);
    let line = curves.eval.evaluate(curves.doc)?.datum_axis(feature);
    let line = line.map_err(|cause| {
        wire_err(
            format!("{label} {text:?}"),
            format!("a work axis of the part: {cause}"),
        )
    })?;
    Ok(RevolveAxis {
        origin: line.origin(),
        direction: line.direction(),
        feature: Some(feature),
    })
}

/// Put the selected axis into the request. An axis of the part gives its line, as before, thus
/// `features.edit` can still change the direction alone.
pub(super) fn add_axis(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let item = input.single_pick("axis")?;
    if let Ok(WorkAxisReference::Feature(_)) = axis_ref(&item) {
        args[REFERENCE] = json!(item);
        return Ok(());
    }
    let axis = input.axis("axis")?;
    args[ORIGIN] = json!(axis.origin);
    args[DIRECTION] = json!(axis.direction);
    Ok(())
}

pub(super) fn shown_axis(made: &SurfacingOperation) -> PanelValue {
    match made {
        SurfacingOperation::Revolve {
            axis_feature: Some(axis),
            ..
        } => sel_val(vec![format_axis_ref(WorkAxisReference::Feature(*axis))]),
        SurfacingOperation::Revolve {
            axis_origin,
            axis_dir,
            ..
        } => axis_values(*axis_origin, *axis_dir),
        _ => sel_val(Vec::new()),
    }
}

#[cfg(test)]
#[path = "revolve_axis_tests.rs"]
mod tests;
