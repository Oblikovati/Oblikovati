// SPDX-License-Identifier: GPL-2.0-only
//! Go reference aliases bridged to the full Command Vocabulary and desktop action IDs.
use crate::cmdline::CommandVocabulary;

/// Map a Go Command Manual action ID onto the desktop keymap action ID where they differ.
pub(crate) fn canonical_desktop_id(action_id: &str) -> &str {
    match action_id {
        "Sketch.Line" => "sketch-line",
        "Sketch.MidpointLine" => "sketch-midpoint-line",
        "Sketch.Circle" => "sketch-circle",
        "Sketch.Arc" => "sketch-three-point-arc",
        "Sketch.Rectangle" => "sketch-rectangle",
        "Sketch.Point" => "sketch-point",
        "Sketch.Ellipse" => "sketch-ellipse",
        "Sketch.Polygon" => "sketch-polygon",
        "Sketch.Slot" => "sketch-slot-center-to-center",
        "Sketch.Spline" => "sketch-spline-interpolation",
        "Sketch.Fillet" => "sketch-fillet",
        "Sketch.Chamfer" => "sketch-chamfer",
        "Sketch.Text" => "sketch-text",
        "Sketch.Offset" => "sketch-offset",
        "Sketch.Split" => "sketch-split",
        "Sketch.Project" | "Sketch.ProjectGeometry" => "sketch-project-geometry",
        "Sketch.Coincident" => "constraint-coincident",
        "Sketch.Collinear" => "constraint-collinear",
        "Sketch.Concentric" => "constraint-concentric",
        "Sketch.Equal" => "constraint-equal",
        "Sketch.Fix" => "constraint-fix",
        "Sketch.Horizontal" => "constraint-horizontal",
        "Sketch.Vertical" => "constraint-vertical",
        "Sketch.Parallel" => "constraint-parallel",
        "Sketch.Perpendicular" => "constraint-perpendicular",
        "Sketch.Tangent" => "constraint-tangent",
        "Sketch.Dimension" => "dimension",
        "View.Home" => "view.home",
        "View.Previous" => "view.previous",
        other => other,
    }
}

const LEGACY_VIEW_HOME: &str = "view.home";
const LEGACY_VIEW_PREVIOUS: &str = "view.previous";

/// Map a desktop keymap action ID back to its Command Vocabulary action ID for canonical echoes.
pub(crate) fn vocabulary_action_id(desktop_id: &str) -> &str {
    match desktop_id {
        "sketch-line" => "Sketch.Line",
        "sketch-midpoint-line" => "Sketch.MidpointLine",
        "sketch-circle" => "Sketch.Circle",
        "sketch-three-point-arc" => "Sketch.Arc",
        "sketch-rectangle" => "Sketch.Rectangle",
        "sketch-point" => "Sketch.Point",
        "sketch-ellipse" => "Sketch.Ellipse",
        "sketch-polygon" => "Sketch.Polygon",
        "sketch-slot-center-to-center" => "Sketch.Slot",
        "sketch-spline-interpolation" => "Sketch.Spline",
        "sketch-fillet" => "Sketch.Fillet",
        "sketch-chamfer" => "Sketch.Chamfer",
        "sketch-text" => "Sketch.Text",
        "sketch-offset" => "Sketch.Offset",
        "sketch-split" => "Sketch.Split",
        "sketch-project-geometry" => "Sketch.ProjectGeometry",
        "constraint-coincident" => "Sketch.Coincident",
        "constraint-collinear" => "Sketch.Collinear",
        "constraint-concentric" => "Sketch.Concentric",
        "constraint-equal" => "Sketch.Equal",
        "constraint-fix" => "Sketch.Fix",
        "constraint-horizontal" => "Sketch.Horizontal",
        "constraint-vertical" => "Sketch.Vertical",
        "constraint-parallel" => "Sketch.Parallel",
        "constraint-perpendicular" => "Sketch.Perpendicular",
        "constraint-tangent" => "Sketch.Tangent",
        "dimension" => "Sketch.Dimension",
        LEGACY_VIEW_HOME => "View.Home",
        LEGACY_VIEW_PREVIOUS => "View.Previous",
        other => other,
    }
}

pub(super) fn resolve(alias: &str) -> Option<&'static str> {
    let spec = CommandVocabulary::default_vocabulary().resolve(alias)?;
    Some(canonical_desktop_id(spec.action_id))
}
