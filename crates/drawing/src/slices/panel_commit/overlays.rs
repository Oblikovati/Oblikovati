// SPDX-License-Identifier: GPL-2.0-only
//! The panel of an overlay: a new one, or one that the browser opens again (#4434).

use super::{PanelInput, Values, notes, view_changes::changed_view, views::style_named};
use crate::{
    model::{
        DEFAULT_OVERLAY_LABEL_FORMAT, DrawingDocument, DrawingOverlayLayer as Layer,
        DrawingOverlaySpec,
    },
    slices::{
        spec_view_fields::STYLES,
        wire::{style_name, wire_err},
    },
};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::DomainError;

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let refusal = |cause| wire_err("overlay", cause);
    let view = changed_view(doc, input, mode)?.name;
    let spec = spec_of(input)?;
    let sheet = doc.active_sheet();
    if mode == ToolLaunchMode::Create {
        let added = doc.add_view_overlay(sheet, &view, spec).map_err(refusal)?;
        return Ok(format!("Added overlay {added} to view {view}"));
    }
    let changed = format!("Changed overlay {} of view {view}", spec.name);
    doc.replace_view_overlay(sheet, &view, spec)
        .map_err(refusal)?;
    Ok(changed)
}

fn spec_of(input: &PanelInput) -> Result<DrawingOverlaySpec, DomainError> {
    let label = notes::formatted(input, ["label_text", "label_runs"])?;
    let (label_format, label_runs) =
        label.unwrap_or_else(|| (DEFAULT_OVERLAY_LABEL_FORMAT.into(), Vec::new()));
    let layer = input.shown("layer")?;
    let layer = Layer::ALL.into_iter().find(|own| own.label() == layer);
    Ok(DrawingOverlaySpec {
        name: input.item_name().to_owned(),
        model_state: input.shown("state")?.to_owned(),
        design_view: input.shown("representation")?.to_owned(),
        tangent_edges: input.is_checked("tangent")?,
        foreshortened: input.is_checked("foreshortened")?,
        user_work_features: input.is_checked("work_features")?,
        show_label: input.is_checked("label")?,
        label_format,
        label_runs,
        style: style_named(input.shown("style")?)?,
        layer: layer.unwrap_or_default(),
    })
}

pub(super) fn values_of(spec: &DrawingOverlaySpec) -> Result<Values, DomainError> {
    let style = style_name(spec.style);
    let style = STYLES.iter().find(|(_, api)| *api == style);
    let style = style.map_or(STYLES[1].0, |(label, _)| label);
    let choice = |value: &str| PanelValue::Choice(value.into());
    Ok(Values::from([
        ("name".into(), PanelValue::Text(spec.name.clone())),
        ("state".into(), choice(&spec.model_state)),
        ("representation".into(), choice(&spec.design_view)),
        ("tangent".into(), PanelValue::Toggle(spec.tangent_edges)),
        (
            "foreshortened".into(),
            PanelValue::Toggle(spec.foreshortened),
        ),
        (
            "work_features".into(),
            PanelValue::Toggle(spec.user_work_features),
        ),
        ("label".into(), PanelValue::Toggle(spec.show_label)),
        (
            "label_text".into(),
            PanelValue::Text(spec.label_format.clone()),
        ),
        ("label_runs".into(), notes::runs_value(&spec.label_runs)?),
        ("style".into(), choice(style)),
        ("layer".into(), choice(spec.layer.label())),
    ]))
}
