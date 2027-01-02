// SPDX-License-Identifier: GPL-2.0-only
//! Break & Join: divide a curve at a keypoint, or make one curve of two that touch (#4405).
//! The results are features of Detach and Attach, and the user edits them in those panels.
use super::{
    SurfacingSliceConfig,
    attach::KIND_ATTACH,
    detach::{AT_POINT, KIND_DETACH},
    surfacing_slice_spec,
};
use crate::features::{
    arg_edit::edit_with_args,
    field::{one_pick, picks},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(crate) const COMMAND: &str = "Surface.BreakJoin";

const ACTION: &str = "action";
const ACTIONS: [&str; 2] = ["Break Curve at Keypoint", "Join Curves"];
const CURVE: &str = "curve";
const KEYPOINT: &str = "keypoint";
const CURVES: &str = "curves";
/// Curves with a larger gap do not touch, and are not joined.
const LARGEST_GAP: &str = "0.01 mm";

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "break_join",
    "Break & Join",
    &[
        FieldBlueprint::Choice {
            id: ACTION,
            label: "Action",
            options: &ACTIONS,
            default_selected: ACTIONS[0],
            radio: true,
        },
        one_pick(CURVE, "Curve", SelectorKind::Curve),
        one_pick(KEYPOINT, "Keypoint", SelectorKind::Vertex),
        picks(CURVES, "Curves", SelectorKind::Curve, 2, Some(2)),
    ],
)];

pub(crate) const BREAK_JOIN_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Break & Join",
    tab: "Surface",
    category: "Modify",
    alias: "SBJ",
    primary_word: "SURFBREAKJOIN",
    aliases: &[],
    syntax: "SURFBREAKJOIN (curve) (keypoint)",
    prompt: "Select keypoints to break at.",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 2,
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: |_, _| InitialPanelValues::new(),
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: request,
});

fn joins(values: &InitialPanelValues) -> bool {
    values.get(ACTION) == Some(&choice_value(ACTIONS[1]))
}

/// Each action has its own selections.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    field == ACTION || (field == CURVES) == joins(values)
}

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.choice(ACTION)?;
    if joins(input.values()) {
        return join_request(input);
    }
    input.not_applicable(&[CURVES]);
    let curve = input.curves(CURVE)?.remove(0);
    input.single_pick(KEYPOINT)?;
    let place = input.points(KEYPOINT)?.remove(0);
    Ok(PanelRequest::feature(
        KIND_DETACH,
        json!({ "curve": curve, AT_POINT: place }),
    ))
}

fn join_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&[CURVE, KEYPOINT]);
    let mut curves = input.curves(CURVES)?;
    let (Some(second), Some(first)) = (curves.pop(), curves.pop()) else {
        return Err(input.refuse(CURVES, "two curves"));
    };
    let args = json!({
        "curve": first, "secondCurve": second, "type": "connect", "position": LARGEST_GAP,
    });
    Ok(PanelRequest::feature(KIND_ATTACH, args))
}

#[cfg(test)]
mod tests;
