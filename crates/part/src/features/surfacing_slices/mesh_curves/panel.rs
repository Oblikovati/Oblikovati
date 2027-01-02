// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the mesh curves. Each operation has its own selections.
use super::{ALONG, BORDERS, INTERSECT, NORMAL, OPERATIONS};
use crate::{
    feature::surfacing_feature::{MeshCurveTool, SurfacingFeatureDefinition, SurfacingGeometryRef},
    features::{
        field::{choice, note, picks, toggle},
        panel_input::{PanelInput, PanelRequest, along, point_of_text, point_text},
        shown_fields::missing_selection,
        spec::{open_section, prelude::*},
        surfacing_slices::{
            curve_input::shown_curves,
            surface_repair::{chosen_borders, shown_borders},
        },
    },
};
use oblikovati_api::wire::featureargs::KIND_MESH_CURVES;
use serde_json::{Value, json};

const OPERATION: &str = "operation";
const CURVES: &str = "curves";
const MESHES: &str = "meshes";
const OTHERS: &str = "others";
const VECTOR_OPTIONS: &str = "vectorOptions";
const VIEW_DIRECTION: &str = "viewDirection";
const VECTOR: &str = "vector";
const LINKED: &str = "linked";
/// The text before the place of the eye, for a view in perspective.
const EYE: &str = "eye ";

const VIEW: &str = "View";
const PICKED: &str = "Picked";
const AXES: [(&str, [f64; 3]); 3] = [
    ("X", [1.0, 0.0, 0.0]),
    ("Y", [0.0, 1.0, 0.0]),
    ("Z", [0.0, 0.0, 1.0]),
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "mesh_curves",
    "Mesh Curves",
    &[
        choice(
            OPERATION,
            "Operation",
            &[
                OPERATIONS[0].0,
                OPERATIONS[1].0,
                OPERATIONS[2].0,
                OPERATIONS[3].0,
            ],
            OPERATIONS[0].0,
        ),
        picks(MESHES, "Meshes", SelectorKind::Face, 1, None),
        picks(CURVES, "Curves", SelectorKind::Curve, 0, None),
        picks(
            OTHERS,
            "Other Meshes or Surfaces",
            SelectorKind::Face,
            0,
            None,
        ),
        choice(
            VECTOR_OPTIONS,
            "Direction",
            &[VIEW, AXES[0].0, AXES[1].0, AXES[2].0, PICKED],
            VIEW,
        ),
        // `head` fills this field with the direction of the camera, thus the panel hides it.
        note(VIEW_DIRECTION, "View Direction"),
        picks(VECTOR, "Vector", SelectorKind::Axis, 0, Some(1)),
        // The numbers of the borders come from the API.
        note(BORDERS, "Borders"),
        toggle(LINKED, "Keep history", true),
    ],
)];

/// Each operation reads only its own fields of these.
const FIELDS_OF_ONE: [&str; 6] = [
    CURVES,
    OTHERS,
    VECTOR_OPTIONS,
    VIEW_DIRECTION,
    VECTOR,
    BORDERS,
];

fn operation(values: &InitialPanelValues) -> &'static str {
    let chosen = OPERATIONS.iter().find(
        |(label, _)| matches!(values.get(OPERATION), Some(PanelValue::Choice(text)) if text == label),
    );
    chosen.unwrap_or(&OPERATIONS[0]).1
}

fn is_picked(values: &InitialPanelValues) -> bool {
    matches!(values.get(VECTOR_OPTIONS), Some(PanelValue::Choice(text)) if text == PICKED)
}

/// Example: `is_shown("vector", values)` is true when the user picks the direction.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        CURVES => matches!(operation(values), ALONG | NORMAL),
        OTHERS => operation(values) == INTERSECT,
        VECTOR_OPTIONS => operation(values) == ALONG,
        VECTOR => operation(values) == ALONG && is_picked(values),
        VIEW_DIRECTION | BORDERS => false,
        _ => true,
    }
}

/// The prompt of the operation; example: `prompt(values)`.
pub(crate) fn prompt(values: &InitialPanelValues) -> &'static str {
    match operation(values) {
        INTERSECT => "Select meshes or surfaces to intersect",
        BORDERS => "Select a mesh.",
        _ => "Select meshes to project onto.",
    }
}

