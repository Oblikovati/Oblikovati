// SPDX-License-Identifier: GPL-2.0-only
//! What each 2D sketch tool asks for after its first pick (#4308).

use super::{
    SketchToolKind,
    block_stage::takes_insertion,
    offset_stage::offset_prompt,
    pattern_stage::{is_pattern, pattern_prompt},
    tool_meta::meta_for,
    tool_recipe::SketchToolRecipe,
    transform_stage::{is_staged, staged_prompt},
};

/// The Center Point format of the ribbon is off (#4430).
const PLAIN_POINT: &str = "Select Sketch Point";
const NEXT_LINE: &[&str] = &[
    "Select end of line",
    "Select end of line, or press Enter to finish",
];
const NEXT_SPLINE: &[&str] = &[
    "Specify the next spline point",
    "Specify the next spline point, or press Enter to finish",
];
const ARC_THROUGH: &[&str] = &["Select end of arc", "Select point on arc"];
const ARC_ABOUT: &[&str] = &["Select start point", "Select end point"];
/// The center arc of a slot, and then the side of the slot.
const SLOT_THROUGH: &[&str] = &[
    "Select end of center arc",
    "Select point on center arc",
    "Select point on slot",
];
const SLOT_ABOUT: &[&str] = &[
    "Select start point of center arc",
    "Select end point of center arc",
    "Select point on slot",
];
const MOVE_STEPS: &[&str] = &["Specify the base point", "Specify the destination"];
const MORE_GEOMETRY: &[&str] = &["Select more geometry, or press Enter to finish"];

/// The text for the next pick of the tool. The picks that the tool has give the step, thus the
/// text is also correct after the user removes a pick.
pub(super) fn next_prompt(recipe: &SketchToolRecipe) -> &'static str {
    if takes_insertion(recipe) {
        return "Select the insertion point of the block";
    }
    if let Some(prompt) = offset_prompt(recipe) {
        return prompt;
    }
    if is_pattern(recipe.kind) {
        return pattern_prompt(recipe);
    }
    if is_staged(recipe.kind) {
        return staged_prompt(recipe);
    }
    pick_prompt(recipe)
}

fn pick_prompt(recipe: &SketchToolRecipe) -> &'static str {
    // The segments of a line chain are in the sketch, and only their corners are here.
    let chain = recipe.chain.len().saturating_sub(1);
    let segments = if recipe.points.is_empty() { 0 } else { chain };
    let done = recipe.entities.len() + recipe.points.len() + segments;
    let later = later_prompts(recipe.kind);
    match (done, later) {
        (0, _) if recipe.kind == SketchToolKind::Point && !recipe.center_point => PLAIN_POINT,
        (0, _) | (_, []) => meta_for(recipe.kind).prompt,
        (done, later) => later[(done - 1).min(later.len() - 1)],
    }
}

fn later_prompts(kind: SketchToolKind) -> &'static [&'static str] {
    use SketchToolKind as K;
    match kind {
        K::Line => NEXT_LINE,
        K::MidpointLine | K::Centerline => &["Select end of line"],
        K::Rectangle => &["Select opposite corner"],
        K::CenterRectangle => &["Select corner"],
        K::ThreePointRectangle => &["Select second corner", "Select third corner"],
        K::ThreePointCenterRectangle => &["Select second point", "Select third point"],
        K::Circle => &["Select point on circle"],
        K::ThreePointCircle => &[
            "Select second point on circle",
            "Select third point on circle",
        ],
        _ => later_curve_prompts(kind),
    }
}

fn later_curve_prompts(kind: SketchToolKind) -> &'static [&'static str] {
    use SketchToolKind as K;
    match kind {
        K::ThreePointArc => ARC_THROUGH,
        K::CenterPointArc => ARC_ABOUT,
        K::ArcSlot => SLOT_THROUGH,
        K::SlotCenterPointArc => SLOT_ABOUT,
        K::TangentArc => &["Select end of arc"],
        K::Ellipse => &["Select first axis point", "Select point on ellipse"],
        K::Polygon => &["Select point on polygon"],
        K::StraightSlot => &["Select end center point", "Select point on slot"],
        K::SlotOverall => &["Select end point", "Select point on slot"],
        K::SlotCenterPoint => &["Select second point", "Select point on slot"],
        K::Spline | K::SplineControlVertex => NEXT_SPLINE,
        _ => later_modify_prompts(kind),
    }
}

fn later_modify_prompts(kind: SketchToolKind) -> &'static [&'static str] {
    use SketchToolKind as K;
    match kind {
        K::Fillet | K::Chamfer | K::BridgeCurve => &["Select second curve"],
        K::TangentCircle => &["Select second line", "Select third line"],
        K::Move => MOVE_STEPS,
        K::Mirror => &["Select the mirror line", "Press Enter to finish"],
        K::ProjectGeometry | K::Construction | K::CreateBlock | K::Format => MORE_GEOMETRY,
        _ => &[],
    }
}
