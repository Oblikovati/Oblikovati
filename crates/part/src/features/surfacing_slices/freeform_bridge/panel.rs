// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Freeform Bridge and its request.
use super::{
    super::{freeform_edits::parts::CagePart, panel_parts::number},
    FACES, KIND_FREEFORM_BRIDGE, SIDES, TWISTS, bridge_of,
};
use crate::features::{
    field::{picks, quantity},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "freeform_bridge",
    "Freeform Bridge",
    &[
        picks(SIDES[0], "Side1", SelectorKind::Face, 1, None),
        picks(SIDES[1], "Side2", SelectorKind::Face, 1, None),
        quantity(FACES, "Faces", Dimension::Unitless, "2"),
        quantity(TWISTS, "Twists", Dimension::Unitless, "0"),
    ],
)];

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let first = CagePart::Face.picked(input, SIDES[0])?;
    let second = CagePart::Face.picked(input, SIDES[1])?;
    if first.0 != second.0 {
        return Err(input.refuse(SIDES[1], format!("faces of the body {}", first.0)));
    }
    let args = json!({
        "body": format!("#{}", first.0),
        SIDES[0]: first.1,
        SIDES[1]: second.1,
        FACES: input.count(FACES)?,
        TWISTS: input.number(TWISTS)?,
    });
    Ok(PanelRequest::feature(KIND_FREEFORM_BRIDGE, args))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let (PartFeatureDefinition::Surfacing(cage), Some(bridge)) = (def, bridge_of(def)) else {
        return InitialPanelValues::new();
    };
    let side = |faces: &[usize]| CagePart::Face.shown(cage, faces);
    panel_map([
        (SIDES[0], side(&bridge.sides[0])),
        (SIDES[1], side(&bridge.sides[1])),
        (FACES, number(bridge.rows as f64)),
        (TWISTS, number(bridge.twists)),
    ])
}
