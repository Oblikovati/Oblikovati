// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Project. Each vector option reads its own fields.
use super::{
    super::{
        curve_input::shown_curve,
        panel_parts::{RESET, choice, quantity, shown_surfaces, toggle},
    },
    CREATE, CURVE, KIND_PROJECT_CURVE, LIMIT, NEGATIVE, OUTPUTS, POSITIVE, SURFACE, VECTOR,
    VECTOR_OPTIONS, VECTORS, VIEW_DIRECTION,
};
use crate::{
    document::PartDocument,
    feature::surfacing_feature::{CurveProjection, ProjectionVector},
    features::{
        PartFeatureKind,
        field::{one_pick, picks},
        panel_input::{PanelInput, PanelRequest},
        shown_fields::missing_selection,
        spec::{open_section, prelude::*},
        wire_helpers::dto::format_axis_ref,
    },
};
use serde_json::{Value, json};

const REFRESH: &str = "refreshVector";
const RETAIN: &str = "retainVector";
const CREATE_VECTOR: &str = "createVector";
const UNDO: &str = "undoProjection";
const DEFAULT_VECTOR: usize = 3;
const DEFAULT_DISTANCE: &str = "100 mm";

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "project",
    "Project Control",
    &[
        one_pick(CURVE, "Curve", SelectorKind::Edge),
        one_pick(SURFACE, "Surface", SelectorKind::Face),
        choice(
            CREATE,
            "Create",
            &[OUTPUTS[0].0, OUTPUTS[1].0],
            OUTPUTS[0].0,
        ),
        choice(
            VECTOR_OPTIONS,
            "Vector Options",
            &[
                VECTORS[0].0,
                VECTORS[1].0,
                VECTORS[2].0,
                VECTORS[3].0,
                VECTORS[4].0,
                VECTORS[5].0,
            ],
            VECTORS[DEFAULT_VECTOR].0,
        ),
        // `head` fills this field with the direction of the camera, thus the panel hides it.
        FieldBlueprint::Text {
            id: VIEW_DIRECTION,
            label: "View Direction",
            required: false,
        },
        head_button(REFRESH, "Refresh Vector"),
        picks(VECTOR, "Vector", SelectorKind::Axis, 0, Some(1)),
        toggle(LIMIT, "Limit Projection", false),
        quantity(
            POSITIVE,
            "Positive Distance",
            Dimension::Length,
            DEFAULT_DISTANCE,
        ),
        quantity(
            NEGATIVE,
            "Negative Distance",
            Dimension::Length,
            DEFAULT_DISTANCE,
        ),
        // These are not for each projection, thus the fields come first.
        head_button(RETAIN, "Retain Vector"),
        head_button(CREATE_VECTOR, "Create Vector"),
        RESET,
        head_button(UNDO, "Undo"),
    ],
)];

/// A button for the camera, the scene or the history, which only `head` has.
const fn head_button(id: &'static str, label: &'static str) -> FieldBlueprint {
    FieldBlueprint::Button {
        id,
        label,
        press: |_| (),
    }
}

fn vector_option(values: &InitialPanelValues) -> &'static str {
    let chosen = VECTORS.iter().find(|(label, _)| {
        matches!(values.get(VECTOR_OPTIONS), Some(PanelValue::Choice(choice)) if choice == label)
    });
    chosen.unwrap_or(&VECTORS[DEFAULT_VECTOR]).1
}

/// True when the panel shows `field`.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        VECTOR => vector_option(values) == "picked",
        _ => field != VIEW_DIRECTION,
    }
}

/// The fields that have no effect for the other values.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    let is_limited = values.get(LIMIT) == Some(&PanelValue::Toggle(true));
    match (vector_option(values), is_limited) {
        ("normal", _) => &[REFRESH, RETAIN, CREATE_VECTOR, LIMIT, POSITIVE, NEGATIVE],
        ("view", false) => &[POSITIVE, NEGATIVE],
        ("view", true) => &[],
        // The axis is a vector object already.
        ("picked", false) => &[REFRESH, CREATE_VECTOR, POSITIVE, NEGATIVE],
        ("picked", true) => &[REFRESH, CREATE_VECTOR],
        (_, false) => &[REFRESH, POSITIVE, NEGATIVE],
        (_, true) => &[REFRESH],
    }
}

/// Why the panel cannot project the curve yet.
pub(crate) fn refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let needs_axis = field == VECTOR && vector_option(values) == "picked";
    (needs_axis && missing_selection(VECTOR, values)).then(|| "select an axis".into())
}

impl PartDocument {
    /// True when the last feature is a projection of this tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(!part.ends_with_projection());
    /// ```
    pub fn ends_with_projection(&self) -> bool {
        let last = self.features().features().last();
        let kind = last.and_then(|feature| PartFeatureKind::from_definition(feature.definition()));
        kind == Some(PartFeatureKind::ProjectCurve)
    }
}

