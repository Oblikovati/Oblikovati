// SPDX-License-Identifier: GPL-2.0-only
//! Rebuild Curve: the operation "rebuild" of editCurve with a panel of its own (#4405).
use super::{
    super::{
        SurfacingSliceConfig, achieved,
        keep_source::{KEEP_ORIGINALS, keep_originals},
        panel_parts::quantity,
        surfacing_slice_spec,
    },
    KIND_EDIT_CURVE, REBUILD, apply_edit, edited_curve, fit, refit, shown,
};
use crate::feature::surfacing_feature::CurveEditRecipe;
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
    refit::TYPE_FIELD,
    refit::REFERENCE_FIELD,
    one_pick("curve", "Curve", SelectorKind::Curve),
    refit::CHANGE_DEGREE,
    quantity("degree", "Degree", Dimension::Unitless, "3"),
    quantity("spans", "Spans", Dimension::Unitless, "4"),
    refit::LIMIT_FIELDS[0],
    refit::LIMIT_FIELDS[1],
    refit::LIMIT_FIELDS[2],
    refit::CV_FIELDS[0],
    refit::CV_FIELDS[1],
    refit::TOLERANCE_FIELD,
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
        open_section(
            "control",
            "Control Options",
            &[refit::SMOOTHING, keep_originals(true), RESET],
        ),
        fit::CONTROL,
    ],
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: show,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request: request,
});

/// The command words of the ribbon give this panel two tools.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match fit::is_fit(values) {
        true => !refit::is_own(field) && fit::is_shown(field, values),
        false => fit::is_shown(field, values) && refit::is_shown(field, values),
    }
}

/// The name of the tool that the panel is now.
pub(crate) fn title(values: &InitialPanelValues) -> Option<&'static str> {
    fit::is_fit(values).then_some("Fit Curve")
}

pub(crate) fn prompt(values: &InitialPanelValues) -> Option<&'static str> {
    fit::prompt(values).or_else(|| refit::prompt(values))
}

/// The values of a rebuilt curve without the ones of the other operations. A curve with a given
/// number of spans is a fit.
fn show(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let mut values = shown::show(def, doc);
    let recipe = edited_curve(def).and_then(|edited| edited.curve_edit_recipe());
    let own = ["curve", "degree", "spans", KEEP_ORIGINALS];
    values.retain(|field, _| own.contains(&field.as_str()));
    match recipe {
        Some(CurveEditRecipe::Refit { refit }) => values.extend(refit::show(refit, def)),
        _ => fit::show(&mut values),
    }
    values
}

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("curve")?;
    input.not_applicable(&[achieved::FIELD]);
    let (is_kept, name) = fit::read_options(input)?;
    let mut args = json!({
        "name": name,
        "curve": input.curves("curve")?.remove(0),
        "operation": REBUILD,
        KEEP_ORIGINALS: is_kept,
    });
    if fit::is_fit(input.values()) {
        refit::not_used(input);
        args["degree"] = json!(input.count("degree")?);
        args["spans"] = json!(input.count("spans")?);
    } else {
        refit::read(input, &mut args)?;
    }
    Ok(PanelRequest::feature(KIND_EDIT_CURVE, args))
}
