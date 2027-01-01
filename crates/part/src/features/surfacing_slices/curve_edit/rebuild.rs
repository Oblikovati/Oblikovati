// SPDX-License-Identifier: GPL-2.0-only
//! Rebuild Curve: the operation "rebuild" of editCurve with a panel of its own (#4405).
use super::{
    super::{
        SurfacingSliceConfig, achieved,
        keep_source::{KEEP_ORIGINALS, keep_originals},
        panel_parts::quantity,
        surfacing_slice_spec,
    },
    KIND_EDIT_CURVE, REBUILD, apply_edit, fit, shown,
};
use crate::features::{
    field::one_pick,
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(crate) const COMMAND: &str = "Surface.RebuildCurve";

/// Reset keeps the selected curve.
const RESET: FieldBlueprint = FieldBlueprint::Button {
    id: "reset",
    label: "Reset",
    press: |values| values.retain(|_, value| matches!(value, PanelValue::Selection(_))),
};

const FIELDS: &[FieldBlueprint] = &[
    one_pick("curve", "Curve", SelectorKind::Edge),
    quantity("degree", "Degree", Dimension::Unitless, "3"),
    quantity("spans", "Spans", Dimension::Unitless, "4"),
    achieved::ROW,
    fit::PURPOSE_FIELD,
];

pub(crate) const REBUILD_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Rebuild Curve",
    tab: "Surface",
    category: "Modify",
    alias: "SRC",
    primary_word: "SURFREBUILDCURVE",
    aliases: &[],
    syntax: "SURFREBUILDCURVE (curve) [Degree|Spans]",
    prompt: "Select curve(s) to rebuild.",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: &[
        open_section("rebuild", "Curve", FIELDS),
        open_section("control", "Control Options", &[keep_originals(true), RESET]),
        fit::CONTROL,
    ],
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: show,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request: request,
});

/// The values of a rebuilt curve without the ones of the other operations.
fn show(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let mut values = shown::show(def, doc);
    let own = ["curve", "degree", "spans", KEEP_ORIGINALS];
    values.retain(|field, _| own.contains(&field.as_str()));
    values
}

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("curve")?;
    input.not_applicable(&[achieved::FIELD]);
    let (is_kept, name) = fit::read_options(input)?;
    let args = json!({
        "name": name,
        "curve": input.curves("curve")?.remove(0),
        "operation": REBUILD,
        "degree": input.count("degree")?,
        "spans": input.count("spans")?,
        KEEP_ORIGINALS: is_kept,
    });
    Ok(PanelRequest::feature(KIND_EDIT_CURVE, args))
}
