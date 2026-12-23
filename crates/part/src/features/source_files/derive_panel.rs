// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Derive`: the panel of a derived part (#4424).
use super::{KIND_DERIVE, derive};
use crate::features::{
    field::{choice, size, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

/// The field with the path of the source file.
pub(super) const SOURCE: &str = "source";

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "derive",
    "Derived Part",
    &[
        FieldBlueprint::Text {
            id: SOURCE,
            label: "Source Part File",
            required: true,
        },
        size("scale", "Scale Factor", Dimension::Unitless, "1"),
        toggle("mirror", "Mirror Part", false),
        choice("plane", "Mirror Plane", &["XY", "YZ", "XZ"], "XY"),
    ],
)];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Create.Derive",
    label: "Derive",
    alias: "DRV",
    primary_word: "DERIVE",
    aliases: &[],
    syntax: "DERIVE (file)",
    prompt: "Enter the path of the Part to derive from",
    options: &[],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request,
});

fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = json!({
        "sourcePath": input.text(SOURCE)?,
        "scale": input.number("scale")?,
    });
    let plane = input.choice("plane")?;
    if input.toggle("mirror")? {
        args["mirror"] = json!(true);
        args["mirrorPlane"] = json!(plane);
    }
    Ok(PanelRequest::feature(KIND_DERIVE, args))
}

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::DerivedPart(derived) = def else {
        return InitialPanelValues::new();
    };
    let shown = derive::args(&derived.recipe());
    let plane = shown["mirrorPlane"].as_str();
    panel_map([
        (SOURCE, PanelValue::Text(derived.source_path().into())),
        ("scale", PanelValue::Expression(derived.scale().to_string())),
        ("mirror", PanelValue::Toggle(plane.is_some())),
        ("plane", choice_value(plane.unwrap_or("XY"))),
    ])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let edited = super::edit(doc, eval, def, request);
    edited.unwrap_or_else(|| Err(wire_err(KIND_DERIVE, "a derived part feature")))
}
