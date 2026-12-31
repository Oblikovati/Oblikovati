// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Duplicate Object and Duplicate Mirror.
use super::{
    super::panel_parts::{
        choice, number, operation, quantity, shown_choice, shown_surfaces, toggle,
    },
    GEOMETRIES, GEOMETRY, KIND_OBJECT_COPY, KIND_OBJECT_MIRROR, MIRROR_PLANE, NORMALS,
    PLANE_NORMALS, PLANES, ROTATION, SCALE, SOURCE, STORED, TIMES, TRANSLATION,
    clipboard::source_name,
    names::CopyNames,
    wire_add::normals_name,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        arg_schema::FEATURE_NAME,
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
    surfacing::object_placement::ObjectPlacement,
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use serde_json::{Value, json};

const OBJECTS: &str = "objects";
const NUMBER: &str = "number";
const KEEP_NORMALS: &str = "keepNormals";
const MOST_COPIES: u32 = 1000;
/// The start of the item for the geometry that an edited copy keeps.
const STORED_ITEM: &str = "stored:";
const TRANSLATIONS: [&str; 3] = ["translationX", "translationY", "translationZ"];
const ROTATIONS: [&str; 3] = ["rotationX", "rotationY", "rotationZ"];
const SCALES: [&str; 3] = ["scaleX", "scaleY", "scaleZ"];

/// Panel text and API name. The first one is the default.
const NORMAL_CHANGES: [(&str, &str); 3] = [
    ("Swap U And V Directions", "swapUv"),
    ("Reverse U Direction", "reverseU"),
    ("Reverse V Direction", "reverseV"),
];

const fn length(id: &'static str, label: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Length, "0 mm")
}

const fn angle(id: &'static str, label: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Angle, "0 deg")
}

const fn factor(id: &'static str, label: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Unitless, "1")
}

pub(super) const COPY_SECTIONS: &[SectionBlueprint] = &[open_section(
    "duplicate_object",
    "Duplicate Object Control",
    &[
        picks(OBJECTS, "Objects", SelectorKind::Body, 1, None),
        quantity(NUMBER, "Number", Dimension::Unitless, "1"),
        length(TRANSLATIONS[0], "Translation X"),
        length(TRANSLATIONS[1], "Translation Y"),
        length(TRANSLATIONS[2], "Translation Z"),
        angle(ROTATIONS[0], "Rotation X"),
        angle(ROTATIONS[1], "Rotation Y"),
        angle(ROTATIONS[2], "Rotation Z"),
        factor(SCALES[0], "Scaling X"),
        factor(SCALES[1], "Scaling Y"),
        factor(SCALES[2], "Scaling Z"),
        choice(
            GEOMETRY,
            "Geometry Type",
            &[GEOMETRIES[0].0, GEOMETRIES[1].0],
            GEOMETRIES[0].0,
        ),
    ],
)];

pub(super) const MIRROR_SECTIONS: &[SectionBlueprint] = &[open_section(
    "duplicate_mirror",
    "Mirror Options",
    &[
        picks(OBJECTS, "Objects", SelectorKind::Body, 1, None),
        choice(
            MIRROR_PLANE,
            "Mirror Across",
            &[PLANES[0].0, PLANES[1].0, PLANES[2].0],
            PLANES[0].0,
        ),
        toggle(KEEP_NORMALS, "Keep Surface Normals", false),
        choice(
            NORMALS,
            "Directions",
            &[
                NORMAL_CHANGES[0].0,
                NORMAL_CHANGES[1].0,
                NORMAL_CHANGES[2].0,
            ],
            NORMAL_CHANGES[0].0,
        ),
    ],
)];

/// The change of U and V has an effect only when the normals stay outside.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    field != NORMALS || values.get(KEEP_NORMALS) == Some(&PanelValue::Toggle(true))
}

pub(super) fn copy_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let number = input.count(NUMBER)?;
    if number > MOST_COPIES {
        return Err(input.refuse(NUMBER, format!("a number from 1 to {MOST_COPIES}")));
    }
    let args = json!({
        TRANSLATION: expressions(input, TRANSLATIONS)?,
        ROTATION: expressions(input, ROTATIONS)?,
        SCALE: expressions(input, SCALES)?,
        GEOMETRY: input.choice_as(GEOMETRY, &GEOMETRIES)?,
    });
    for id in SCALES {
        if input.number(id)? == 0.0 {
            return Err(input.refuse(id, "a scale that is not 0"));
        }
    }
    let numbered = |times| with(&args, TIMES, json!(times));
    let steps: Vec<Value> = (1..=number).map(numbered).collect();
    requests(input, KIND_OBJECT_COPY, &steps)
}

