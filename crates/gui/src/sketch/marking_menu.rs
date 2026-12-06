// SPDX-License-Identifier: GPL-2.0-only
//! Radial slot layout for the sketch canvas menu.
use crate::{
    GuiCommandState, GuiDimensionAction, GuiShellAction, GuiSketchConstraint, GuiSketchTool,
};
use imgui::Ui;
use oblikovati_api::wire::MarkingMenuView;

pub(super) fn draw(
    ui: &Ui,
    menu: &MarkingMenuView,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    icons: &crate::icons::GuiRibbonIcons,
) {
    crate::marking_menu::draw(ui, menu, state, actions, entry, icons);
}
pub(super) fn draw_classic(
    ui: &Ui,
    menu: &MarkingMenuView,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::marking_menu::draw_classic(ui, menu, state, actions, entry);
}
pub(super) fn draw_selection(
    ui: &Ui,
    kind: super::inspect::GuiSketchSelectionContext,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    classic: bool,
    icons: &crate::icons::GuiRibbonIcons,
) {
    let centerline = state
        .sketch_context
        .as_ref()
        .is_some_and(|context| context.centerline_applicable);
    let menu = selection_menu(kind, centerline);
    if classic {
        crate::marking_menu::draw_classic(ui, &menu, state, actions, selection_entry);
    } else {
        crate::marking_menu::draw(ui, &menu, state, actions, selection_entry, icons);
    }
}
fn selection_menu(
    kind: super::inspect::GuiSketchSelectionContext,
    centerline: bool,
) -> MarkingMenuView {
    use super::inspect::GuiSketchSelectionContext::{
        Curve, Dimension, EquationCurve, Point, SplineControlPolygon, SplineCurve, SplineHandle,
    };
    use oblikovati_api::{types::ScreenQuadrant, wire::MarkingMenuItem};
    let slots: &[(u8, &str)] = match kind {
        Curve if centerline => &[
            (0, "Sketch.Selection.Construction"),
            (1, "Sketch.Selection.Centerline"),
            (3, "Sketch.Selection.Finish"),
        ],
        Curve => &[
            (0, "Sketch.Selection.Construction"),
            (3, "Sketch.Selection.Finish"),
        ],
        SplineCurve => &[
            (0, "Sketch.Selection.Construction"),
            (2, "Sketch.Selection.DisplayCurvature"),
            (3, "Sketch.Selection.Finish"),
        ],
        SplineHandle | SplineControlPolygon => &[
            (0, "Sketch.Selection.Construction"),
            (2, "Sketch.Selection.Centerline"),
        ],
        EquationCurve => &[
            (0, "Sketch.Selection.EditEquationCurve"),
            (1, "Sketch.Selection.Construction"),
            (2, "Sketch.Selection.DisplayCurvature"),
            (3, "Sketch.Selection.Finish"),
        ],
        Point => &[
            (0, "Sketch.Selection.CenterPoint"),
            (3, "Sketch.Selection.Finish"),
        ],
        Dimension => &[
            (0, "Sketch.Selection.DrivenDimension"),
            (2, "Sketch.Selection.DimensionProperties"),
            (3, "Sketch.Selection.Delete"),
        ],
    };
    MarkingMenuView {
        quadrants: Some(
            slots
                .iter()
                .map(|(quadrant, id)| MarkingMenuItem {
                    quadrant: ScreenQuadrant(*quadrant),
                    command_id: (*id).to_owned(),
                })
                .collect(),
        ),
        ..Default::default()
    }
}
fn selection_entry(id: &str) -> Option<crate::marking_menu::MarkingEntry> {
    use crate::marking_menu::MarkingEntry;
    use oblikovati_model::sketch::SketchCurveFormat::{Centerline, Construction};
    Some(match id {
        "Sketch.Selection.Construction" => MarkingEntry::command((
            "Construction",
            GuiShellAction::ToggleSketchFormat(Construction),
        )),
        "Sketch.Selection.EditEquationCurve" => MarkingEntry::command((
            "Edit Equation Curve",
            GuiShellAction::SketchEquationCurve(crate::GuiSketchEquationCurveAction::EditSelected),
        )),
        "Sketch.Selection.Centerline" => {
            MarkingEntry::command(("Centerline", GuiShellAction::ToggleSketchFormat(Centerline)))
        }
        "Sketch.Selection.DisplayCurvature" => MarkingEntry::disabled("Display Curvature"),
        "Sketch.Selection.CenterPoint" => {
            MarkingEntry::command(("Center Point", GuiShellAction::ToggleCenterPointFormat))
        }
        "Sketch.Selection.Finish" => {
            MarkingEntry::command(("Finish 2D Sketch", GuiShellAction::FinishSketch))
        }
        "Sketch.Selection.DrivenDimension" => MarkingEntry::command((
            "Driven Dimension",
            GuiShellAction::Dimension(GuiDimensionAction::ToggleSelectedDriven),
        )),
        "Sketch.Selection.DimensionProperties" => MarkingEntry::command((
            "Dimension Properties",
            GuiShellAction::Dimension(GuiDimensionAction::OpenProperties),
        )),
        "Sketch.Selection.Delete" => {
            MarkingEntry::command(("Delete", GuiShellAction::DeleteSketchSelection))
        }
        _ => return None,
    })
}
fn entry(id: &str) -> Option<crate::marking_menu::MarkingEntry> {
    action(id).map(crate::marking_menu::MarkingEntry::command)
}
pub(crate) const COMMANDS: [(&str, &str); 33] = [
    ("Sketch.Line", "Line"),
    ("Sketch.MidpointLine", "Midpoint Line"),
    ("Sketch.Spline.Interpolation", "Spline Interpolation"),
    ("Sketch.Circle", "Circle"),
    ("Sketch.Rectangle", "Rectangle"),
    ("Sketch.Arc", "Arc"),
    ("Sketch.Arc.CenterPoint", "Center Point Arc"),
    ("Sketch.Rectangle.ThreePoint", "Three Point Rectangle"),
    ("Sketch.Rectangle.Center", "Two Point Center Rectangle"),
    ("Sketch.Circle.ThreePoint", "Three Point Circle"),
    ("Sketch.Point", "Point"),
    ("Sketch.Ellipse", "Ellipse"),
    ("Sketch.Polygon", "Polygon"),
    ("Sketch.Slot", "Slot"),
    ("Sketch.Fillet", "Fillet"),
    ("Sketch.Chamfer", "Chamfer"),
    ("Sketch.Text", "Text"),
    ("Sketch.Offset", "Offset"),
    ("Sketch.Split", "Split"),
    ("Sketch.ProjectGeometry", "Project Geometry"),
    ("Sketch.Horizontal", "Horizontal"),
    ("Sketch.Vertical", "Vertical"),
    ("Sketch.Coincident", "Coincident"),
    ("Sketch.Fix", "Fix"),
    ("Sketch.Parallel", "Parallel"),
    ("Sketch.Perpendicular", "Perpendicular"),
    ("Sketch.Collinear", "Collinear"),
    ("Sketch.Equal", "Equal"),
    ("Sketch.Concentric", "Concentric"),
    ("Sketch.Tangent", "Tangent"),
    ("Sketch.Symmetric", "Symmetric"),
    ("Sketch.Dimension", "Dimension"),
    ("Sketch.Finish", "Finish Sketch"),
];
pub(crate) fn action(id: &str) -> Option<(&'static str, GuiShellAction)> {
    Some(match id {
        "Sketch.Line" => ("Line", GuiShellAction::PlaceSketchTool(GuiSketchTool::Line)),
        "Sketch.MidpointLine" => (
            "Midpoint Line",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::MidpointLine),
        ),
        "Sketch.Spline.Interpolation" => (
            "Spline Interpolation",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::SplineInterpolation),
        ),
        "Sketch.Circle" => (
            "Circle",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::Circle),
        ),
        "Sketch.Rectangle" => (
            "Rectangle",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::Rectangle),
        ),
        "Sketch.Arc" => (
            "Arc",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::ThreePointArc),
        ),
        "Sketch.Arc.CenterPoint" => (
            "Center Point Arc",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::CenterPointArc),
        ),
        "Sketch.Rectangle.ThreePoint" => (
            "Three Point Rectangle",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::ThreePointRectangle),
        ),
        "Sketch.Rectangle.Center" => (
            "Two Point Center Rectangle",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::CenterRectangle),
        ),
        "Sketch.Circle.ThreePoint" => (
            "Three Point Circle",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::ThreePointCircle),
        ),
        "Sketch.Point" => (
            "Point",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::Point),
        ),
        "Sketch.Ellipse" => (
            "Ellipse",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::Ellipse),
        ),
        "Sketch.Polygon" => (
            "Polygon",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::Polygon),
        ),
        "Sketch.Slot" => (
            "Slot",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::SlotCenterToCenter),
        ),
        "Sketch.Fillet" => (
            "Fillet",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::Fillet),
        ),
        "Sketch.Chamfer" => (
            "Chamfer",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::Chamfer),
        ),
        "Sketch.Text" => (
            "Text",
            GuiShellAction::PlaceSketchTool(GuiSketchTool::Text),
        ),
        "Sketch.Offset" => (
            "Offset",
            GuiShellAction::SketchOffset(crate::GuiSketchOffsetAction::Start),
        ),
        "Sketch.Split" => (
            "Split",
            GuiShellAction::SketchSplit(crate::GuiSketchSplitAction::Start),
        ),
        "Sketch.ProjectGeometry" => (
            "Project Geometry",
            GuiShellAction::SketchProjectGeometry(crate::GuiSketchProjectGeometryAction::Start),
        ),
        "Sketch.Horizontal" => (
            "Horizontal",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Horizontal),
        ),
        "Sketch.Vertical" => (
            "Vertical",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Vertical),
        ),
        "Sketch.Coincident" => (
            "Coincident",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Coincident),
        ),
        "Sketch.Fix" => (
            "Fix",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Fix),
        ),
        "Sketch.Parallel" => (
            "Parallel",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Parallel),
        ),
        "Sketch.Perpendicular" => (
            "Perpendicular",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Perpendicular),
        ),
        "Sketch.Collinear" => (
            "Collinear",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Collinear),
        ),
        "Sketch.Equal" => (
            "Equal",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Equal),
        ),
        "Sketch.Concentric" => (
            "Concentric",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Concentric),
        ),
        "Sketch.Tangent" => (
            "Tangent",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Tangent),
        ),
        "Sketch.Symmetric" => (
            "Symmetric",
            GuiShellAction::ConstrainSketch(GuiSketchConstraint::Symmetric),
        ),
        "Sketch.Dimension" => (
            "Dimension",
            GuiShellAction::Dimension(GuiDimensionAction::Start),
        ),
        "Sketch.Finish" => ("Finish Sketch", GuiShellAction::FinishSketch),
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_commands_use_the_existing_sketch_actions() {
        assert_eq!(
            action("Sketch.Rectangle"),
            Some((
                "Rectangle",
                GuiShellAction::PlaceSketchTool(GuiSketchTool::Rectangle)
            ))
        );
        for (id, label) in COMMANDS {
            assert_eq!(action(id).map(|(name, _)| name), Some(label));
        }
        assert_eq!(
            action("Sketch.Arc"),
            Some((
                "Arc",
                GuiShellAction::PlaceSketchTool(GuiSketchTool::ThreePointArc)
            ))
        );
        assert_eq!(
            action("Sketch.Horizontal"),
            Some((
                "Horizontal",
                GuiShellAction::ConstrainSketch(GuiSketchConstraint::Horizontal)
            ))
        );
        assert_eq!(action("unknown"), None);
    }
}
