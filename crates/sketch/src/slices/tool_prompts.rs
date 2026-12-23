// SPDX-License-Identifier: GPL-2.0-only
//! What each 2D sketch tool asks for after its first pick (#4308).

use super::{SketchToolKind, tool_meta::meta_for, tool_recipe::SketchToolRecipe};

const NEXT_LINE: &[&str] = &[
    "Specify the end of the line",
    "Specify the next point, or press Enter to finish",
];
const NEXT_SPLINE: &[&str] = &[
    "Specify the next spline point",
    "Specify the next spline point, or press Enter to finish",
];
const ARC_THROUGH: &[&str] = &["Specify the end of the arc", "Specify a point on the arc"];
const ARC_ABOUT: &[&str] = &["Specify the start of the arc", "Specify the end of the arc"];
const MOVE_STEPS: &[&str] = &["Specify the base point", "Specify the destination"];
const MORE_GEOMETRY: &[&str] = &["Select more geometry, or press Enter to finish"];

/// The text for the next pick of the tool. The picks that the tool has give the step, thus the
/// text is also correct after the user removes a pick.
pub(super) fn next_prompt(recipe: &SketchToolRecipe) -> &'static str {
    let done = recipe.entities.len() + recipe.points.len();
    let later = later_prompts(recipe.kind);
    match (done, later) {
        (0, _) | (_, []) => meta_for(recipe.kind).prompt,
        (done, later) => later[(done - 1).min(later.len() - 1)],
    }
}

fn later_prompts(kind: SketchToolKind) -> &'static [&'static str] {
    use SketchToolKind as K;
    match kind {
        K::Line => NEXT_LINE,
        K::MidpointLine | K::Centerline => &["Specify the end of the line"],
        K::Rectangle => &["Specify the opposite corner"],
        K::CenterRectangle => &["Specify a corner of the rectangle"],
        K::ThreePointRectangle => &["Specify the second corner", "Specify the height"],
        K::ThreePointCenterRectangle => &["Specify the end of the first axis", "Specify the width"],
        K::Circle => &["Specify a point on the circle, or type the radius"],
        K::ThreePointCircle => &[
            "Specify the second point on the circle",
            "Specify the third point on the circle",
        ],
        K::ThreePointArc | K::ArcSlot => ARC_THROUGH,
        K::CenterPointArc | K::SlotCenterPointArc => ARC_ABOUT,
        K::TangentArc => &["Specify the end of the arc"],
        K::Ellipse => &[
            "Specify the end of the first axis",
            "Specify a point on the ellipse",
        ],
        K::Polygon => &["Specify a point on the polygon, or type the radius"],
        K::StraightSlot => &["Specify the second slot arc center"],
        K::SlotOverall => &["Specify the overall slot end point"],
        K::SlotCenterPoint => &["Specify the center of a slot arc"],
        K::Spline | K::SplineControlVertex => NEXT_SPLINE,
        _ => later_modify_prompts(kind),
    }
}

fn later_modify_prompts(kind: SketchToolKind) -> &'static [&'static str] {
    use SketchToolKind as K;
    match kind {
        K::Fillet | K::Chamfer | K::BridgeCurve => &["Select the second curve"],
        K::TangentCircle => &["Select the second curve", "Select the third curve"],
        K::Move | K::Copy | K::Stretch => MOVE_STEPS,
        K::Rotate => &["Specify the rotation center"],
        K::Scale => &["Specify the base point"],
        K::Mirror => &["Select the mirror line", "Press Enter to finish"],
        K::Offset | K::ProjectGeometry | K::Construction | K::CreateBlock | K::Format => {
            MORE_GEOMETRY
        }
        _ => &[],
    }
}
