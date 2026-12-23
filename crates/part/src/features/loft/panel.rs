// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Loft panel, and the `features.add` request that they make.
use super::wire_add::circle_profile_index;
use crate::document::PartDocument;
use crate::feature::sketch_loft::SketchLoftOutput;
use crate::feature::sketch_loft::SketchLoftRecipe;
use crate::feature::sketch_loft::SketchLoftSection;
use crate::features::panel_values::choice_value;
use crate::features::spec::{InitialPanelValues, expr_val, panel_map, sel_val};
use crate::features::{
    panel_input::{PanelInput, PanelRequest, SketchPick},
    spec::FieldBlueprint,
};
use oblikovati_api::wire::featureargs;
use oblikovati_command_core::PanelValue;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::{Value, json};

pub(super) const CURVES: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sections",
        label: "Sections",
        kind: SelectorKind::Profile,
        min_count: 2,
        max_count: Some(2),
    },
    FieldBlueprint::Selector {
        id: "centerline",
        label: "Centerline",
        kind: SelectorKind::SketchEntity,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "output",
        label: "Output",
        options: &["Solid", "Surface"],
        default_selected: "Solid",
        radio: true,
    },
];

pub(super) const CONDITIONS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "start",
        label: "First Section (Surface)",
        options: &["Free", "Angle"],
        default_selected: "Free",
        radio: true,
    },
    FieldBlueprint::Quantity {
        id: "takeoff_angle",
        label: "Takeoff Angle",
        dimension: Dimension::Angle,
        default_expr: "90 deg",
    },
    FieldBlueprint::PositiveQuantity {
        id: "takeoff_weight",
        label: "Takeoff Weight",
        dimension: Dimension::Unitless,
        default_expr: "1.0",
    },
    FieldBlueprint::Toggle {
        id: "placed",
        label: "Section on Centerline",
        default_checked: false,
    },
    FieldBlueprint::PositiveQuantity {
        id: "placed_position",
        label: "Section Position (0 to 1)",
        dimension: Dimension::Unitless,
        default_expr: "0.5",
    },
    FieldBlueprint::PositiveQuantity {
        id: "placed_scale",
        label: "Section Area Factor",
        dimension: Dimension::Unitless,
        default_expr: "1.0",
    },
];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = json!({
        "sections": sections(input)?,
        "operation": input.choice_as("output", &[("Solid", "new"), ("Surface", "surface")])?,
    });
    if !input.picks("centerline")?.is_empty() {
        let (sketch, path) = input.sweep_path("centerline")?;
        args["centerline"] = json!({ "pathSketchIndex": sketch, "pathIndex": path });
    }
    if input.choice("start")? == "Angle" {
        args["first"] = json!({
            "condition": "angle",
            "angle": input.expression("takeoff_angle")?,
            "impact": input.number("takeoff_weight")?,
        });
    }
    if input.toggle("placed")? {
        let stop = [
            input.number("placed_position")?,
            input.number("placed_scale")?,
        ];
        args["areaGraph"] = json!([{ "t": stop[0], "scale": stop[1] }]);
    }
    input.not_applicable(&[
        "takeoff_angle",
        "takeoff_weight",
        "placed_position",
        "placed_scale",
    ]);
    Ok(PanelRequest::feature(featureargs::KIND_LOFT, args))
}

fn sections(input: &mut PanelInput<'_>) -> Result<Vec<Value>, DomainError> {
    let picks = input.sketch_picks("sections")?;
    let section = |pick: &SketchPick| match &pick.item {
        None => Ok(json!({ "sketchIndex": pick.sketch, "profileIndex": 0 })),
        Some((kind, profile)) if kind == "profile" => {
            Ok(json!({ "sketchIndex": pick.sketch, "profileIndex": profile }))
        }
        Some(_) => Err(input.refuse("sections", "profiles, not other sketch items")),
    };
    picks.iter().map(section).collect()
}

/// The values that show the inputs of an existing loft.
pub(super) fn shown_values(recipe: &SketchLoftRecipe, doc: &PartDocument) -> InitialPanelValues {
    let sections = recipe.sections.iter();
    let sections = sections.filter_map(|section| circle_profile_tag(doc, section));
    let line = recipe.center_line.iter();
    let line = line.map(|line| format!("sketch:{}/entity/{}", line.sketch.0, line.line.0));
    let output = match recipe.output {
        SketchLoftOutput::Solid => "Solid",
        SketchLoftOutput::Surface => "Surface",
    };
    let mut values = panel_map([
        ("sections", sel_val(sections.collect())),
        ("centerline", sel_val(line.collect())),
        ("output", choice_value(output)),
        ("placed", PanelValue::Toggle(recipe.placed.is_some())),
    ]);
    if let Some(takeoff) = &recipe.takeoff {
        values.extend(panel_map([
            ("start", choice_value("Angle")),
            ("takeoff_angle", expr_val(takeoff.angle_degrees, "deg")),
            ("takeoff_weight", expr_val(takeoff.weight, "")),
        ]));
    }
    if let Some(placed) = &recipe.placed {
        values.extend(panel_map([
            ("placed_position", expr_val(placed.position, "")),
            ("placed_scale", expr_val(placed.area_scale, "")),
        ]));
    }
    values
}

fn circle_profile_tag(doc: &PartDocument, section: &SketchLoftSection) -> Option<String> {
    let index = circle_profile_index(doc, section)?;
    Some(format!("sketch:{}/profile/{index}", section.sketch.0))
}
