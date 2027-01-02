// SPDX-License-Identifier: GPL-2.0-only
//! Read and show the options of Project Tangent (#4405).
use super::{
    super::{object_copy::three, panel_parts::number, source_args::SourceArgs},
    ENDS,
    tool_fields::{CONTROL, CONTROLS},
};
use crate::{
    features::spec::prelude::*,
    surfacing::curve_tools::reshape::{TangentAlign, TangentProjection},
};

/// Panel text and API name of the direction on the surface.
pub(super) const ALIGNS: [(&str, &str); 3] = [("Normal", "normal"), ("U", "u"), ("V", "v")];
const TANGENT_ALIGNS: [TangentAlign; 3] = [TangentAlign::Normal, TangentAlign::U, TangentAlign::V];
/// Panel text and API name of the part of the curve that changes.
pub(super) const REGIONS: [(&str, &str); 2] = [("Local", "local"), ("Global", "global")];
/// The panel fields of the turns about X, Y and Z.
pub(super) const TURNS: [&str; 3] = ["rotationX", "rotationY", "rotationZ"];
/// The default distance in cm at which an end is on its target: 0.01 mm.
const CONTACT_CM: f64 = 0.001; // tol:contract default

pub(super) fn tangent_projection(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<TangentProjection, DomainError> {
    Ok(TangentProjection {
        at_start: source.is_start("end")?,
        match_position: source.switch("matchPosition", true)?,
        match_tangent: source.switch("matchTangent", true)?,
        match_curvature: source.switch("matchCurvature", false)?,
        align: align(source)?,
        target_uv: target_uv(source)?,
        parameter: source.share_of_range("parameter")?.unwrap_or(0.0),
        tangent_scale: tangent_scale(doc, source)?,
        keep_tangent_length: source.switch("keepTangentLength", false)?,
        rotation: turns(doc, source)?,
        reverse: source.switch("reverse", false)?,
        is_global: is_global(source)?,
        contact_tolerance: source.length_or(doc, "contactTolerance", CONTACT_CM)?,
    })
}

fn turns(doc: &PartDocument, source: SourceArgs<'_>) -> Result<[f64; 3], DomainError> {
    let angle = |text: &str, label: &str| eval_angle_expr_rad(doc, text, label, 0.0);
    three(source, "rotation", 0.0, angle)
}

fn is_global(source: SourceArgs<'_>) -> Result<bool, DomainError> {
    Ok(source.choice_or_first("region", &REGIONS)? == REGIONS[1].1)
}

fn align(source: SourceArgs<'_>) -> Result<TangentAlign, DomainError> {
    let name = source.choice_or_first("tangentAlign", &ALIGNS)?;
    let place = ALIGNS.iter().position(|(_, it)| *it == name);
    Ok(TANGENT_ALIGNS[place.unwrap_or_default()])
}

fn target_uv(source: SourceArgs<'_>) -> Result<Option<[f64; 2]>, DomainError> {
    let given = source.args.get("targetUv").filter(|uv| !uv.is_null());
    given
        .map(|_| source.typed("targetUv", "two surface parameters"))
        .transpose()
}

fn tangent_scale(doc: &PartDocument, source: SourceArgs<'_>) -> Result<f64, DomainError> {
    let Some(text) = source.text("tangentScale") else {
        return Ok(0.0);
    };
    let label = source.label("tangentScale");
    let scale = doc.parameters().evaluate_expression(text);
    let scale = scale.map_err(|cause| wire_err(&label, cause))?.value;
    match scale.is_finite() && scale >= 0.0 {
        true => Ok(scale),
        false => Err(wire_err(
            format!("{label} {text:?}"),
            "0 to keep the length, or a larger factor",
        )),
    }
}

/// The values of the options in the panel.
pub(super) fn shown_tangent(options: &TangentProjection) -> InitialPanelValues {
    let tolerance = expr_val(options.contact_tolerance, "cm");
    let mut shown = panel_map([
        ("parameter", number(options.parameter)),
        ("tangentScale", number(options.tangent_scale)),
        ("contactTolerance", tolerance),
    ]);
    shown.extend(shown_choices(options));
    shown.extend(shown_switches(options));
    let contact = options.target_uv.map(|[u, v]| format!("{u}, {v}"));
    shown.extend(contact.map(|text| ("targetUv".into(), PanelValue::Text(text))));
    let turns = TURNS.into_iter().zip(options.rotation);
    shown.extend(turns.map(|(field, turn)| (field.into(), expr_val(turn.to_degrees(), "deg"))));
    shown
}

fn shown_choices(options: &TangentProjection) -> InitialPanelValues {
    let align = TANGENT_ALIGNS.iter().position(|it| *it == options.align);
    let choices = [
        ("end", ENDS[usize::from(options.at_start)].0),
        ("tangentAlign", ALIGNS[align.unwrap_or_default()].0),
        ("region", REGIONS[usize::from(options.is_global)].0),
        (CONTROL, CONTROLS[usize::from(options.match_curvature)]),
    ];
    panel_map(choices.map(|(field, label)| (field, choice_value(label))))
}

fn shown_switches(options: &TangentProjection) -> InitialPanelValues {
    let switches = [
        ("matchPosition", options.match_position),
        ("matchTangent", options.match_tangent),
        ("keepTangentLength", options.keep_tangent_length),
        ("reverse", options.reverse),
    ];
    panel_map(switches.map(|(field, is_on)| (field, PanelValue::Toggle(is_on))))
}

#[cfg(test)]
#[path = "tangent_args_tests.rs"]
mod tests;
