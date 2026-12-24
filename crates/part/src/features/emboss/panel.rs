// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Emboss panel, and its `features.add` request.
use crate::features::{
    field::{choice, one_pick, quantity, size, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "emboss",
    "Emboss",
    &[
        one_pick("profile", "Profile", SelectorKind::Profile),
        size("depth", "Depth", Dimension::Length, "1 mm"),
        choice(
            "mode",
            "Mode",
            &["EmbossFromFace", "EngraveFromFace", "FromPlane"],
            "EmbossFromFace",
        ),
        toggle("flip", "Flip Direction", false),
        quantity("taper", "Taper", Dimension::Angle, "0 deg"),
    ],
)];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, source, number) = input.profile_or_text("profile")?;
    let modes = [
        ("EmbossFromFace", "fromFace"),
        ("EngraveFromFace", "engraveFromFace"),
        ("FromPlane", "fromPlane"),
    ];
    let mut args = json!({
        "sketchIndex": sketch.index,
        "depth": input.expression("depth")?,
        "type": input.choice_as("mode", &modes)?,
        "flipDirection": input.toggle("flip")?,
        "taper": input.nonzero_expression("taper")?,
    });
    args[source] = json!(number);
    Ok(PanelRequest::feature(featureargs::KIND_EMBOSS, args))
}
