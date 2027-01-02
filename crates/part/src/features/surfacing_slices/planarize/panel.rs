// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Curve Planarize. Each projection reads its own fields.
use super::{
    super::{
        curve_input::shown_curve,
        keep_source::{KEEP_ORIGINALS, keep_originals, replaces_source},
        panel_parts::{RESET, choice, shown_reference, toggle},
    },
    KIND_PLANARIZE, NORMALS, PRINCIPAL_PLANES, PROJECTIONS,
    stored_plane::StoredPlane,
};
use crate::{
    feature::surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition},
    features::{
        field::{one_pick, picks},
        panel_input::{PanelInput, PanelRequest},
        shown_fields::missing_selection,
        spec::{open_section, prelude::*},
    },
};
use serde_json::json;

const PROJECTION: &str = "projection";
const PRINCIPAL: &str = "principalPlane";
const LOCK_ENDS: &str = "lockEnds";
/// `head` fills this field with the direction of the camera, thus the panel does not show it.
const VIEW: &str = "viewDirection";

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "planarize",
    "Curve Planarize Options",
    &[
        one_pick("curve", "Curve", SelectorKind::Curve),
        choice(
            PROJECTION,
            "Default Projection Plane",
            &[
                PROJECTIONS[0].0,
                PROJECTIONS[1].0,
                PROJECTIONS[2].0,
                PROJECTIONS[3].0,
            ],
            PROJECTIONS[0].0,
        ),
        choice(
            PRINCIPAL,
            "Principal Plane",
            &[
                PRINCIPAL_PLANES[0].0,
                PRINCIPAL_PLANES[1].0,
                PRINCIPAL_PLANES[2].0,
            ],
            PRINCIPAL_PLANES[0].0,
        ),
        picks("plane", "Plane", SelectorKind::WorkPlane, 0, Some(1)),
        FieldBlueprint::Text {
            id: VIEW,
            label: "View Direction",
            required: false,
        },
        toggle(LOCK_ENDS, "Lock Ends", true),
        keep_originals(true),
        RESET,
    ],
)];

fn projection(values: &InitialPanelValues) -> &'static str {
    let chosen = PROJECTIONS.iter().find(|(label, _)| {
        matches!(values.get(PROJECTION), Some(PanelValue::Choice(choice)) if choice == label)
    });
    chosen.unwrap_or(&PROJECTIONS[0]).1
}

/// True when the panel shows `field`.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        "plane" => projection(values) == "plane",
        _ => field != VIEW,
    }
}

/// The fields that have no effect for the chosen projection.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    match projection(values) {
        "best" => &[PRINCIPAL],
        "axis" => &[LOCK_ENDS],
        _ => &[PRINCIPAL, LOCK_ENDS],
    }
}

/// Why the panel cannot make the curve yet.
pub(crate) fn refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let needs_plane = field == "plane" && projection(values) == "plane";
    (needs_plane && missing_selection("plane", values)).then(|| "select a plane".into())
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("curve")?;
    let projection = input.choice_as(PROJECTION, &PROJECTIONS)?;
    let mut args = json!({
        "curve": input.curves("curve")?.remove(0),
        "projection": projection,
        "keepOriginals": input.toggle(KEEP_ORIGINALS)?,
    });
    input.not_applicable(&[PRINCIPAL, "plane", VIEW, LOCK_ENDS]);
    match projection {
        "best" => args[LOCK_ENDS] = json!(input.toggle(LOCK_ENDS)?),
        "axis" => args[PRINCIPAL] = json!(input.choice_as(PRINCIPAL, &PRINCIPAL_PLANES)?),
        "plane" => args["plane"] = json!(input.single_pick("plane")?),
        _ => args[VIEW] = json!(view_direction(input)?),
    }
    Ok(PanelRequest::feature(KIND_PLANARIZE, args))
}

fn view_direction(input: &mut PanelInput<'_>) -> Result<Vec<f64>, DomainError> {
    let text = input.note(VIEW)?.unwrap_or_default();
    let numbers = text.split(',').map(|part| part.trim().parse());
    numbers
        .collect::<Result<Vec<f64>, _>>()
        .map_err(|_| input.refuse(VIEW, "the direction of a view; choose View again"))
}

pub(super) fn show(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(flat) = def else {
        return InitialPanelValues::new();
    };
    let planes = flat.input_refs().face_refs.iter();
    let mut shown = panel_map([
        ("curve", shown_curve(def, 0)),
        (
            "plane",
            sel_val(planes.filter_map(shown_reference).collect()),
        ),
        (
            KEEP_ORIGINALS,
            PanelValue::Toggle(!replaces_source(flat, doc)),
        ),
    ]);
    shown.extend(shown_projection(flat));
    shown
}

fn shown_projection(flat: &SurfacingFeatureDefinition) -> InitialPanelValues {
    let Some(CurveEditRecipe::Planarize {
        plane_origin,
        plane_normal,
        lock_ends,
        from_view,
    }) = flat.curve_edit_recipe()
    else {
        return InitialPanelValues::new();
    };
    if !flat.input_refs().face_refs.is_empty() {
        return panel_map([(PROJECTION, choice_value("User Defined Plane"))]);
    }
    match (*plane_origin, *plane_normal) {
        (Some(origin), Some(normal)) => shown_stored(StoredPlane { origin, normal }),
        (_, None) => shown_best(*lock_ends),
        (_, Some(normal)) if *from_view => shown_view(normal),
        (_, Some(normal)) => shown_axis(normal),
    }
}

fn shown_stored(plane: StoredPlane) -> InitialPanelValues {
    panel_map([
        (PROJECTION, choice_value("User Defined Plane")),
        ("plane", sel_val(vec![plane.text()])),
    ])
}

fn shown_best(lock_ends: bool) -> InitialPanelValues {
    panel_map([
        (PROJECTION, choice_value("Best")),
        (LOCK_ENDS, PanelValue::Toggle(lock_ends)),
    ])
}

fn shown_view([x, y, z]: [f64; 3]) -> InitialPanelValues {
    panel_map([
        (PROJECTION, choice_value("View")),
        (VIEW, PanelValue::Text(format!("{x},{y},{z}"))),
    ])
}

fn shown_axis(normal: [f64; 3]) -> InitialPanelValues {
    let place = NORMALS.iter().position(|axis| *axis == normal);
    let label = place.map_or("", |place| PRINCIPAL_PLANES[place].0);
    panel_map([
        (PROJECTION, choice_value("Axis")),
        (PRINCIPAL, choice_value(label)),
    ])
}
