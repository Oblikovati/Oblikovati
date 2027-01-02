// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the space curves as API arguments (#4308).
use super::curve_kept;
use super::curve_options::{self, DEGREE_FIELD, radio, read_degree};
use super::panel_parts::{
    choice, continuity, number, quantity, shown_choice, shown_continuity, shown_reference, toggle,
};
use crate::{
    feature::surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition},
    features::{
        panel_input::{PanelInput, PanelRequest, point_text},
        spec::prelude::*,
    },
    surfacing::{
        KnotSpacing, blend_curve::CurveEnd, blend_curve_attach::BlendBetweenCurvesOptions,
        tool_contract::ContinuityOrder,
    },
};
use oblikovati_api::wire::featureargs::{KIND_BLEND_CURVE, KIND_CV_CURVE, KIND_EDIT_POINT_CURVE};
use serde_json::{Value, json};

pub(super) const PARAMETRIZATION_OPTS: &[&str] = &["Chord", "Centripetal", "Uniform"];
const ENDS: &[(&str, &str)] = &[
    ("Nearest", ""),
    ("Start", "start"),
    ("End", "end"),
    (PARAMETER, "param"),
];
/// The blend starts at a place on the curve and not at an end.
const PARAMETER: &str = "Parameter";
const END_OPTS: &[&str] = &["Nearest", "Start", "End", PARAMETER];

pub(super) const CV_CURVE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "cv_curve",
    title: "New CV Curve Options",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "points",
            label: "Control Vertices",
            kind: SelectorKind::Vertex,
            min_count: 2,
            max_count: None,
        },
        radio(
            "parametrization",
            "Knot Spacing",
            PARAMETRIZATION_OPTS,
            "Uniform",
        ),
        DEGREE_FIELD,
        toggle("progressiveDegree", "Progressive Degree", true),
        curve_options::FIELDS[0],
        curve_options::FIELDS[1],
        curve_options::FIELDS[2],
        curve_options::FIELDS[3],
        curve_kept::FIELDS[0],
        curve_kept::FIELDS[1],
        curve_kept::FIELDS[2],
        curve_kept::FIELDS[3],
        curve_kept::FIELDS[4],
        curve_kept::FIELDS[5],
    ],
}];

pub(super) const EDIT_POINT_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "edit_point_curve",
    title: "New Edit Point Curve Options",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "points",
            label: "Edit Points",
            kind: SelectorKind::Vertex,
            min_count: 2,
            max_count: None,
        },
        radio(
            "parametrization",
            "Knot Spacing",
            PARAMETRIZATION_OPTS,
            "Chord",
        ),
        DEGREE_FIELD,
        toggle("progressiveDegree", "Progressive Degree", false),
        curve_options::FIELDS[0],
        curve_options::FIELDS[1],
        curve_options::FIELDS[2],
        curve_options::FIELDS[3],
        curve_kept::FIELDS[0],
        curve_kept::FIELDS[1],
        curve_kept::FIELDS[2],
        curve_kept::FIELDS[3],
        curve_kept::FIELDS[4],
        curve_kept::FIELDS[5],
    ],
}];

pub(super) const BLEND_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "blend_curve",
    title: "Blend Curve",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "curves",
            label: "Curves",
            kind: SelectorKind::Curve,
            min_count: 2,
            max_count: Some(2),
        },
        // A straight curve takes no more than G1.
        continuity("continuityA", "Continuity A", "G1"),
        continuity("continuityB", "Continuity B", "G1"),
        choice("atA", "End of Curve A", END_OPTS, "Nearest"),
        quantity("tA", "Parameter A", Dimension::Unitless, "0.5"),
        choice("atB", "End of Curve B", END_OPTS, "Nearest"),
        quantity("tB", "Parameter B", Dimension::Unitless, "0.5"),
        quantity("scaleA", "Scale A", Dimension::Unitless, "1.0"),
        quantity("scaleB", "Scale B", Dimension::Unitless, "1.0"),
        toggle("flipA", "Flip A", false),
        toggle("flipB", "Flip B", false),
    ],
}];

fn curve_args(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let mut args = json!({
        "points": input.points("points")?,
        "degree": read_degree(input)?,
        "parametrization": input.choice("parametrization")?.to_lowercase(),
        "progressiveDegree": input.toggle("progressiveDegree")?,
    });
    curve_kept::add_args(input, &mut args)?;
    Ok(args)
}

/// True when the panel of Blend Curve shows `field`.
pub(crate) fn blend_shows(field: &str, values: &InitialPanelValues) -> bool {
    let end = match field {
        "tA" => "atA",
        "tB" => "atB",
        _ => return true,
    };
    values.get(end) == Some(&choice_value(PARAMETER))
}

pub(super) fn cv_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    Ok(PanelRequest::feature(KIND_CV_CURVE, curve_args(input)?))
}

pub(super) fn edit_point_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    Ok(PanelRequest::feature(
        KIND_EDIT_POINT_CURVE,
        curve_args(input)?,
    ))
}

