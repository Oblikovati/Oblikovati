// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Freeform Mirror and its request.
use super::{
    super::panel_parts::{quantity, shown_reference, shown_surfaces, surfaces, toggle},
    KIND_FREEFORM_MIRROR, PLANE, TOLERANCE, WELD, mirror_of,
};
use crate::features::{
    field::picks,
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "freeform_mirror",
    "Freeform Mirror",
    &[
        surfaces("Body", 1, 1),
        picks(PLANE, "Mirror Plane", SelectorKind::WorkPlane, 1, Some(1)),
        toggle(WELD, "Weld", true),
        quantity(TOLERANCE, "Weld Tolerance", Dimension::Length, "0.010 mm"),
    ],
)];

/// A mirror without a weld has no tolerance.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    field != TOLERANCE || values.get(WELD) != Some(&PanelValue::Toggle(false))
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("surfaces")?;
    let is_welded = input.toggle(WELD)?;
    let mut args = json!({
        "body": input.surfaces("surfaces")?.remove(0),
        PLANE: input.work_plane_ref(PLANE)?,
        WELD: is_welded,
    });
    match is_welded {
        true => args[TOLERANCE] = json!(input.expression(TOLERANCE)?),
        false => input.not_applicable(&[TOLERANCE]),
    }
    Ok(PanelRequest::feature(KIND_FREEFORM_MIRROR, args))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let (PartFeatureDefinition::Surfacing(cage), Some(mirror)) = (def, mirror_of(def)) else {
        return InitialPanelValues::new();
    };
    let plane = cage.input_refs().face_refs.iter();
    let mut shown = panel_map([
        ("surfaces", shown_surfaces(def)),
        (PLANE, sel_val(plane.filter_map(shown_reference).collect())),
        (WELD, PanelValue::Toggle(mirror.weld_cm.is_some())),
    ]);
    if let Some(tolerance) = mirror.weld_cm {
        shown.extend(panel_map([(TOLERANCE, expr_val(tolerance, "cm"))]));
    }
    shown
}
