// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Work.UCS`: a coordinate system of the user (#4424).
mod inputs;
mod wire_add;

use crate::{
    feature::ucs::{UcsDefinition, UcsPoint, UcsPoints},
    features::{
        arg_edit::edit_with_args,
        datum_refs::vertex_text,
        field::picks,
        panel_input::{
            PanelInput, PanelRequest, VertexOrPoint, fixed_point_text, point_of_text, point_text,
        },
        spec::{FEATURE_WIRE, PartSliceMeta, open_section, prelude::*},
    },
};
pub(super) use inputs::own_items;
use oblikovati_command_core::{ModelItem, WorkFeatureKind};
use serde_json::{Value, json};
pub(crate) use wire_add::{ARGS, wire_add};

/// The name that the previous host had for this kind; the contract has no name for it.
pub(crate) const KIND_UCS: &str = "ucs";

const POINT: SelectorKind = SelectorKind::Vertex;

/// Without a selection, the frame is at the origin and has the directions of the part.
const SECTIONS: &[SectionBlueprint] = &[open_section(
    "ucs",
    "User Coordinate System",
    &[
        picks("origin", "Origin Point", POINT, 0, Some(1)),
        picks("x_point", "Point on X Axis", POINT, 0, Some(1)),
        picks("y_point", "Point on Y Side", POINT, 0, Some(1)),
    ],
)];

const META: PartSliceMeta = PartSliceMeta {
    command_id: "Work.UCS",
    label: "UCS",
    tab: "3D Model",
    category: "Work Features",
    alias: "UCS",
    primary_word: "COORDINATESYSTEM",
    aliases: &[],
    syntax: "COORDINATESYSTEM (origin) (X point) (Y point)",
    prompt: "Select origin point, X direction, and Y direction",
    options: &[],
    default_chord: None,
    button_style: SMALL_ICON_BUTTON,
    min_picks: 0,
    supports_dim_input: false,
    wire_endpoints: FEATURE_WIRE,
};

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: META,
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request,
    selects_result: false,
};

/// The API gets the frame as numbers. A point that can move also gives its reference.
fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let origin = point(input, "origin")?.unwrap_or_default();
    let direction = |end: [f64; 3]| std::array::from_fn::<f64, 3, _>(|i| end[i] - origin[i]);
    let args = json!({
        "origin": origin,
        "xDirection": point(input, "x_point")?.map(direction),
        "yDirection": point(input, "y_point")?.map(direction),
        "originPoint": reference(input, "origin")?,
        "xPoint": reference(input, "x_point")?,
        "yPoint": reference(input, "y_point")?,
    });
    Ok(PanelRequest::feature(KIND_UCS, args))
}

fn point(input: &mut PanelInput<'_>, id: &'static str) -> Result<Option<[f64; 3]>, DomainError> {
    match input.points(id)?.as_slice() {
        [] => Ok(None),
        [only] => Ok(Some(*only)),
        _ => Err(input.refuse(id, "one point")),
    }
}

/// The work point or the vertex in the selector, or the coordinates of a different place.
fn reference(input: &mut PanelInput<'_>, id: &'static str) -> Result<Option<String>, DomainError> {
    let Some(item) = input.optional_pick(id)? else {
        return Ok(None);
    };
    let is_point = ModelItem::of(&item).datum_kind() == Some(WorkFeatureKind::Point);
    let is_stored = point_of_text(&item).is_some_and(|at| item == fixed_point_text(at));
    if is_point || is_stored {
        return Ok(Some(item));
    }
    let place = input.vertex_or_point(id)?;
    Ok(place.map(|place| match place {
        VertexOrPoint::Vertex(key) => format!("vertex:{key}"),
        VertexOrPoint::Point(at) => point_text(at),
    }))
}

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Ucs(ucs) = def else {
        return InitialPanelValues::new();
    };
    if let Some(points) = ucs.points() {
        return shown_points(points);
    }
    let end = |direction: [f64; 3]| shown_point(ucs, direction);
    panel_map([
        ("origin", end([0.0; 3])),
        ("x_point", end(ucs.x_dir())),
        ("y_point", end(ucs.y_dir())),
    ])
}

fn shown_points(points: &UcsPoints) -> InitialPanelValues {
    let text = |point: &UcsPoint| match point {
        UcsPoint::At(at) => fixed_point_text(*at),
        UcsPoint::On(reference) => vertex_text(reference),
    };
    let shown = |point: &Option<UcsPoint>| sel_val(point.iter().map(text).collect());
    panel_map([
        ("origin", shown(&points.origin)),
        ("x_point", shown(&points.on_x)),
        ("y_point", shown(&points.on_y_side)),
    ])
}

/// The point at one step from the origin of the frame.
fn shown_point(ucs: &UcsDefinition, step: [f64; 3]) -> PanelValue {
    let origin = ucs.origin();
    let at = std::array::from_fn(|i| origin[i] + step[i]);
    sel_val(vec![fixed_point_text(at)])
}

const NUMBER_AND_POINT: [(&str, &str); 3] = [
    ("origin", "originPoint"),
    ("xDirection", "xPoint"),
    ("yDirection", "yPoint"),
];

/// A new number of the frame replaces the point that gave this number before.
fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut request = request.clone();
    let changes = request.args.0.as_mut().and_then(Value::as_object_mut);
    if let Some(changes) = changes {
        for (number, point) in NUMBER_AND_POINT {
            if changes.contains_key(number) && !changes.contains_key(point) {
                changes.insert(point.to_owned(), Value::Null);
            }
        }
    }
    edit_with_args(doc, eval, &request, &[])
}