pub(super) fn blend_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let curves = input.curves("curves")?;
    let [first, second] = curves.as_slice() else {
        return Err(input.refuse("curves", "two curves"));
    };
    let mut args = json!({
        "curveA": first,
        "curveB": second,
        "continuityA": input.choice("continuityA")?.to_lowercase(),
        "continuityB": input.choice("continuityB")?.to_lowercase(),
        "scaleA": input.expression("scaleA")?,
        "scaleB": input.expression("scaleB")?,
        "flipA": input.toggle("flipA")?,
        "flipB": input.toggle("flipB")?,
    });
    for (end, parameter) in [("atA", "tA"), ("atB", "tB")] {
        add_blend_place(input, &mut args, (end, parameter))?;
    }
    Ok(PanelRequest::feature(KIND_BLEND_CURVE, args))
}

/// The place where the blend leaves one of its curves.
fn add_blend_place(
    input: &mut PanelInput<'_>,
    args: &mut Value,
    (end, parameter): (&'static str, &'static str),
) -> Result<(), DomainError> {
    let place = input.choice_as(end, ENDS)?;
    args[end] = json!(place);
    match place == "param" {
        true => args[parameter] = json!(input.number(parameter)?),
        false => input.not_applicable(&[parameter]),
    }
    Ok(())
}

fn surfacing(def: &PartFeatureDefinition) -> Option<&SurfacingFeatureDefinition> {
    match def {
        PartFeatureDefinition::Surfacing(surface) => Some(surface),
        _ => None,
    }
}

fn knot_spacing_label(spacing: KnotSpacing) -> &'static str {
    match spacing {
        KnotSpacing::Chord => "Chord",
        KnotSpacing::Centripetal => "Centripetal",
        KnotSpacing::Uniform => "Uniform",
    }
}

fn snapped_panel_values(
    base_points: &[[f64; 3]],
    degree: usize,
    spacing: KnotSpacing,
    progressive_degree: bool,
) -> InitialPanelValues {
    let points = base_points.iter().map(|point| point_text(*point)).collect();
    let param = choice_value(knot_spacing_label(spacing));
    panel_map([
        ("points", sel_val(points)),
        ("degree", choice_value(&degree.to_string())),
        ("parametrization", param),
        ("progressiveDegree", PanelValue::Toggle(progressive_degree)),
    ])
}

pub(super) fn hydrate_curve(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let recipe = surfacing(def).and_then(|curve| curve.curve_edit_recipe());
    match recipe {
        Some(CurveEditRecipe::Snapped {
            base_points,
            degree,
            spacing,
            progressive_degree,
            ..
        }) => {
            let mut shown =
                snapped_panel_values(base_points, *degree, *spacing, *progressive_degree);
            let kept = surfacing(def).map(|it| curve_kept::show(it, knot_spacing_label(*spacing)));
            shown.extend(kept.unwrap_or_default());
            shown
        }
        _ => InitialPanelValues::new(),
    }
}

fn shown_end(end: Option<CurveEnd>, parameter: Option<f64>) -> PanelValue {
    let name = match end {
        _ if parameter.is_some() => "param",
        None => "",
        Some(CurveEnd::Start) => "start",
        Some(CurveEnd::End) => "end",
    };
    shown_choice(ENDS, name)
}

fn blend_continuity(own: Option<ContinuityOrder>, fallback: Option<ContinuityOrder>) -> PanelValue {
    shown_continuity(own.or(fallback).unwrap_or(ContinuityOrder::G1Tangent))
}

fn blend_scale(own: Option<f64>, fallback: Option<f64>) -> PanelValue {
    number(own.or(fallback).unwrap_or(1.0))
}

fn blend_panel_values(
    curves: PanelValue,
    options: &BlendBetweenCurvesOptions,
) -> InitialPanelValues {
    let cont_a = blend_continuity(options.start_continuity, options.continuity);
    let cont_b = blend_continuity(options.end_continuity, options.continuity);
    panel_map([
        ("curves", curves),
        ("continuityA", cont_a),
        ("continuityB", cont_b),
        ("atA", shown_end(options.end_a, options.param_a)),
        ("tA", number(options.param_a.unwrap_or(0.5))),
        ("atB", shown_end(options.end_b, options.param_b)),
        ("tB", number(options.param_b.unwrap_or(0.5))),
        ("scaleA", blend_scale(options.start_scale, options.scale)),
        ("scaleB", blend_scale(options.end_scale, options.scale)),
        ("flipA", PanelValue::Toggle(options.flip_start)),
        ("flipB", PanelValue::Toggle(options.flip_end)),
    ])
}

pub(super) fn hydrate_blend(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(curve) = surfacing(def) else {
        return InitialPanelValues::new();
    };
    let Some(CurveEditRecipe::Blend { options }) = curve.curve_edit_recipe() else {
        return InitialPanelValues::new();
    };
    let curves = curve.input_refs().sketch_curve_refs.iter();
    blend_panel_values(
        sel_val(curves.filter_map(shown_reference).collect()),
        options,
    )
}
