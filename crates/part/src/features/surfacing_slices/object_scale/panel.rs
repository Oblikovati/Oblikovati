// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Non-p Scale and Rotational Scale.
use super::{
    super::panel_parts::{RESET, choice, number, operation, quantity, shown_surfaces},
    ANGLE, AXIS_PLANE, DIVISIONS, FACTOR, KIND_AXIS_SCALE, KIND_ROTATIONAL_SCALE, NORMAL_AXES,
    PIVOT, PLANE, PLANES, ROTATE_PIVOT, SCALES, SOURCE, STEP,
};
use crate::{
    document::object_pivots::ObjectPivots,
    feature::surfacing_feature::SurfacingOperation,
    features::{
        field::picks,
        panel_input::{PanelInput, PanelRequest, fixed_point_text},
        spec::{open_section, prelude::*},
    },
    surfacing::object_placement::ObjectPlacement,
};
use serde_json::{Value, json};

pub(super) const OBJECTS: &str = "objects";
const AXIS_SCALES: [&str; 3] = ["scaleX", "scaleY", "scaleZ"];
const INPUT_TYPE: &str = "inputType";
const INPUT_TYPES: [&str; 2] = ["Scale", "Number Of Divisions"];
const MOST_DIVISIONS: u32 = 1000;

const fn factor(id: &'static str, label: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Unitless, "1")
}

const OBJECT_ROW: FieldBlueprint = picks(OBJECTS, "Objects", SelectorKind::Body, 1, None);
/// Without a picked pivot each object uses its own one.
const PIVOT_ROW: FieldBlueprint = picks(PIVOT, "Pivot", SelectorKind::Vertex, 0, Some(1));
/// An object can turn about another place than that of its scale.
const ROTATE_ROW: FieldBlueprint = picks(
    ROTATE_PIVOT,
    "Rotate Pivot",
    SelectorKind::Vertex,
    0,
    Some(1),
);

pub(super) const AXIS_SECTIONS: &[SectionBlueprint] = &[open_section(
    "scale_non_proportional",
    "Non-p Scale",
    &[
        OBJECT_ROW,
        factor(AXIS_SCALES[0], "Scale X"),
        factor(AXIS_SCALES[1], "Scale Y"),
        factor(AXIS_SCALES[2], "Scale Z"),
        picks(
            AXIS_PLANE,
            "Scale Axes",
            SelectorKind::WorkPlane,
            0,
            Some(1),
        ),
        PIVOT_ROW,
        RESET,
    ],
)];

pub(super) const ROTATIONAL_SECTIONS: &[SectionBlueprint] = &[open_section(
    "rotational_scale",
    "Rotational Scale Options",
    &[
        OBJECT_ROW,
        PIVOT_ROW,
        ROTATE_ROW,
        choice(INPUT_TYPE, "Type of Input", &INPUT_TYPES, INPUT_TYPES[0]),
        factor(FACTOR, "Scale Factor"),
        quantity(ANGLE, "Angle", Dimension::Angle, "0 deg"),
        quantity(DIVISIONS, "Divisions", Dimension::Unitless, "4"),
        choice(
            PLANE,
            "Plane",
            &[PLANES[0].0, PLANES[1].0, PLANES[2].0],
            PLANES[0].0,
        ),
        RESET,
    ],
)];

/// The number of divisions has an effect only when it is the type of input. The panel of a change
/// with two pivots shows the second one.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        DIVISIONS => values.get(INPUT_TYPE) == Some(&choice_value(INPUT_TYPES[1])),
        ROTATE_PIVOT => values.contains_key(ROTATE_PIVOT),
        _ => true,
    }
}

pub(super) fn axis_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let scales = AXIS_SCALES.map(|id| nonzero(input, id));
    let scales: Vec<String> = scales.into_iter().collect::<Result<_, _>>()?;
    let mut args = json!({ SCALES: scales });
    if !input.picks(AXIS_PLANE)?.is_empty() {
        args[AXIS_PLANE] = json!(input.work_plane_ref(AXIS_PLANE)?);
    }
    let objects = objects(input)?.into_iter();
    let made = objects.map(|object| PanelRequest::feature(KIND_AXIS_SCALE, with(&args, object)));
    first_and_rest(made.collect())
}

pub(super) fn rotational_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        FACTOR: nonzero(input, FACTOR)?,
        ANGLE: input.expression(ANGLE)?,
        PLANE: input.choice_as(PLANE, &PLANES)?,
    });
    let divisions = divisions(input)?;
    let mut made = Vec::new();
    for object in objects(input)? {
        // The copies read the object before the last request changes it.
        let steps = (1..divisions).chain([0]);
        made.extend(
            steps.map(|step| spiral_step(with_turn(&args, object.clone()), step, divisions)),
        );
    }
    first_and_rest(made)
}

/// Step 0 is the change of the object itself.
fn spiral_step(mut args: Value, step: u32, divisions: u32) -> PanelRequest {
    if step != 0 {
        (args[STEP], args[DIVISIONS]) = (json!(step), json!(divisions));
    }
    PanelRequest::feature(KIND_ROTATIONAL_SCALE, args)
}

fn nonzero(input: &mut PanelInput<'_>, id: &'static str) -> Result<String, DomainError> {
    match input.number(id)? == 0.0 {
        true => Err(input.refuse(id, "a scale that is not 0")),
        false => input.expression(id),
    }
}

