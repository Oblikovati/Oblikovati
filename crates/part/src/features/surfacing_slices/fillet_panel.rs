// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the surface fillet tool as API arguments (#4308, #4405).
use super::{
    fillet_shape_panel,
    panel_parts::{
        choice, number, operation, quantity, shown_choice, shown_surfaces, surfaces, toggle,
    },
    refine_panels::surface_pair,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        fillet::POSITIONS,
        panel_input::{PanelInput, PanelRequest},
        spec::prelude::*,
    },
    surfacing::fillets_blends::{
        FilletCurvatureSide, FilletRadiusLaw, FilletSize, FilletTrimType, SurfaceFilletMode,
        SurfaceFilletSpec,
    },
};
use oblikovati_api::wire::featureargs::KIND_SURFACE_FILLET;
use serde_json::{Value, json};

pub(crate) const COMMAND: &str = "Surface.Fillet";

const SECTION_MODES: &[(&str, &str)] = &[
    ("Circular", "circular"),
    ("Chordal", "chordal"),
    ("G2Curvature", "g2Curvature"),
    ("G3", "g3"),
    ("G1Tangent", "g1Tangent"),
    ("Chamfer", "chamfer"),
];
pub(super) const SECTION_MODE_OPTS: &[&str] = &[
    "Circular",
    "Chordal",
    "G2Curvature",
    "G3",
    "G1Tangent",
    "Chamfer",
];
const TRIM_TYPES: &[(&str, &str)] = &[
    ("Off", "off"),
    ("Automatic", "auto"),
    ("Curves on Surface", "curvesOnSurface"),
];
const RADIUS: &str = "Radius";
const CHORD: &str = "Arc (Chord)";
const THEORETICAL: &str = "Existing Theoretical";
const CHORD_MODES: &[(&str, &str)] = &[
    ("Chordal Distance", "chordalDistance"),
    ("Tangent Length", "tangentLength"),
];
const CURVATURE_SIDES: &[(&str, &str)] = &[
    ("Both Sides", "both"),
    ("Side 1 Only", "side1"),
    ("Side 2 Only", "side2"),
];
const STATIONS: &str = "radiusStations";

pub(super) const FILLET_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_fillet",
    title: "Surface Fillet",
    collapsed: false,
    fields: &[
        surfaces("Support Surfaces", 2, 2),
        choice("sectionMode", "Section Mode", SECTION_MODE_OPTS, "Circular"),
        choice(
            "curvatureSide",
            "Curvature On",
            &["Both Sides", "Side 1 Only", "Side 2 Only"],
            "Both Sides",
        ),
        fillet_shape_panel::CROWN_MODE,
        fillet_shape_panel::CROWN_FRACTION,
        fillet_shape_panel::CROWN_HEIGHT,
        choice(
            "constructionType",
            "Construction Type",
            &[RADIUS, CHORD, THEORETICAL],
            RADIUS,
        ),
        choice(
            "chordMode",
            "Chordal Mode",
            &["Chordal Distance", "Tangent Length"],
            "Chordal Distance",
        ),
        toggle("variableFillets", "Variable Fillets", false),
        quantity("radius", "Radius or Chord", Dimension::Length, "1.0 cm"),
        quantity(
            "chordalWidth",
            "Chordal Length",
            Dimension::Length,
            "1.0 cm",
        ),
        quantity("contactWidth", "Contact Width", Dimension::Length, "1.0 cm"),
        FieldBlueprint::Rows {
            id: STATIONS,
            spec: &POSITIONS,
        },
        quantity("formFactor", "Form Factor", Dimension::Unitless, "1.0"),
        choice(
            "trimType",
            "Trim Surfaces",
            &["Off", "Automatic", "Curves on Surface"],
            "Off",
        ),
        toggle("flipNormalA", "Flip Side A", false),
        toggle("flipNormalB", "Flip Side B", false),
        fillet_shape_panel::EXPLICIT,
        fillet_shape_panel::SPAN_RULE,
        fillet_shape_panel::MAX_SPANS,
    ],
}];

