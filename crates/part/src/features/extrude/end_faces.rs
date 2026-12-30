// SPDX-License-Identifier: GPL-2.0-only
//! The options of the Extrude panel for the faces where the extrusion starts and ends (#4432).
use super::ends;
use crate::{
    feature::sketch_prism::{CurvedEnd, EndFaceUse, SketchPrismDefinition},
    features::{
        field::toggle,
        panel_input::PanelInput,
        spec::{FieldBlueprint, InitialPanelValues, panel_map},
        wire_helpers::{json_bool, wire_err},
    },
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use serde_json::{Map, Value, json};

const EXTEND: &str = "extend_face";
const ALTERNATE: &str = "alternate_solution";
const CURVED: &str = "curved_end";
const EXTEND_ARG: &str = "extendFace";
const ALTERNATE_ARG: &str = "alternateSolution";
const FACE_FIELDS: [&str; 3] = ["from_face", "to_face", "to_face2"];

/// Without it, a face that does not cover all of the profile cannot end the extrusion.
pub(super) const EXTEND_FIELD: FieldBlueprint = toggle(EXTEND, "Extend Face", true);
/// On, the extrusion ends at the nearer side of a curved face, and else at the farther side.
pub(super) const ALTERNATE_FIELD: FieldBlueprint = toggle(ALTERNATE, "Alternate Solution", true);
/// The panel never shows this. The window sets it, because the values do not tell the shape of a
/// face.
pub(super) const CURVED_FIELD: FieldBlueprint = toggle(CURVED, "Curved End", false);

pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        EXTEND => uses_a_face(values),
        ALTERNATE => uses_a_face(values) && values.get(CURVED) == Some(&PanelValue::Toggle(true)),
        CURVED => false,
        _ => true,
    }
}

fn uses_a_face(values: &InitialPanelValues) -> bool {
    let has_face = |field: &&str| match values.get(*field) {
        Some(PanelValue::Selection(items)) => items.iter().any(|item| item.starts_with("face:")),
        _ => false,
    };
    let mut shown = FACE_FIELDS.iter().filter(|it| ends::is_shown(it, values));
    shown.any(has_face)
}

/// The arguments for the options that the panel shows.
pub(super) fn arguments(input: &mut PanelInput<'_>) -> Result<Map<String, Value>, DomainError> {
    input.not_applicable(&[EXTEND, ALTERNATE, CURVED]);
    let mut args = Map::new();
    if is_shown(EXTEND, input.values()) && !input.toggle(EXTEND)? {
        args.insert(EXTEND_ARG.into(), json!(false));
    }
    if is_shown(ALTERNATE, input.values()) {
        args.insert(ALTERNATE_ARG.into(), json!(input.toggle(ALTERNATE)?));
    }
    Ok(args)
}

/// Add the options in `args` to the extrusion.
pub(super) fn with_end_faces(
    prism: SketchPrismDefinition,
    args: &Value,
) -> Result<SketchPrismDefinition, DomainError> {
    let curved = json_bool(args, ALTERNATE_ARG).map(|is_nearer| match is_nearer {
        true => CurvedEnd::Nearer,
        false => CurvedEnd::Farther,
    });
    let end_faces = EndFaceUse {
        own_border: json_bool(args, EXTEND_ARG) == Some(false),
        curved,
    };
    let prism = prism.with_end_faces(end_faces);
    prism.map_err(|cause| wire_err(format!("extrude {EXTEND_ARG} or {ALTERNATE_ARG}"), cause))
}

/// The values of the options for an existing extrusion.
pub(super) fn shown(prism: &SketchPrismDefinition) -> InitialPanelValues {
    let EndFaceUse { own_border, curved } = prism.end_faces();
    panel_map([
        (EXTEND, PanelValue::Toggle(!own_border)),
        (CURVED, PanelValue::Toggle(curved.is_some())),
        (
            ALTERNATE,
            PanelValue::Toggle(curved != Some(CurvedEnd::Farther)),
        ),
    ])
}
