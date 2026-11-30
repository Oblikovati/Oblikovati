// SPDX-License-Identifier: GPL-2.0-only
use super::IconGlyph;
use crate::GuiSpatialSketchAction;

pub(super) fn spatial_sketch_glyph(action: &GuiSpatialSketchAction) -> Option<IconGlyph> {
    Some(match action {
        GuiSpatialSketchAction::StartLine => IconGlyph::Line,
        GuiSpatialSketchAction::StartPoint | GuiSpatialSketchAction::RepeatPoint => {
            IconGlyph::Point
        }
        GuiSpatialSketchAction::ToggleCenterPointMode => IconGlyph::CenterPoint,
        GuiSpatialSketchAction::StartArcThreePoint => IconGlyph::Arc,
        GuiSpatialSketchAction::StartArcCenterPoint => IconGlyph::CenterPointArc,
        GuiSpatialSketchAction::StartBend => IconGlyph::SketchFillet,
        GuiSpatialSketchAction::OpenHelicalCurve => IconGlyph::Coil,
        GuiSpatialSketchAction::Finish => IconGlyph::FinishSketch,
        GuiSpatialSketchAction::ToggleConstruction
        | GuiSpatialSketchAction::ToggleSelectedArcConstruction => IconGlyph::Construction,
        GuiSpatialSketchAction::StartCoincident
        | GuiSpatialSketchAction::StartShowConstraints
        | GuiSpatialSketchAction::ToggleSnapObject(_)
        | GuiSpatialSketchAction::ToggleInferConstraints(_)
        | GuiSpatialSketchAction::ToggleShowConstraints(_) => IconGlyph::Coincident,
        GuiSpatialSketchAction::StartColinear => IconGlyph::Collinear,
        GuiSpatialSketchAction::StartEqual | GuiSpatialSketchAction::StartEqualFromSearch => {
            IconGlyph::Equal
        }
        GuiSpatialSketchAction::StartFix | GuiSpatialSketchAction::ApplyFixToSelected => {
            IconGlyph::Fix
        }
        GuiSpatialSketchAction::StartParallel => IconGlyph::Parallel,
        GuiSpatialSketchAction::StartPerpendicular
        | GuiSpatialSketchAction::StartPerpendicularFromSearch => IconGlyph::Perpendicular,
        GuiSpatialSketchAction::StartTangent => IconGlyph::Tangent,
        _ => return None,
    })
}
