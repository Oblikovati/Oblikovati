// SPDX-License-Identifier: GPL-2.0-only
//! The options of a skin: a network surface that has curves in one direction only (#4405).
//!
//! The names of the arguments are those that the contract has for `loft`. The network surface and
//! the skin are one feature kind and one engine, and the Loft panel has the options.
use super::{
    panel_parts::{choice, number, quantity, shown_choice, toggle},
    primary_values::shown_list,
    source_args::SourceArgs,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{panel_input::PanelInput, spec::prelude::*},
    surfacing::{
        SurfaceStructureMode,
        primary_surfaces::{SkinCrownMode, SkinOptions, skin::SkinTopology},
    },
};
use oblikovati_api::wire::featureargs::KIND_NETWORK_SURFACE;
use serde_json::{Value, json};

const TOPOLOGIES: &[(&str, &str)] = &[("Open", "open"), ("Closed", "closed")];
const OFF: &str = "off";
const PROPORTIONAL: &str = "proportional";
const ABSOLUTE: &str = "absolute";
const CROWNS: &[(&str, &str)] = &[
    ("Off", OFF),
    ("Proportional", PROPORTIONAL),
    ("Absolute", ABSOLUTE),
];
/// The arguments of `features.add` that only a skin has.
const ARGUMENTS: [&str; 9] = [
    "topology",
    "crownMode",
    "crownValue",
    "crownShape",
    "crownFlip",
    "explicitControl",
    "degreeU",
    "rebuildSpans",
    "bezier",
];
/// All fields of the skin section, for a panel whose sections are closed profiles.
pub(crate) const FIELDS: &[&str] = &[
    "topology",
    "crownMode",
    "crownFactor",
    "crownHeight",
    "crownShape",
    "crownFlip",
    "explicitControl",
    "degreeU",
    "rebuildSpans",
    "bezier",
];

/// Each crown mode has its own value, thus a change of the mode keeps the value of the other one.
pub(crate) const SECTION: SectionBlueprint = SectionBlueprint {
    id: "skin",
    title: "Skin",
    collapsed: false,
    fields: &[
        choice("topology", "Topology", &["Open", "Closed"], "Open"),
        choice(
            "crownMode",
            "Crown Mode",
            &["Off", "Proportional", "Absolute"],
            "Off",
        ),
        quantity("crownFactor", "Crown Value", Dimension::Unitless, "0.1"),
        quantity("crownHeight", "Crown Value", Dimension::Length, "1 mm"),
        quantity("crownShape", "Crown Shape", Dimension::Unitless, "0"),
        toggle("crownFlip", "Crown Flip", false),
        toggle("explicitControl", "Explicit Control", false),
        quantity("degreeU", "Degree U", Dimension::Unitless, "3"),
        quantity("rebuildSpans", "Spans U", Dimension::Unitless, "2"),
        toggle("bezier", "Bezier Surfaces", false),
    ],
};

/// True when a skin through `count` sections uses `field`. A crown goes between two sections; a
/// loop needs three.
pub(crate) fn is_shown(field: &str, count: usize, values: &InitialPanelValues) -> bool {
    let is_pair = count < 3;
    match field {
        "topology" => !is_pair,
        "crownMode" => is_pair,
        "degreeU" | "rebuildSpans" | "bezier" => {
            values.get("explicitControl") == Some(&PanelValue::Toggle(true))
        }
        "explicitControl" => true,
        _ => is_pair && crown_shows(field, values.get("crownMode")),
    }
}

fn crown_shows(field: &str, mode: Option<&PanelValue>) -> bool {
    let Some(PanelValue::Choice(mode)) = mode else {
        return false;
    };
    match field {
        "crownFactor" => mode == "Proportional",
        "crownHeight" => mode == "Absolute",
        _ => mode != "Off",
    }
}

/// Add the options of the skin section to the arguments of a surface through `count` curves.
pub(crate) fn add_options(
    input: &mut PanelInput<'_>,
    args: &mut Value,
    count: usize,
) -> Result<(), DomainError> {
    input.not_applicable(FIELDS);
    if count > 2 {
        args["topology"] = json!(input.choice_as("topology", TOPOLOGIES)?);
    } else {
        add_crown(input, args)?;
    }
    if input.toggle("explicitControl")? {
        add_structure(input, args)?;
    }
    Ok(())
}

fn add_structure(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    args["explicitControl"] = json!(true);
    args["degreeU"] = json!(input.count("degreeU")?);
    args["rebuildSpans"] = json!(input.count("rebuildSpans")?);
    args["bezier"] = json!(input.toggle("bezier")?);
    Ok(())
}

fn add_crown(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let mode = input.choice_as("crownMode", CROWNS)?;
    if mode == OFF {
        return Ok(());
    }
    args["crownMode"] = json!(mode);
    args["crownValue"] = json!(match mode {
        PROPORTIONAL => input.number("crownFactor")?.to_string(),
        _ => input.expression("crownHeight")?,
    });
    args["crownShape"] = json!(input.number("crownShape")?.to_string());
    args["crownFlip"] = json!(input.toggle("crownFlip")?);
    Ok(())
}

