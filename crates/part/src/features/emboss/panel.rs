// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Emboss panel, and its `features.add` request.
use crate::features::{
    field::{choice, one_pick, quantity, size, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

/// This mode starts at the plane of the sketch, thus it has no face to follow.
pub(crate) const FROM_PLANE: &str = "FromPlane";

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "emboss",
    "Emboss",
    &[
        one_pick("profile", "Profile", SelectorKind::Profile),
        size("depth", "Depth", Dimension::Length, "1 mm"),
        choice(
            "mode",
            "Mode",
            &["EmbossFromFace", "EngraveFromFace", FROM_PLANE],
            "EmbossFromFace",
        ),
        toggle("flip", "Flip Direction", false),
        quantity("taper", "Taper", Dimension::Angle, "0 deg"),
        toggle("wrap", "Wrap to Face", false),
        one_pick("wrap_face", "Face", SelectorKind::Face),
    ],
)];

const EMBOSS_MODES: &[(&str, &str)] = &[
    ("EmbossFromFace", "fromFace"),
    ("EngraveFromFace", "engraveFromFace"),
    (FROM_PLANE, "fromPlane"),
];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, source, number) = input.profile_or_text("profile")?;
    let mut args = json!({
        "sketchIndex": sketch.index,
        "depth": input.expression("depth")?,
        "type": input.choice_as("mode", EMBOSS_MODES)?,
        "flipDirection": input.toggle("flip")?,
        "taper": input.nonzero_expression("taper")?,
    });
    args[source] = json!(number);
    input.not_applicable(&["wrap", "wrap_face"]);
    if input.choice("mode")? != FROM_PLANE && input.toggle("wrap")? {
        args["wrapToFace"] = json!(input.faces("wrap_face")?.remove(0));
    }
    Ok(PanelRequest::feature(featureargs::KIND_EMBOSS, args))
}
