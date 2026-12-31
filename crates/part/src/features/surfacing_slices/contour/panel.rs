// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Contour.
use super::{
    super::panel_parts::{RESET, choice, number, quantity, shown_reference, shown_surfaces},
    RANGE, STEP, section_planes,
};
use crate::{
    feature::surfacing_feature::SectionPlanes,
    features::{
        field::{picks, size},
        panel_input::{PanelInput, PanelRequest},
        shown_fields::missing_selection,
        spec::{open_section, prelude::*},
    },
};
use oblikovati_api::wire::featureargs::KIND_CONTOUR_SECTIONS;
use serde_json::{Value, json};

const SURFACES: &str = "surfaces";
const DIRECTION: &str = "direction";
const PLANE: &str = "plane";
const EXTENT: &str = "extent";
const COUNT: &str = "planeCount";
const ORIGIN: [&str; 3] = ["originX", "originY", "originZ"];
const NORMAL: [&str; 3] = ["normalX", "normalY", "normalZ"];
const VECTOR: &str = "Vector";
const BY_PLANE: &str = "Plane";
const AXES: [(&str, [f64; 3]); 3] = [
    ("X", [1.0, 0.0, 0.0]),
    ("Y", [0.0, 1.0, 0.0]),
    ("Z", [0.0, 0.0, 1.0]),
];
const BY_COUNT: &str = "Number of Planes";
const BY_RANGE: &str = "Range";

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section(
        "sections",
        "Sections",
        &[
            picks(SURFACES, "Surfaces", SelectorKind::Face, 1, None),
            choice(EXTENT, "Extent", &[BY_COUNT, BY_RANGE], BY_COUNT),
            quantity(COUNT, BY_COUNT, Dimension::Unitless, "1"),
            size(STEP, "Step Size", Dimension::Length, "10 mm"),
            quantity(RANGE[0], "Range Start", Dimension::Length, "0 mm"),
            quantity(RANGE[1], "Range End", Dimension::Length, "100 mm"),
        ],
    ),
    open_section(
        "origin",
        "Section Origin",
        &[
            choice(
                DIRECTION,
                "Direction Type",
                &[AXES[0].0, AXES[1].0, AXES[2].0, VECTOR, BY_PLANE],
                AXES[2].0,
            ),
            picks(PLANE, "Plane", SelectorKind::WorkPlane, 0, Some(1)),
            quantity(ORIGIN[0], "Plane Origin X", Dimension::Length, "0 mm"),
            quantity(ORIGIN[1], "Plane Origin Y", Dimension::Length, "0 mm"),
            quantity(ORIGIN[2], "Plane Origin Z", Dimension::Length, "0 mm"),
            quantity(NORMAL[0], "Plane Normal X", Dimension::Unitless, "0"),
            quantity(NORMAL[1], "Plane Normal Y", Dimension::Unitless, "0"),
            quantity(NORMAL[2], "Plane Normal Z", Dimension::Unitless, "1"),
            RESET,
        ],
    ),
];

fn chosen<'a>(values: &'a InitialPanelValues, id: &str, first: &'a str) -> &'a str {
    match values.get(id) {
        Some(PanelValue::Choice(choice)) => choice,
        _ => first,
    }
}

/// True when the panel shows `field` for the chosen direction and extent.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let direction = chosen(values, DIRECTION, AXES[2].0);
    let is_range = chosen(values, EXTENT, BY_COUNT) == BY_RANGE;
    match field {
        COUNT => !is_range,
        PLANE => direction == BY_PLANE,
        _ if RANGE.contains(&field) => is_range,
        _ if ORIGIN.contains(&field) => direction != BY_PLANE,
        _ if NORMAL.contains(&field) => direction == VECTOR,
        _ => true,
    }
}

/// Why the panel cannot cut the surfaces yet.
pub(crate) fn refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let needs_plane = field == PLANE && is_shown(PLANE, values);
    (needs_plane && missing_selection(PLANE, values)).then(|| "select a plane".into())
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let surfaces = input.surfaces(SURFACES)?.into_iter();
    let surfaces: Vec<Value> = surfaces.map(|key| json!({ "referenceKey": key })).collect();
    let mut args = json!({ SURFACES: surfaces, STEP: input.expression(STEP)? });
    match input.choice(EXTENT)?.as_str() {
        BY_RANGE => {
            input.not_applicable(&[COUNT]);
            for end in RANGE {
                args[end] = json!(input.expression(end)?);
            }
        }
        _ => {
            input.not_applicable(&RANGE);
            args[COUNT] = json!(input.count(COUNT)?);
        }
    }
    read_plane(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_CONTOUR_SECTIONS, args))
}

fn read_plane(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let direction = input.choice(DIRECTION)?;
    if direction == BY_PLANE {
        input.not_applicable(&ORIGIN);
        input.not_applicable(&NORMAL);
        args["planeRef"] = json!(input.single_pick(PLANE)?);
        return Ok(());
    }
    input.not_applicable(&[PLANE]);
    let [x, y, z] = ORIGIN.map(|axis| input.length_cm(axis));
    args["origin"] = json!([x?, y?, z?]);
    args["normal"] = read_normal(input, &direction)?;
    Ok(())
}

fn read_normal(input: &mut PanelInput<'_>, direction: &str) -> Result<Value, DomainError> {
    if let Some((_, normal)) = AXES.iter().find(|(name, _)| *name == direction) {
        input.not_applicable(&NORMAL);
        return Ok(json!(normal));
    }
    let [x, y, z] = NORMAL.map(|axis| input.number(axis));
    Ok(json!([x?, y?, z?]))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let (PartFeatureDefinition::Surfacing(made), Some(planes)) = (def, section_planes(def)) else {
        return InitialPanelValues::new();
    };
    let plane = made.input_refs().face_refs.first();
    let plane: Vec<String> = plane.and_then(shown_reference).into_iter().collect();
    let direction = match plane.is_empty() {
        true => shown_direction(planes.normal),
        false => BY_PLANE,
    };
    let mut shown = shown_extent(planes);
    shown.extend(shown_frame(planes));
    shown.extend(panel_map([
        (SURFACES, shown_surfaces(def)),
        (DIRECTION, choice_value(direction)),
        (PLANE, sel_val(plane)),
    ]));
    shown
}

fn shown_direction(normal: [f64; 3]) -> &'static str {
    let axis = AXES.iter().find(|(_, axis)| *axis == normal);
    axis.map_or(VECTOR, |(name, _)| name)
}

fn shown_extent(planes: &SectionPlanes) -> InitialPanelValues {
    let step = (STEP, expr_val(planes.step, "cm"));
    let Some([start, end]) = planes.range else {
        return panel_map([
            step,
            (EXTENT, choice_value(BY_COUNT)),
            (COUNT, number(planes.count as f64)),
        ]);
    };
    panel_map([
        step,
        (EXTENT, choice_value(BY_RANGE)),
        (RANGE[0], expr_val(start, "cm")),
        (RANGE[1], expr_val(end, "cm")),
    ])
}

fn shown_frame(planes: &SectionPlanes) -> InitialPanelValues {
    let [x, y, z] = planes.origin.map(|place| expr_val(place, "cm"));
    let [along_x, along_y, along_z] = planes.normal.map(number);
    panel_map([
        (ORIGIN[0], x),
        (ORIGIN[1], y),
        (ORIGIN[2], z),
        (NORMAL[0], along_x),
        (NORMAL[1], along_y),
        (NORMAL[2], along_z),
    ])
}