/// Only the fields that have an effect are in the panel.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let chosen = |id: &str, start: &'static str| match values.get(id) {
        Some(PanelValue::Choice(choice)) => choice.clone(),
        _ => start.to_owned(),
    };
    let section = chosen("sectionMode", "Circular");
    if let Some(shows) = fillet_shape_panel::is_shown(field, &section, values) {
        return shows;
    }
    // The chordal section has its own size, thus it has no construction type.
    let construction = match section.as_str() {
        "Chordal" => None,
        _ => Some(chosen("constructionType", RADIUS)),
    };
    match (field, construction.as_deref()) {
        ("curvatureSide", _) => matches!(section.as_str(), "G2Curvature" | "G3"),
        ("constructionType", used) => used.is_some(),
        (_, used) => size_shows(field, used, values),
    }
}

fn size_shows(field: &str, construction: Option<&str>, values: &InitialPanelValues) -> bool {
    let has_law = construction == Some(RADIUS);
    let is_on = values.get("variableFillets") == Some(&PanelValue::Toggle(true));
    match field {
        "chordMode" | "chordalWidth" => construction == Some(CHORD),
        "contactWidth" => construction == Some(THEORETICAL),
        "variableFillets" => has_law,
        "radius" => construction.is_none() || (has_law && !is_on),
        STATIONS => has_law && is_on,
        _ => true,
    }
}

pub(super) fn fillet_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let [first, second] = surface_pair(input)?;
    let mut args = json!({
        "setA": [{ "referenceKey": first }],
        "setB": [{ "referenceKey": second }],
        "sectionMode": input.choice_as("sectionMode", SECTION_MODES)?,
        "formFactor": input.expression("formFactor")?,
        "trimType": input.choice_as("trimType", TRIM_TYPES)?,
        "flipNormalA": input.toggle("flipNormalA")?,
        "flipNormalB": input.toggle("flipNormalB")?,
    });
    let hidden = hidden_fields(input.values());
    input.not_applicable(&hidden);
    if !hidden.contains(&"curvatureSide") {
        args["curvatureSide"] = json!(input.choice_as("curvatureSide", CURVATURE_SIDES)?);
    }
    add_size(input, &hidden, &mut args)?;
    fillet_shape_panel::add_shape(input, &hidden, &mut args)?;
    Ok(PanelRequest::feature(KIND_SURFACE_FILLET, args))
}

fn hidden_fields(values: &InitialPanelValues) -> Vec<&'static str> {
    let fields = FILLET_SECTIONS.iter().flat_map(|section| section.fields);
    let ids = fields.map(|field| field.id());
    ids.filter(|id| !is_shown(id, values)).collect()
}

