// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Rectangular Pattern panel.
use super::options;
use crate::{
    feature::rectangular_pattern::RectangularDistribution,
    features::{
        panel_input::{PanelInput, PanelRequest, along},
        pattern_args::HOST_OPTIONS,
        spec::FieldBlueprint,
        wire_helpers::wire_err,
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

const fn reverse_box(id: &'static str, label: &'static str) -> FieldBlueprint {
    FieldBlueprint::Toggle {
        id,
        label,
        default_checked: false,
    }
}

pub(super) const REVERSE_1: FieldBlueprint = reverse_box("reverse1", "Reverse Direction 1");
pub(super) const REVERSE_2: FieldBlueprint = reverse_box("reverse2", "Reverse Direction 2");

/// The step between two occurrences, against the direction when its box is on.
fn step(
    input: &mut PanelInput<'_>,
    direction: [f64; 3],
    [count, spacing, reverse]: [&'static str; 3],
) -> Result<[f64; 3], DomainError> {
    let length = input.length_cm(spacing)?;
    if length.abs() < GEOMETRIC_COINCIDENCE_TOL && input.count(count)? > 1 {
        let subject = format!("Edit rectangular pattern failed: {spacing} {length} cm");
        return Err(wire_err(subject, "a distance between the occurrences"));
    }
    let is_reversed = input.toggle(reverse)?;
    Ok(along(direction, if is_reversed { -length } else { length }))
}

fn grid_steps(input: &mut PanelInput<'_>) -> Result<([f64; 3], [f64; 3]), DomainError> {
    let first = input.axis_or("direction1", "origin/axis/x")?.direction;
    let second = input.axis_or("direction2", "origin/axis/y")?.direction;
    let step_x = step(input, first, ["count1", "spacing1", "reverse1"])?;
    let step_y = step(input, second, ["count2", "spacing2", "reverse2"])?;
    Ok((step_x, step_y))
}

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (mut options, mid_plane) = options::from_panel(input)?;
    // The contract has one distribution for both directions.
    let is_fitted = options.distribution == [RectangularDistribution::Distance; 2];
    if is_fitted {
        options.distribution = Default::default();
    }
    let (step_x, step_y) = grid_steps(input)?;
    let args = rect_panel_args(input, (step_x, step_y), mid_plane, is_fitted, options)?;
    Ok(PanelRequest::feature(
        featureargs::KIND_PATTERN_RECTANGULAR,
        args,
    ))
}

fn rect_panel_args(
    input: &mut PanelInput<'_>,
    (step_x, step_y): ([f64; 3], [f64; 3]),
    mid_plane: [bool; 2],
    is_fitted: bool,
    options: crate::feature::rectangular_pattern::RectangularPatternOptions,
) -> Result<serde_json::Value, DomainError> {
    Ok(json!({
        "sourceFeatures": input.source_features("sources")?,
        "countX": input.count("count1")?, "countY": input.count("count2")?,
        "stepX": step_x, "stepY": step_y,
        "midPlaneX": mid_plane[0], "midPlaneY": mid_plane[1],
        "spacingType": if is_fitted { "fitted" } else { "spacing" },
        HOST_OPTIONS: options,
    }))
}