pub(super) fn mirror_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let plane = input.choice_as(MIRROR_PLANE, &PLANES)?;
    let change = input.choice_as(NORMALS, &NORMAL_CHANGES)?;
    let keeps = input.toggle(KEEP_NORMALS)?;
    let args = json!({ MIRROR_PLANE: plane, NORMALS: keeps.then_some(change) });
    requests(input, KIND_OBJECT_MIRROR, &[args])
}

fn expressions(
    input: &mut PanelInput<'_>,
    ids: [&'static str; 3],
) -> Result<Vec<String>, DomainError> {
    ids.into_iter().map(|id| input.expression(id)).collect()
}

fn with(args: &Value, key: &str, value: Value) -> Value {
    let mut args = args.clone();
    args[key] = value;
    args
}

/// One feature for each object and each of the `steps`.
fn requests(
    input: &mut PanelInput<'_>,
    kind: &str,
    steps: &[Value],
) -> Result<PanelRequest, DomainError> {
    let mut names = CopyNames::of(input.doc);
    let mut made = Vec::new();
    for (key, source, name) in sources(input)? {
        made.extend(steps.iter().map(|step| {
            let args = with(step, key, source.clone());
            PanelRequest::feature(kind, with(&args, FEATURE_NAME, json!(names.next(&name))))
        }));
    }
    let first = made.remove(0);
    Ok(first.and(made))
}

/// The argument of each selected object with its value, and the name of the object.
fn sources(input: &mut PanelInput<'_>) -> Result<Vec<(&'static str, Value, String)>, DomainError> {
    let items = input.required_picks(OBJECTS)?;
    let stored = items
        .first()
        .and_then(|item| item.strip_prefix(STORED_ITEM));
    if let Some(id) = stored.and_then(|id| id.parse::<u64>().ok()) {
        return Ok(vec![(STORED, json!(id), "Copy".into())]);
    }
    let keys = input.body_keys(OBJECTS)?;
    let named = keys.into_iter().map(|reference_key| {
        let selector = SurfacingEntityRef {
            reference_key,
            ..Default::default()
        };
        let name = source_name((input.doc, input.part), &selector)?;
        Ok((SOURCE, json!(selector), name))
    });
    named.collect()
}

pub(super) fn show_copy(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::PlacedCopy { placement, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    let instance = is_instance(def);
    let mut values = panel_map([
        (OBJECTS, shown_source(def, doc)),
        (NUMBER, number(1.0)),
        (GEOMETRY, choice_value(GEOMETRIES[usize::from(instance)].0)),
    ]);
    values.extend(shown_place(placement));
    values
}

fn shown_place(placement: &ObjectPlacement) -> impl Iterator<Item = (String, PanelValue)> {
    let rows = [
        (TRANSLATIONS, placement.translation, "cm"),
        (ROTATIONS, placement.rotation, "deg"),
        (SCALES, placement.scale, ""),
    ];
    rows.into_iter().flat_map(|(ids, values, unit)| {
        let shown = ids.into_iter().zip(values);
        shown.map(move |(id, value)| (id.to_owned(), expr_val(value, unit)))
    })
}

pub(super) fn show_mirror(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::PlacedCopy { placement, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    let Some(mirror) = &placement.mirror else {
        return InitialPanelValues::new();
    };
    let mut values = panel_map([
        (OBJECTS, shown_source(def, doc)),
        (MIRROR_PLANE, choice_value(plane_name(mirror.plane.normal))),
        (KEEP_NORMALS, PanelValue::Toggle(mirror.normals.is_some())),
    ]);
    if mirror.normals.is_some() {
        let name = normals_name(mirror.normals);
        values.insert(NORMALS.into(), shown_choice(&NORMAL_CHANGES, name));
    }
    values
}

/// The panel text of the origin plane with this normal.
fn plane_name(normal: [f64; 3]) -> &'static str {
    let mut planes = PLANES.iter().zip(PLANE_NORMALS);
    let found = planes.find(|(_, it)| *it == normal);
    found.map_or("", |(plane, _)| plane.0)
}

fn is_instance(def: &PartFeatureDefinition) -> bool {
    matches!(def, PartFeatureDefinition::Surfacing(copy) if copy.is_instance())
}

/// The source of an instance, or the geometry that a copy keeps. Two copies with one definition
/// have one geometry, thus the first of them is correct for both.
fn shown_source(def: &PartFeatureDefinition, doc: &PartDocument) -> PanelValue {
    if is_instance(def) {
        return shown_surfaces(def);
    }
    let mut features = doc.features().features().iter();
    let own = features.find(|it| it.definition() == def);
    sel_val(
        own.map(|it| format!("{STORED_ITEM}{}", it.id().0))
            .into_iter()
            .collect(),
    )
}
