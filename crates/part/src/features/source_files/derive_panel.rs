// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Derive`: the panel of a derived part (#4424).
use super::{KIND_DERIVE, derive};
use crate::{
    feature::derived_part::DeriveStyle,
    features::{
        field::{choice, picks, size, toggle},
        panel_input::{PanelInput, PanelRequest},
        panel_values::choice_value,
        shown_fields::missing_selection,
        spec::{open_section, prelude::*},
    },
};
use serde_json::json;

/// The field with the path of the source file.
pub(super) const SOURCE: &str = "source";
const PLANE: &str = "plane";
const PLANE_LABEL: &str = "Mirror Plane";
pub(crate) const COMMAND: &str = "Create.Derive";

const SECTIONS: &[SectionBlueprint] = &[
    open_section(
        "objects",
        "Objects",
        &[
            FieldBlueprint::Text {
                id: SOURCE,
                label: "Source Part File",
                required: true,
            },
            choice(
                "style",
                "Derive Style",
                &["SingleSolid", "MaintainSolids"],
                "SingleSolid",
            ),
            toggle("include_bodies", "Solid Bodies", true),
            toggle("include_sketches", "Sketches", false),
            toggle("include_work", "Work Geometry", false),
            toggle("include_parameters", "Parameters", false),
        ],
    ),
    open_section(
        "options",
        "Options",
        &[
            size("scale", "Scale Factor", Dimension::Unitless, "1"),
            toggle("mirror", "Mirror Part", false),
            picks(PLANE, PLANE_LABEL, SelectorKind::WorkPlane, 0, Some(1)),
        ],
    ),
    open_section(
        "representation",
        "Representation",
        &[
            choice("model_state", "Model State", &["[Primary]"], "[Primary]"),
            choice("design_view", "Design View", &["[Primary]"], "[Primary]"),
        ],
    ),
];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: COMMAND,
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

const INFO_FIELDS: &[&str] = &[
    "include_bodies",
    "include_sketches",
    "include_work",
    "include_parameters",
    "model_state",
    "design_view",
];

fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(INFO_FIELDS);
    let mut args = json!({
        "sourcePath": input.text(SOURCE)?,
        "style": input.choice("style")?,
        "scale": input.number("scale")?,
    });
    if input.toggle("mirror")? {
        args["mirror"] = json!(true);
        args[derive::MIRROR_PLANE] = json!(input.work_plane_ref(PLANE)?);
    } else {
        input.not_applicable(&[PLANE]);
    }
    Ok(PanelRequest::feature(KIND_DERIVE, args))
}

/// The panel shows the plane only for a mirrored part.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    field != PLANE || values.get("mirror") == Some(&PanelValue::Toggle(true))
}

/// The panel cannot make a mirrored part without a plane.
pub(crate) fn missing_plane(field: &str, values: &InitialPanelValues) -> Option<String> {
    let is_necessary = field == PLANE && is_shown(field, values);
    let missing = is_necessary && missing_selection(field, values);
    missing.then(|| format!("{PLANE_LABEL}: Select an origin plane or a work plane, got 0 of 1"))
}

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::DerivedPart(derived) = def else {
        return InitialPanelValues::new();
    };
    let plane = derived.mirror_plane().map(derive::plane_ref);
    let style = match derived.style() {
        DeriveStyle::MaintainSolids => "MaintainSolids",
        _ => "SingleSolid",
    };
    panel_map([
        (SOURCE, PanelValue::Text(derived.source_path().into())),
        ("style", choice_value(style)),
        ("scale", PanelValue::Expression(derived.scale().to_string())),
        ("mirror", PanelValue::Toggle(plane.is_some())),
        (PLANE, sel_val(plane.into_iter().collect())),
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
