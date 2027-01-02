// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Stitch Surface and of Shell Stitch. They make the same feature, and each has its
//! own start values (#4405).
use super::{
    SurfacingSliceConfig,
    edits_modify::{stitch_edit, stitch_scalars},
    keep_source::{KEEP_ORIGINALS, keep_originals},
    panel_parts::{RESET, quantity, toggle, window_button},
    stitch_options::{DETACH_EDGES, DETACH_PERIODIC, DOCUMENT_TOLERANCE},
    surfacing_slice_spec,
};
use crate::{
    feature::{FeatureId, stitch::StitchOptions},
    features::{
        field::note,
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
        wire_helpers::dto::body_selector_token,
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::featureargs::KIND_STITCH;
use oblikovati_command_core::PanelControlSpec;
use serde_json::json;

pub(crate) const COMMAND: &str = "Surface.Stitch";
pub(crate) const SHELL_COMMAND: &str = "Surface.ShellStitch";

const SURFACES: FieldBlueprint = FieldBlueprint::Selector {
    id: "surfaces",
    label: "Surfaces",
    kind: SelectorKind::Body,
    min_count: 2,
    max_count: None,
};

const OPTION_KEYS: [&str; 4] = [
    DOCUMENT_TOLERANCE,
    DETACH_PERIODIC,
    DETACH_EDGES,
    KEEP_ORIGINALS,
];

const fn document_tolerance(is_on: bool) -> FieldBlueprint {
    toggle(DOCUMENT_TOLERANCE, "Use Construction Options", is_on)
}

const fn detach(is_on: bool) -> [FieldBlueprint; 2] {
    [
        toggle(DETACH_PERIODIC, "Detach Periodic Surfaces", is_on),
        toggle(DETACH_EDGES, "Detach Single Curve Edges", is_on),
    ]
}

const FIELDS: &[FieldBlueprint] = &[
    SURFACES,
    quantity("tolerance", "Tolerance", Dimension::Length, "0.01 cm"),
    toggle("maintainAsSurface", "Maintain as Surface", true),
];
/// These come after the free edges, because a long first section moves that list out of the window.
const MORE_FIELDS: &[FieldBlueprint] = &[
    document_tolerance(false),
    detach(false)[0],
    detach(false)[1],
    keep_originals(false),
];
const SHELL_FIELDS: &[FieldBlueprint] = &[
    SURFACES,
    document_tolerance(true),
    quantity("tolerance", "Tolerance", Dimension::Length, "0.01 mm"),
    detach(true)[0],
    detach(true)[1],
    keep_originals(true),
    RESET,
    window_button(PanelControlSpec::ACCEPT, "Stitch"),
];
const ANALYZE_FIELDS: &[FieldBlueprint] = &[
    toggle("showEdgeConditions", "Show Edge Conditions", false),
    toggle("showNearTangent", "Show Near Tangent", false),
    note("freeEdges", "Free Edges"),
];

pub(crate) const STITCH_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Stitch Surface",
    tab: "Surface",
    category: "Surface",
    alias: "SURFSTITCH",
    primary_word: "SURFSTITCH",
    aliases: &["STITCH"],
    syntax: "SURFSTITCH (surfaces)",
    prompt: "Select adjacent surface bodies to stitch",
    options: &["MaintainAsSurface"],
    button_style: LARGE_ICON_BUTTON,
    min_picks: 2,
    sections: &[
        open_section("stitch_settings", "Stitch", FIELDS),
        open_section("stitch_analyze", "Analyze", ANALYZE_FIELDS),
        open_section("stitch_options", "Options", MORE_FIELDS),
    ],
    primary_quantity_id: Some("tolerance"),
    require_positive_primary: true,
    hydrate_edit: hydrate,
    scalars: stitch_scalars,
    apply_edit: stitch_edit,
    panel_request: request,
});