fn add_size(
    input: &mut PanelInput<'_>,
    hidden: &[&'static str],
    args: &mut Value,
) -> Result<(), DomainError> {
    let construction = match hidden.contains(&"constructionType") {
        true => RADIUS.to_owned(),
        false => input.choice("constructionType")?,
    };
    match construction.as_str() {
        CHORD => add_chord(input, args),
        THEORETICAL => {
            args["constructionType"] = json!("theoretical");
            args["contactWidth"] = json!(input.expression("contactWidth")?);
            Ok(())
        }
        _ => add_radius(input, hidden, args),
    }
}

fn add_chord(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    args["constructionType"] = json!("chord");
    args["chordMode"] = json!(input.choice_as("chordMode", CHORD_MODES)?);
    args["chordalWidth"] = json!(input.expression("chordalWidth")?);
    Ok(())
}

fn add_radius(
    input: &mut PanelInput<'_>,
    hidden: &[&'static str],
    args: &mut Value,
) -> Result<(), DomainError> {
    if !hidden.contains(&"variableFillets") && input.toggle("variableFillets")? {
        args[STATIONS] = stations(input)?;
    } else {
        args["radius"] = json!(input.expression("radius")?);
    }
    Ok(())
}

/// The stations in the order of their positions, as the contract needs them.
fn stations(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let mut found = Vec::new();
    for row in input.rows(STATIONS, &POSITIONS) {
        let [position, radius] = row.as_slice() else {
            return Err(input.refuse(STATIONS, "a position and a radius in each row"));
        };
        found.push((input.evaluate(STATIONS, position)?.value, radius.clone()));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let rows = found.iter();
    Ok(rows
        .map(|(position, radius)| json!({ "position": position, "radius": radius }))
        .collect())
}

pub(super) fn hydrate_fillet(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let Some(SurfacingOperation::SurfaceFillet { spec }) = operation(def) else {
        return InitialPanelValues::new();
    };
    let mut values = shown_options(spec);
    values.insert("surfaces".into(), shown_surfaces(def));
    values.extend(shown_size(spec));
    let crown = linked_name(def, doc, "crownValue");
    values.extend(fillet_shape_panel::shown(spec, crown));
    if let Some(FilletRadiusLaw::MultiStation(stations)) = &spec.radius_law {
        values.extend(panel_map([
            ("variableFillets", PanelValue::Toggle(true)),
            (STATIONS, shown_stations(def, doc, stations)),
        ]));
    }
    values
}

fn shown_options(spec: &SurfaceFilletSpec) -> InitialPanelValues {
    let trim = match spec.trim_type {
        FilletTrimType::Automatic => "auto",
        FilletTrimType::Manual => "curvesOnSurface",
        FilletTrimType::None => "off",
    };
    let side = curvature_side_wire(spec.curvature_side);
    let mode = fillet_mode_wire(spec.mode);
    panel_map([
        ("sectionMode", shown_choice(SECTION_MODES, mode)),
        ("curvatureSide", shown_choice(CURVATURE_SIDES, side)),
        ("trimType", shown_choice(TRIM_TYPES, trim)),
        ("formFactor", number(spec.form_factor)),
        ("flipNormalA", PanelValue::Toggle(spec.flip_normal_a)),
        ("flipNormalB", PanelValue::Toggle(spec.flip_normal_b)),
    ])
}

fn shown_size(spec: &SurfaceFilletSpec) -> InitialPanelValues {
    let (construction, field) = match spec.size {
        FilletSize::Radius => (RADIUS, "radius"),
        FilletSize::ChordalDistance | FilletSize::TangentLength => (CHORD, "chordalWidth"),
        FilletSize::ContactWidth => (THEORETICAL, "contactWidth"),
    };
    let chord_mode = match spec.size {
        FilletSize::TangentLength => "tangentLength",
        _ => "chordalDistance",
    };
    panel_map([
        ("constructionType", choice_value(construction)),
        ("chordMode", shown_choice(CHORD_MODES, chord_mode)),
        ("variableFillets", PanelValue::Toggle(false)),
        (field, expr_val(spec.radius, "cm")),
    ])
}

/// The name of the parameter that gives the size at this place of the arguments.
fn linked_name(def: &PartFeatureDefinition, doc: &PartDocument, place: &str) -> Option<String> {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return None;
    };
    let id = surface.parameter_links().get(place)?;
    Some(doc.parameters().get(*id)?.name.clone())
}

/// The rows of the stations. A radius with a parameter shows the name of the parameter.
fn shown_stations(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
    stations: &[(f64, f64)],
) -> PanelValue {
    let name = |index: usize| linked_name(def, doc, &format!("{STATIONS}/{index}/radius"));
    let row = |(index, (position, radius)): (usize, &(f64, f64))| {
        let radius = name(index).unwrap_or_else(|| format!("{radius} cm"));
        [position.to_string(), radius]
    };
    let rows: Vec<_> = stations.iter().enumerate().map(row).collect();
    PanelValue::Text(json!(rows).to_string())
}

fn curvature_side_wire(side: FilletCurvatureSide) -> &'static str {
    match side {
        FilletCurvatureSide::Both => "both",
        FilletCurvatureSide::First => "side1",
        FilletCurvatureSide::Second => "side2",
    }
}

fn fillet_mode_wire(mode: SurfaceFilletMode) -> &'static str {
    match mode {
        SurfaceFilletMode::Circular => "circular",
        SurfaceFilletMode::Chordal => "chordal",
        SurfaceFilletMode::G2Curvature => "g2Curvature",
        SurfaceFilletMode::G3Curvature => "g3",
        SurfaceFilletMode::G1Tangent => "g1Tangent",
        SurfaceFilletMode::G0Chamfer => "chamfer",
    }
}

#[cfg(test)]
#[path = "fillet_panel_tests.rs"]
mod tests;