/// The options in the arguments of `features.add`; `None` when the request has none.
pub(crate) fn options_of(
    doc: &PartDocument,
    args: &Value,
) -> Result<Option<SkinOptions>, DomainError> {
    let is_given = |key: &str| args.get(key).is_some_and(|given| !given.is_null());
    if !ARGUMENTS.iter().any(|key| is_given(key)) {
        return Ok(None);
    }
    let kind = KIND_NETWORK_SURFACE;
    read_options(doc, SourceArgs { args, kind }).map(Some)
}

fn read_options(doc: &PartDocument, source: SourceArgs<'_>) -> Result<SkinOptions, DomainError> {
    let mut options = SkinOptions {
        crown: crown_of(doc, source)?,
        crown_flip: is_on(source.args, "crownFlip"),
        crown_shape: text_number(source, "crownShape")?,
        ..SkinOptions::default()
    };
    if source.choice_or_first("topology", TOPOLOGIES)? == "closed" {
        options.topology = SkinTopology::Closed;
    }
    if is_on(source.args, "explicitControl") {
        read_structure(source, &mut options)?;
    }
    Ok(options)
}

fn is_on(args: &Value, key: &str) -> bool {
    json_bool(args, key).unwrap_or(false)
}

fn read_structure(source: SourceArgs<'_>, options: &mut SkinOptions) -> Result<(), DomainError> {
    options.explicit_control = true;
    options.degree_u = Some(source.count("degreeU", 3)?);
    options.rebuild_spans = Some(source.count("rebuildSpans", 2)?);
    if is_on(source.args, "bezier") {
        options.structure = SurfaceStructureMode::Bezier;
    }
    Ok(())
}

fn crown_of(doc: &PartDocument, source: SourceArgs<'_>) -> Result<SkinCrownMode, DomainError> {
    Ok(match source.choice_or_first("crownMode", CROWNS)? {
        PROPORTIONAL => {
            source.required("crownValue")?;
            SkinCrownMode::Proportional(text_number(source, "crownValue")?)
        }
        ABSOLUTE => SkinCrownMode::Absolute(source.length(doc, "crownValue")?),
        _ => SkinCrownMode::Off,
    })
}

/// The contract has these numbers as text. No text is zero.
fn text_number(source: SourceArgs<'_>, key: &str) -> Result<f64, DomainError> {
    let Some(text) = source.text(key) else {
        return Ok(0.0);
    };
    let label = format!("{} {text:?}", source.label(key));
    text.trim()
        .parse()
        .map_err(|_| wire_err(label, "a number without a unit"))
}

/// The values that show a skin, with its curves in the selector `field`. Curves that came as points
/// have no reference, and then the selector is empty.
pub(crate) fn shown_values(def: &PartFeatureDefinition, field: &str) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return InitialPanelValues::new();
    };
    let SurfacingOperation::Skin { options, .. } = surface.operation() else {
        return InitialPanelValues::new();
    };
    let mut shown = options.as_ref().map(shown_options).unwrap_or_default();
    let curves = shown_list(&surface.input_refs().sketch_curve_refs);
    shown.insert(field.to_owned(), curves);
    shown
}

fn shown_options(options: &SkinOptions) -> InitialPanelValues {
    let is_closed = options.topology == SkinTopology::Closed;
    let topology = if is_closed { "closed" } else { "open" };
    let mut shown = shown_crown(options.crown);
    shown.extend(panel_map([
        ("topology", shown_choice(TOPOLOGIES, topology)),
        ("crownShape", number(options.crown_shape)),
        ("crownFlip", PanelValue::Toggle(options.crown_flip)),
    ]));
    shown.extend(shown_structure(options));
    shown
}

fn shown_structure(options: &SkinOptions) -> InitialPanelValues {
    let is_bezier = options.structure == SurfaceStructureMode::Bezier;
    let is_explicit = PanelValue::Toggle(options.explicit_control);
    let mut shown = panel_map([
        ("explicitControl", is_explicit),
        ("bezier", PanelValue::Toggle(is_bezier)),
    ]);
    let counts = [
        ("degreeU", options.degree_u),
        ("rebuildSpans", options.rebuild_spans),
    ];
    for (id, count) in counts {
        shown.extend(count.map(|count| (id.to_owned(), number(count as f64))));
    }
    shown
}

fn shown_crown(crown: SkinCrownMode) -> InitialPanelValues {
    let mode = |name| ("crownMode", shown_choice(CROWNS, name));
    match crown {
        SkinCrownMode::Off => panel_map([mode(OFF)]),
        SkinCrownMode::Proportional(part) => {
            panel_map([mode(PROPORTIONAL), ("crownFactor", number(part))])
        }
        SkinCrownMode::Absolute(height) => {
            panel_map([mode(ABSOLUTE), ("crownHeight", expr_val(height, "cm"))])
        }
    }
}

#[cfg(test)]
#[path = "skin_tests.rs"]
mod tests;