pub(crate) const SHELL_STITCH_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: SHELL_COMMAND,
    label: "Shell Stitch",
    tab: "Surface",
    category: "Surface",
    alias: "SHSTITCH",
    primary_word: "SHELLSTITCH",
    aliases: &[],
    syntax: "SHELLSTITCH (surfaces)",
    prompt: "Select surfaces to be stitched.",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 2,
    sections: &[open_section("shell_stitch", "Stitch Control", SHELL_FIELDS)],
    primary_quantity_id: Some("tolerance"),
    require_positive_primary: true,
    hydrate_edit: hydrate,
    scalars: stitch_scalars,
    apply_edit: stitch_edit,
    panel_request: shell_request,
});

/// The tolerance has no effect while the stitch uses the one of the document.
pub(crate) fn is_shown(command: &str, field: &str, values: &InitialPanelValues) -> bool {
    let is_on = match values.get(DOCUMENT_TOLERANCE) {
        Some(PanelValue::Toggle(is_on)) => *is_on,
        _ => command == SHELL_COMMAND,
    };
    field != "tolerance" || !is_on
}

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&["showEdgeConditions", "showNearTangent", "freeEdges"]);
    let is_surface = input.toggle("maintainAsSurface")?;
    stitch_request(input, is_surface)
}

fn shell_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    stitch_request(input, true)
}

fn stitch_request(
    input: &mut PanelInput<'_>,
    is_surface: bool,
) -> Result<PanelRequest, DomainError> {
    let bodies = input.bodies("surfaces")?;
    let bodies: Vec<String> = bodies.iter().map(|key| hex_key(key)).collect();
    let mut args = json!({ "targetBodyKeys": bodies, "maintainAsSurface": is_surface });
    for key in OPTION_KEYS {
        args[key] = json!(input.toggle(key)?);
    }
    input.not_applicable(&["tolerance"]);
    if args[DOCUMENT_TOLERANCE] == false {
        args["tolerance"] = json!(input.expression("tolerance")?);
    }
    Ok(PanelRequest::feature(KIND_STITCH, args))
}

fn hydrate(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Stitch(stitch) = def else {
        return InitialPanelValues::new();
    };
    let sources = stitch.surface_sources();
    let bodies = stitch.surfaces().iter().enumerate();
    let bodies = bodies.map(|(index, raw)| body_selector_token(sources, index, raw));
    let tolerance = expr_val(stitch.maximum_tolerance_mm() * 0.1, "cm");
    let is_surface = PanelValue::Toggle(stitch.maintain_as_surface());
    let mut shown = shown_options(stitch.options());
    shown.extend(panel_map([
        ("surfaces", sel_val(bodies.collect())),
        ("tolerance", tolerance),
        ("maintainAsSurface", is_surface),
    ]));
    shown
}

fn shown_options(options: StitchOptions) -> InitialPanelValues {
    let shown = [
        (DOCUMENT_TOLERANCE, options.use_document_tolerance),
        (DETACH_PERIODIC, options.detach_periodic),
        (DETACH_EDGES, options.detach_single_curve_edges),
        (KEEP_ORIGINALS, options.keep_originals),
    ];
    panel_map(shown.map(|(key, is_on)| (key, PanelValue::Toggle(is_on))))
}

/// Hide the kept input bodies of `id`, if it is a stitch. They are in the same place as the result, and the
/// user can show them in the browser.
///
/// Example: `hide_originals(doc, id);`
pub(crate) fn hide_originals(doc: &mut PartDocument, id: FeatureId) {
    let originals = kept_originals(doc, id).into_iter();
    originals.for_each(|key| doc.set_body_visible(key, false));
}

fn kept_originals(doc: &PartDocument, id: FeatureId) -> Vec<String> {
    let feature = doc.features().get(id).ok();
    match feature.map(|feature| feature.definition()) {
        Some(PartFeatureDefinition::Stitch(stitch)) if stitch.options().keep_originals => {
            stitch.surfaces().iter().map(|key| hex_key(key)).collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "stitch_panels_tests.rs"]
mod tests;