/// Why the panel cannot make the curves yet.
pub(crate) fn refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let expected = match field {
        CURVES => "select a curve",
        OTHERS => "select a mesh or a surface",
        VECTOR => "select an axis",
        _ => return None,
    };
    (is_shown(field, values) && missing_selection(field, values)).then(|| expected.into())
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let operation = input.choice_as(OPERATION, &OPERATIONS)?;
    let mut args = json!({
        "operation": operation,
        "meshes": references(input, MESHES)?,
        "linked": input.toggle(LINKED)?,
    });
    input.not_applicable(&FIELDS_OF_ONE);
    match operation {
        ALONG | NORMAL => args[OTHERS] = json!(input.curves(CURVES)?),
        INTERSECT => args[OTHERS] = references(input, OTHERS)?,
        _ => args[BORDERS] = json!(chosen_borders(input)?),
    }
    if operation == ALONG {
        let (key, value) = way(input)?;
        args[key] = json!(value);
    }
    Ok(PanelRequest::feature(KIND_MESH_CURVES, args))
}

fn references(input: &mut PanelInput<'_>, field: &'static str) -> Result<Value, DomainError> {
    let keys = input.surfaces(field)?.into_iter();
    Ok(keys.map(|key| json!({ "referenceKey": key })).collect())
}

/// The argument for the direction, and its value.
fn way(input: &mut PanelInput<'_>) -> Result<(&'static str, [f64; 3]), DomainError> {
    let option = input.choice(VECTOR_OPTIONS)?;
    if let Some((_, axis)) = AXES.iter().find(|(name, _)| *name == option) {
        return Ok(("direction", *axis));
    }
    if option == PICKED {
        return Ok(("direction", input.axis(VECTOR)?.direction));
    }
    let text = input.note(VIEW_DIRECTION)?.unwrap_or_default();
    let (key, place) = match text.strip_prefix(EYE) {
        Some(place) => ("eye", point_of_text(place)),
        // The field holds the direction to the eye.
        None => (
            "direction",
            point_of_text(&text).map(|to_eye| along(to_eye, -1.0)),
        ),
    };
    let missing = || input.refuse(VIEW_DIRECTION, "the direction of a view; choose View again");
    Ok((key, place.ok_or_else(missing)?))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(made) = def else {
        return InitialPanelValues::new();
    };
    let Some(tool) = made.mesh_curve_tool() else {
        return InitialPanelValues::new();
    };
    let mut shown = shown_tool(tool);
    shown.extend(shown_bodies(made, tool));
    shown.extend(panel_map([
        (CURVES, shown_curves(def)),
        (LINKED, PanelValue::Toggle(!made.input_refs().is_empty())),
    ]));
    shown
}

fn shown_tool(tool: &MeshCurveTool) -> InitialPanelValues {
    let (operation, more) = match tool {
        MeshCurveTool::ProjectAlong { direction } => (0, shown_direction(*direction)),
        MeshCurveTool::ProjectFrom { eye } => (0, shown_view(format!("{EYE}{}", point_text(*eye)))),
        MeshCurveTool::ProjectNormal => (1, InitialPanelValues::new()),
        MeshCurveTool::Intersect { .. } => (2, InitialPanelValues::new()),
        MeshCurveTool::Borders { numbers } => (3, panel_map([(BORDERS, shown_borders(numbers))])),
    };
    let mut shown = panel_map([(OPERATION, choice_value(OPERATIONS[operation].0))]);
    shown.extend(more);
    shown
}

/// A direction that is not an axis of the part came from a view or from a selected axis. In both
/// cases the feature keeps only its numbers.
fn shown_direction(direction: [f64; 3]) -> InitialPanelValues {
    match AXES.iter().find(|(_, axis)| *axis == direction) {
        Some((name, _)) => panel_map([(VECTOR_OPTIONS, choice_value(name))]),
        None => shown_view(point_text(along(direction, -1.0))),
    }
}

fn shown_view(text: String) -> InitialPanelValues {
    panel_map([
        (VECTOR_OPTIONS, choice_value(VIEW)),
        (VIEW_DIRECTION, PanelValue::Text(text)),
    ])
}

fn shown_bodies(made: &SurfacingFeatureDefinition, tool: &MeshCurveTool) -> InitialPanelValues {
    let bodies = &made.input_refs().body_refs;
    let count = match tool {
        MeshCurveTool::Intersect { meshes } => bodies.len().min(*meshes),
        _ => bodies.len(),
    };
    let (meshes, others) = bodies.split_at(count);
    panel_map([(MESHES, selection(meshes)), (OTHERS, selection(others))])
}

fn selection(bodies: &[SurfacingGeometryRef]) -> PanelValue {
    let key = |body: &SurfacingGeometryRef| match body {
        SurfacingGeometryRef::SurfaceBody { reference_key, .. } => reference_key.clone(),
        _ => None,
    };
    sel_val(bodies.iter().filter_map(key).collect())
}