/// `x`, `y` and `z` on the command line choose the direction of an axis.
pub(crate) fn take_word(word: &str, values: &mut InitialPanelValues) -> bool {
    let axes = VECTORS[..3].iter();
    let axis = axes
        .clone()
        .find(|(_, axis)| word.eq_ignore_ascii_case(axis));
    if let Some((label, _)) = axis {
        values.insert(VECTOR_OPTIONS.into(), choice_value(label));
    }
    axis.is_some()
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick(CURVE)?;
    input.single_pick(SURFACE)?;
    let option = input.choice_as(VECTOR_OPTIONS, &VECTORS)?;
    let mut args = json!({
        "curve": input.curves(CURVE)?.remove(0),
        "surface": input.surfaces(SURFACE)?.remove(0),
        "create": input.choice_as(CREATE, &OUTPUTS)?,
        "vectorOptions": option,
    });
    input.not_applicable(&[VIEW_DIRECTION, VECTOR, LIMIT, POSITIVE, NEGATIVE]);
    if option != "normal" {
        add_direction(input, option, &mut args)?;
        add_limits(input, &mut args)?;
    }
    Ok(PanelRequest::feature(KIND_PROJECT_CURVE, args))
}

fn add_direction(
    input: &mut PanelInput<'_>,
    option: &str,
    args: &mut Value,
) -> Result<(), DomainError> {
    match option {
        "view" => args[VIEW_DIRECTION] = json!(view_direction(input)?),
        "picked" => args[VECTOR] = json!(input.single_pick(VECTOR)?),
        // A principal direction keeps the axis, thus the user can go back to it.
        _ => args[VECTOR] = json!(input.picks(VECTOR)?.first()),
    }
    Ok(())
}

fn add_limits(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    if input.toggle(LIMIT)? {
        args[LIMIT] = json!(true);
        args[POSITIVE] = json!(input.expression(POSITIVE)?);
        args[NEGATIVE] = json!(input.expression(NEGATIVE)?);
    }
    Ok(())
}

/// The field holds the direction to the eye; the projection goes from the eye into the view.
fn view_direction(input: &mut PanelInput<'_>) -> Result<Vec<f64>, DomainError> {
    let text = input.note(VIEW_DIRECTION)?.unwrap_or_default();
    let numbers = text.split(',').map(|part| part.trim().parse::<f64>());
    numbers
        .map(|number| number.map(|part| -part))
        .collect::<Result<Vec<f64>, _>>()
        .map_err(|_| input.refuse(VIEW_DIRECTION, "the direction of a view; choose View again"))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let projection = match def {
        PartFeatureDefinition::Surfacing(made) => made.curve_projection(),
        _ => None,
    };
    projection.map_or_else(InitialPanelValues::new, |made| shown_projection(def, made))
}

fn shown_projection(
    def: &PartFeatureDefinition,
    projection: &CurveProjection,
) -> InitialPanelValues {
    let vector = shown_vector(projection.vector);
    let output = &OUTPUTS[usize::from(!projection.on_surface)];
    let mut shown = panel_map([
        (CURVE, shown_curve(def, 0)),
        (SURFACE, shown_surfaces(def)),
        (CREATE, choice_value(output.0)),
        (VECTOR_OPTIONS, choice_value(vector)),
        (LIMIT, PanelValue::Toggle(projection.limits.is_some())),
    ]);
    shown.extend(shown_direction(projection));
    shown.extend(shown_limits(projection.limits));
    shown
}

fn shown_limits(limits: Option<[f64; 2]>) -> InitialPanelValues {
    let fields = [POSITIVE, NEGATIVE].into_iter();
    let shown = fields.zip(limits.into_iter().flatten());
    shown
        .map(|(field, limit)| (field.to_owned(), expr_val(limit, "cm")))
        .collect()
}

fn shown_vector(vector: ProjectionVector) -> &'static str {
    let place = match vector {
        ProjectionVector::X => 0,
        ProjectionVector::Y => 1,
        ProjectionVector::Z => 2,
        ProjectionVector::View(_) => 3,
        ProjectionVector::Picked => 4,
        ProjectionVector::Normal => 5,
    };
    VECTORS[place].0
}

/// The selected axis, and the direction that the view had.
fn shown_direction(projection: &CurveProjection) -> InitialPanelValues {
    let axis = projection.picked.map(format_axis_ref);
    let mut shown = panel_map([(VECTOR, sel_val(axis.into_iter().collect()))]);
    if let ProjectionVector::View(direction) = projection.vector {
        let [x, y, z] = direction.map(|part| -part);
        let text = PanelValue::Text(format!("{x},{y},{z}"));
        shown.extend(panel_map([(VIEW_DIRECTION, text)]));
    }
    shown
}
