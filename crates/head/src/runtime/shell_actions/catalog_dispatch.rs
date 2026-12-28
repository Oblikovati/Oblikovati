// SPDX-License-Identifier: GPL-2.0-only
//! Direct shell-action mapping for non-panel commands dispatched via `CommandCatalog`.

use oblikovati_gui::{
    GuiCubeFace, GuiDimensionAction, GuiDocumentTemplate, GuiNavigationMode, GuiOrientCommand,
    GuiShellAction, GuiSketchConstraint, GuiSketchTool, GuiTemplateKind, GuiTemplateUnits,
    GuiViewCommand, declarative::view_models::sketch::GuiSketchCurveFormat,
};

/// Resolve a canonical command ID (already normalized via `CommandCatalog`) to a shell action.
pub(super) fn resolve_shell_action(id: &str) -> Option<GuiShellAction> {
    resolve_sketch_constraint(id)
        .map(GuiShellAction::ConstrainSketch)
        .or_else(|| resolve_sketch_session(id))
        .or_else(|| resolve_file_edit_tools(id))
        .or_else(|| resolve_view(id))
}

fn resolve_sketch_constraint(id: &str) -> Option<GuiSketchConstraint> {
    use GuiSketchConstraint as C;
    Some(match id {
        "Sketch.Coincident" | "Sketch.Constrain.Coincident" => C::Coincident,
        "Sketch.Collinear" | "Sketch.Constrain.Collinear" => C::Collinear,
        "Sketch.Concentric" | "Sketch.Constrain.Concentric" => C::Concentric,
        "Sketch.Equal" | "Sketch.Constrain.Equal" => C::Equal,
        "Sketch.Fix" | "Sketch.Constrain.Fix" => C::Fix,
        "Sketch.Horizontal" | "Sketch.Constrain.Horizontal" => C::Horizontal,
        "Sketch.Vertical" | "Sketch.Constrain.Vertical" => C::Vertical,
        "Sketch.Parallel" | "Sketch.Constrain.Parallel" => C::Parallel,
        "Sketch.Perpendicular" | "Sketch.Constrain.Perpendicular" => C::Perpendicular,
        "Sketch.Tangent" | "Sketch.Constrain.Tangent" => C::Tangent,
        "Sketch.Symmetric" | "Sketch.Constrain.Symmetric" => C::Symmetric,
        "Sketch.Smooth" | "Sketch.Constrain.Smooth" => C::Smooth,
        _ => return None,
    })
}

fn resolve_sketch_session(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "Sketch.Dimension" => A::Dimension(GuiDimensionAction::Start),
        "Sketch.Centerline" => A::ToggleSketchFormat(GuiSketchCurveFormat::Centerline),
        "Sketch.Construction" => A::ToggleSketchFormat(GuiSketchCurveFormat::Construction),
        "Sketch3D.CenterPoint" => A::ToggleCenterPointFormat,
        "Sketch.Create2D" | "Assembly.CreateSketch" => A::ChooseSketchPlane,
        "Sketch.Finish" => A::FinishSketch,
        "Sketch.PreciseInput" => A::OpenPreciseInput,
        "Sketch.StraightSlot" => A::PlaceSketchTool(GuiSketchTool::SlotCenterToCenter),
        "Sketch.ThreePointArc" => A::PlaceSketchTool(GuiSketchTool::ThreePointArc),
        _ => return None,
    })
}

fn resolve_file_edit_tools(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "File.NewPart" | "GetStarted.NewPart" => A::NewPart,
        "File.NewAssembly" => new_doc(GuiTemplateKind::Assembly),
        "File.NewDrawing" => new_doc(GuiTemplateKind::Drawing),
        "File.Save" | "file.save" => A::Save,
        "Edit.Undo" | "edit.undo" => A::Undo,
        "Edit.Redo" | "edit.redo" => A::Redo,
        "Manage.Update" => A::UpdatePart,
        "Tools.IProperties" => A::OpenIProperties,
        "Tools.HistoryBrowser" => A::OpenHistoryBrowser,
        "Tools.SelectionFilter" => A::OpenSelectionFilter,
        _ => return None,
    })
}

fn resolve_view(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "View.Home" => A::Home,
        "View.Front" | "View.Orient.Front" => orient_face(GuiCubeFace::Front),
        "View.Back" | "View.Orient.Back" => orient_face(GuiCubeFace::Back),
        "View.Top" | "View.Orient.Top" => orient_face(GuiCubeFace::Top),
        "View.Bottom" | "View.Orient.Bottom" => orient_face(GuiCubeFace::Bottom),
        "View.Left" | "View.Orient.Left" => orient_face(GuiCubeFace::Left),
        "View.Right" | "View.Orient.Right" => orient_face(GuiCubeFace::Right),
        "View.LookAt" => A::LookAtSelection,
        "View.Pan" => navigate(GuiNavigationMode::Pan),
        "View.Zoom" => navigate(GuiNavigationMode::Zoom),
        "View.ZoomWindow" => navigate(GuiNavigationMode::ZoomWindow),
        "View.ZoomSelected" => navigate(GuiNavigationMode::ZoomSelected),
        "View.Orbit" => navigate(GuiNavigationMode::Orbit),
        "View.ConstrainedOrbit" => navigate(GuiNavigationMode::ConstrainedOrbit),
        _ => return None,
    })
}

fn new_doc(kind: GuiTemplateKind) -> GuiShellAction {
    GuiShellAction::CreateDocument(GuiDocumentTemplate {
        kind,
        units: GuiTemplateUnits::Metric,
    })
}

fn orient_face(face: GuiCubeFace) -> GuiShellAction {
    GuiShellAction::OrientView {
        command: GuiOrientCommand::Face(face),
        fit: true,
        animate: true,
    }
}

fn navigate(mode: GuiNavigationMode) -> GuiShellAction {
    GuiShellAction::ViewCommand(GuiViewCommand::Navigate(Some(mode)))
}
