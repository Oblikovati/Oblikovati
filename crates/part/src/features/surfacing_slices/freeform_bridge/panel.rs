// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Freeform Bridge and its request.
use super::{super::panel_parts::number, FACES, KIND_FREEFORM_BRIDGE, SIDES, TWISTS, bridge_of};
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
    let first = cage_faces(input, SIDES[0])?;
    let second = cage_faces(input, SIDES[1])?;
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

/// The feature and the face numbers of selected cage faces, all of one body.
fn cage_faces(
    input: &mut PanelInput<'_>,
    side: &'static str,
) -> Result<(u64, Vec<usize>), DomainError> {
    let picked = input.required_picks(side)?;
    let faces: Option<Vec<_>> = picked.iter().map(|item| cage_face(item)).collect();
    let owner = faces.as_ref().and_then(|faces| Some(faces.first()?.0));
    match (faces, owner) {
        (Some(faces), Some(id)) if faces.iter().all(|face| face.0 == id) => {
            Ok((id, faces.into_iter().map(|face| face.1).collect()))
        }
        _ => Err(input.refuse(side, "freeform/<feature>/face/<number> of one body")),
    }
}

fn cage_face(item: &str) -> Option<(u64, usize)> {
    let (id, face) = item.strip_prefix("freeform/")?.split_once("/face/")?;
    Some((id.parse().ok()?, face.parse().ok()?))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let (PartFeatureDefinition::Surfacing(cage), Some(bridge)) = (def, bridge_of(def)) else {
        return InitialPanelValues::new();
    };
    let body = cage.input_refs().body_refs.first();
    let id = body.and_then(|body| body.bound_feature_id());
    let side = |faces: &[usize]| {
        let id = id.map_or(0, |id| id.0);
        let named = faces
            .iter()
            .map(|face| format!("freeform/{id}/face/{face}"));
        sel_val(named.collect())
    };
    panel_map([
        (SIDES[0], side(&bridge.sides[0])),
        (SIDES[1], side(&bridge.sides[1])),
        (FACES, number(bridge.rows as f64)),
        (TWISTS, number(bridge.twists)),
    ])
}
