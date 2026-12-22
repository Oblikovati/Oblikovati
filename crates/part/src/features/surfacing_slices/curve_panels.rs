// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the space curves as API arguments (#4308).
use super::panel_parts::{
    choice, continuity, number, quantity, shown_choice, shown_continuity, shown_reference, toggle,
};
use crate::{
    feature::surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition},
    features::{
        PartFeatureKind,
        panel_input::{PanelInput, PanelRequest, PanelRequestFn, point_text},
        spec::prelude::*,
    },
    surfacing::{KnotSpacing, blend_curve::CurveEnd, tool_contract::ContinuityOrder},
};
use oblikovati_api::wire::featureargs::{KIND_BLEND_CURVE, KIND_CV_CURVE, KIND_EDIT_POINT_CURVE};
use serde_json::{Value, json};

pub(super) const PARAMETRIZATION_OPTS: &[&str] = &["Chord", "Centripetal", "Uniform"];
const ENDS: &[(&str, &str)] = &[("Nearest", ""), ("Start", "start"), ("End", "end")];
const END_OPTS: &[&str] = &["Nearest", "Start", "End"];

pub(super) const CV_CURVE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "cv_curve",
    title: "CV Curve",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "points",
            label: "Control Vertices",
            kind: SelectorKind::Vertex,
            min_count: 2,
            max_count: None,
        },
        quantity("degree", "Degree", Dimension::Unitless, "3"),
        choice(
            "parametrization",
            "Parametrization",
            PARAMETRIZATION_OPTS,
            "Chord",
        ),
        toggle("progressiveDegree", "Progressive Degree", false),
    ],
}];

pub(super) const EDIT_POINT_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "edit_point_curve",
    title: "Edit Point Curve",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "points",
            label: "Edit Points",
            kind: SelectorKind::Vertex,
            min_count: 2,
            max_count: None,
        },
        quantity("degree", "Degree", Dimension::Unitless, "3"),
        choice(
            "parametrization",
            "Parametrization",
            PARAMETRIZATION_OPTS,
            "Chord",
        ),
        toggle("progressiveDegree", "Progressive Degree", false),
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
            kind: SelectorKind::Edge,
            min_count: 2,
            max_count: Some(2),
        },
        continuity("continuityA", "Continuity A", "G2"),
        continuity("continuityB", "Continuity B", "G2"),
        choice("atA", "End of Curve A", END_OPTS, "Nearest"),
        choice("atB", "End of Curve B", END_OPTS, "Nearest"),
        quantity("scaleA", "Scale A", Dimension::Unitless, "1.0"),
        quantity("scaleB", "Scale B", Dimension::Unitless, "1.0"),
        toggle("flipA", "Flip A", false),
        toggle("flipB", "Flip B", false),
    ],
}];

pub(super) fn panel_request(kind: PartFeatureKind) -> Option<PanelRequestFn> {
    Some(match kind {
        PartFeatureKind::CvCurve => cv_request,
        PartFeatureKind::EditPointCurve => edit_point_request,
        PartFeatureKind::BlendCurve => blend_request,
        _ => return None,
    })
}

fn curve_args(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    Ok(json!({
        "points": input.points("points")?,
        "degree": input.count("degree")?,
        "parametrization": input.choice("parametrization")?.to_lowercase(),
        "progressiveDegree": input.toggle("progressiveDegree")?,
    }))
}

fn cv_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    Ok(PanelRequest::feature(KIND_CV_CURVE, curve_args(input)?))
}

fn edit_point_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    Ok(PanelRequest::feature(
        KIND_EDIT_POINT_CURVE,
        curve_args(input)?,
    ))
}

fn blend_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let curves = input.curves("curves")?;
    let [first, second] = curves.as_slice() else {
        return Err(input.refuse("curves", "two curves"));
    };
    let args = json!({
        "curveA": first,
        "curveB": second,
        "continuityA": input.choice("continuityA")?.to_lowercase(),
        "continuityB": input.choice("continuityB")?.to_lowercase(),
        "atA": input.choice_as("atA", ENDS)?,
        "atB": input.choice_as("atB", ENDS)?,
        "scaleA": input.expression("scaleA")?,
        "scaleB": input.expression("scaleB")?,
        "flipA": input.toggle("flipA")?,
        "flipB": input.toggle("flipB")?,
    });
    Ok(PanelRequest::feature(KIND_BLEND_CURVE, args))
}

fn surfacing(def: &PartFeatureDefinition) -> Option<&SurfacingFeatureDefinition> {
    match def {
        PartFeatureDefinition::Surfacing(surface) => Some(surface),
        _ => None,
    }
}

pub(super) fn hydrate_curve(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let recipe = surfacing(def).and_then(|curve| curve.curve_edit_recipe());
    let Some(CurveEditRecipe::Snapped {
        base_points,
        degree,
        spacing,
        progressive_degree,
        ..
    }) = recipe
    else {
        return InitialPanelValues::new();
    };
    let spacing = match spacing {
        KnotSpacing::Chord => "Chord",
        KnotSpacing::Centripetal => "Centripetal",
        KnotSpacing::Uniform => "Uniform",
    };
    panel_map([
        (
            "points",
            sel_val(base_points.iter().map(|point| point_text(*point)).collect()),
        ),
        ("degree", number(*degree as f64)),
        ("parametrization", choice_value(spacing)),
        ("progressiveDegree", PanelValue::Toggle(*progressive_degree)),
    ])
}

fn shown_end(end: Option<CurveEnd>) -> PanelValue {
    let name = match end {
        None => "",
        Some(CurveEnd::Start) => "start",
        Some(CurveEnd::End) => "end",
    };
    shown_choice(ENDS, name)
}

pub(super) fn hydrate_blend(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(curve) = surfacing(def) else {
        return InitialPanelValues::new();
    };
    let Some(CurveEditRecipe::Blend { options }) = curve.curve_edit_recipe() else {
        return InitialPanelValues::new();
    };
    let curves = curve.input_refs().sketch_curve_refs.iter();
    let order = |own: Option<ContinuityOrder>| {
        shown_continuity(
            own.or(options.continuity)
                .unwrap_or(ContinuityOrder::G1Tangent),
        )
    };
    let scale = |own: Option<f64>| number(own.or(options.scale).unwrap_or(1.0));
    panel_map([
        (
            "curves",
            sel_val(curves.filter_map(shown_reference).collect()),
        ),
        ("continuityA", order(options.start_continuity)),
        ("continuityB", order(options.end_continuity)),
        ("atA", shown_end(options.end_a)),
        ("atB", shown_end(options.end_b)),
        ("scaleA", scale(options.start_scale)),
        ("scaleB", scale(options.end_scale)),
        ("flipA", PanelValue::Toggle(options.flip_start)),
        ("flipB", PanelValue::Toggle(options.flip_end)),
    ])
}
