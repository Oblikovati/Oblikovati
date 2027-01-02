// SPDX-License-Identifier: GPL-2.0-only
//! Zero Transforms: the present position of bodies becomes their zero position (#4405). The
//! geometry does not move, as the contract tells.
mod report;
#[cfg(test)]
mod tests;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{
    arg_edit::edit_with_args,
    field::picks,
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use oblikovati_api::wire::featureargs::KIND_ZERO_TRANSFORMS;
pub(crate) use report::{transforms_of, transforms_report, try_dispatch_object_transforms};
use serde_json::{Value, json};
pub(crate) use wire_add::{ZERO_TRANSFORMS_ARGS, add_zero_transforms};

/// The panel field and the argument of the bodies.
const TARGETS: &str = "targets";

const SECTION: &[SectionBlueprint] = &[open_section(
    "zero_transforms",
    "Zero Transforms",
    &[picks(TARGETS, "Bodies", SelectorKind::Body, 1, None)],
)];

pub(crate) const ZERO_TRANSFORMS_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.ZeroTransforms",
    label: "Zero Transforms",
    tab: "Surface",
    category: "Modify",
    alias: "ZTR",
    primary_word: "ZEROTRANSFORMS",
    aliases: &[],
    syntax: "ZEROTRANSFORMS (bodies)",
    prompt: "Select a body to make its present position its zero position",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: SECTION,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: show,
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: request,
});

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let keys = input.body_keys(TARGETS)?;
    let targets = keys.iter().map(|key| json!({ "bodyKey": key }));
    let args = json!({ TARGETS: targets.collect::<Vec<Value>>() });
    Ok(PanelRequest::feature(KIND_ZERO_TRANSFORMS, args))
}

fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::ZeroTransforms(zero) = def else {
        return InitialPanelValues::new();
    };
    panel_map([(TARGETS, body_values(zero.keys()))])
}