/// One division is the object itself, without a copy.
fn divisions(input: &mut PanelInput<'_>) -> Result<u32, DomainError> {
    if input.choice(INPUT_TYPE)? == INPUT_TYPES[0] {
        input.not_applicable(&[DIVISIONS]);
        return Ok(1);
    }
    let number = input.count(DIVISIONS)?;
    match (2..=MOST_DIVISIONS).contains(&number) {
        true => Ok(number),
        false => Err(input.refuse(DIVISIONS, format!("a number from 2 to {MOST_DIVISIONS}"))),
    }
}

/// The pivots of each picked object: the picked ones, or its own ones.
pub(super) fn pivots(input: &mut PanelInput<'_>) -> Result<Vec<ObjectPivots>, DomainError> {
    let picked = input.points(PIVOT)?.pop().map(ObjectPivots::at);
    let turn = second_pivot(input)?;
    let indices = input.body_indices(OBJECTS)?.into_iter();
    let slots: Vec<_> = input.part.evaluation().ordered_body_slots().collect();
    let own = |index: usize| {
        let slot = slots.get(index).map(|(slot, _)| *slot);
        let own = slot.map(|slot| input.part.slot_pivots(input.doc, slot));
        own.unwrap_or_default()
    };
    let pivots = indices.map(|index| picked.unwrap_or_else(|| own(index)));
    let with_turn = |it: ObjectPivots| ObjectPivots {
        rotate: turn.unwrap_or(it.rotate),
        ..it
    };
    Ok(pivots.map(with_turn).collect())
}

fn second_pivot(input: &mut PanelInput<'_>) -> Result<Option<[f64; 3]>, DomainError> {
    if !input.values().contains_key(ROTATE_PIVOT) {
        input.not_applicable(&[ROTATE_PIVOT]);
        return Ok(None);
    }
    Ok(input.points(ROTATE_PIVOT)?.pop())
}

/// The reference and the pivots of each picked object.
fn objects(input: &mut PanelInput<'_>) -> Result<Vec<(String, ObjectPivots)>, DomainError> {
    input.required_picks(OBJECTS)?;
    let keys = input.body_keys(OBJECTS)?;
    Ok(keys.into_iter().zip(pivots(input)?).collect())
}

fn with(args: &Value, (key, pivots): (String, ObjectPivots)) -> Value {
    let mut args = args.clone();
    args[SOURCE] = json!({ "referenceKey": key });
    args[PIVOT] = json!(pivots.scale);
    args
}

/// A change of the size alone does not use the place of the turn.
fn with_turn(args: &Value, object: (String, ObjectPivots)) -> Value {
    let pivots = object.1;
    let mut args = with(args, object);
    if pivots.rotate != pivots.scale {
        args[ROTATE_PIVOT] = json!(pivots.rotate);
    }
    args
}

fn first_and_rest(mut made: Vec<PanelRequest>) -> Result<PanelRequest, DomainError> {
    let first = made.remove(0);
    Ok(first.and(made))
}

fn scaled(def: &PartFeatureDefinition) -> Option<(&ObjectPlacement, [f64; 3])> {
    match operation(def)? {
        SurfacingOperation::ScaledObject {
            placement, pivot, ..
        } => Some((placement, *pivot)),
        _ => None,
    }
}

pub(super) fn show_axis(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some((placement, pivot)) = scaled(def) else {
        return InitialPanelValues::new();
    };
    let mut values = shown_inputs(def, pivot);
    let scales = AXIS_SCALES.into_iter().zip(placement.scale);
    values.extend(scales.map(|(id, scale)| (id.to_owned(), number(scale))));
    if let Some(plane) = axis_plane(def) {
        values.insert(AXIS_PLANE.into(), sel_val(vec![plane]));
    }
    values
}

fn rotate_pivot(def: &PartFeatureDefinition) -> Option<[f64; 3]> {
    match operation(def)? {
        SurfacingOperation::ScaledObject { rotate_pivot, .. } => *rotate_pivot,
        _ => None,
    }
}

fn axis_plane(def: &PartFeatureDefinition) -> Option<String> {
    let SurfacingOperation::ScaledObject { axes, .. } = operation(def)? else {
        return None;
    };
    axes.as_ref().map(|axes| axes.plane.clone())
}

fn shown_inputs(def: &PartFeatureDefinition, pivot: [f64; 3]) -> InitialPanelValues {
    panel_map([
        (OBJECTS, shown_surfaces(def)),
        (PIVOT, sel_val(vec![fixed_point_text(pivot)])),
    ])
}

pub(super) fn show_rotational(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some((placement, pivot)) = scaled(def) else {
        return InitialPanelValues::new();
    };
    let plane = plane_of(placement);
    let normal = NORMAL_AXES[plane];
    let mut values = shown_inputs(def, pivot);
    values.extend(panel_map([
        (INPUT_TYPE, choice_value(INPUT_TYPES[0])),
        (FACTOR, number(placement.scale[(normal + 1) % 3])),
        (ANGLE, expr_val(placement.rotation[normal], "deg")),
        (PLANE, choice_value(PLANES[plane].0)),
    ]));
    if let Some(turn) = rotate_pivot(def) {
        let turn = sel_val(vec![fixed_point_text(turn)]);
        values.insert(ROTATE_PIVOT.into(), turn);
    }
    values
}

/// The plane of the change: its normal is the axis of the turn, and has the scale 1.
fn plane_of(placement: &ObjectPlacement) -> usize {
    let turns = |plane: &usize| placement.rotation[NORMAL_AXES[*plane]] != 0.0;
    let keeps = |plane: &usize| placement.scale[NORMAL_AXES[*plane]] == 1.0;
    let found = (0..PLANES.len()).find(turns);
    found.or_else(|| (0..PLANES.len()).find(keeps)).unwrap_or(0)
}
