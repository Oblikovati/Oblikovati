// SPDX-License-Identifier: GPL-2.0-only
//! Mapping from shell actions, sketch tools, and constraints to ribbon icon glyphs.
use super::IconGlyph;
use crate::{GuiShellAction, GuiSketchConstraint, GuiSketchTool};

pub(crate) fn action_glyph(action: &GuiShellAction) -> Option<IconGlyph> {
    Some(match action {
        GuiShellAction::Command(id) => return command_glyph(id),
        GuiShellAction::RunCommand(id) => {
            return action_glyph(&GuiShellAction::from_command_id(id)?);
        }
        GuiShellAction::NewPart => IconGlyph::NewPart,
        GuiShellAction::NewDocumentWindow => IconGlyph::NewWindow,
        GuiShellAction::DeleteSketchSelection => IconGlyph::Delete,
        GuiShellAction::ChooseSketchPlane => IconGlyph::CreateSketch,
        GuiShellAction::FinishSketch => IconGlyph::FinishSketch,
        GuiShellAction::PlaceSketchTool(tool) => tool_glyph(*tool),
        GuiShellAction::ConstrainSketch(constraint) => constraint_glyph(*constraint),
        GuiShellAction::Dimension(crate::GuiDimensionAction::Start) => IconGlyph::Dimension,
        GuiShellAction::Home => IconGlyph::Home,
        GuiShellAction::Save => IconGlyph::Save,
        GuiShellAction::UpdatePart => IconGlyph::Update,
        GuiShellAction::OpenIProperties => IconGlyph::Preferences,
        GuiShellAction::Undo => IconGlyph::Undo,
        GuiShellAction::Redo => IconGlyph::Redo,
        GuiShellAction::OpenExtrude => IconGlyph::Extrude,
        GuiShellAction::OpenFillet => IconGlyph::Fillet,
        GuiShellAction::OpenChamfer => IconGlyph::Chamfer,
        GuiShellAction::OpenShellFeature => IconGlyph::Shell,
        GuiShellAction::OpenMoveBody => IconGlyph::Move,
        GuiShellAction::OpenOffsetPlane => IconGlyph::WorkPlane,
        GuiShellAction::Appearance(crate::GuiAppearanceAction::OpenBrowser) => {
            IconGlyph::AppearanceBrowser
        }
        GuiShellAction::OpenHistoryBrowser => IconGlyph::Undo,
        GuiShellAction::OpenPreciseInput => IconGlyph::PreciseInput,
        GuiShellAction::OpenSelectionFilter => IconGlyph::Find,
        GuiShellAction::OpenAssemblyBom => IconGlyph::BillOfMaterials,
        GuiShellAction::LookAtSelection => IconGlyph::Home,
        GuiShellAction::ToggleSketchFormat(
            crate::declarative::view_models::sketch::GuiSketchCurveFormat::Construction,
        ) => IconGlyph::Construction,
        GuiShellAction::ToggleSketchFormat(
            crate::declarative::view_models::sketch::GuiSketchCurveFormat::Centerline,
        ) => IconGlyph::Centerline,
        _ => return None,
    })
}

pub(crate) fn command_glyph(id: &str) -> Option<IconGlyph> {
    Some(match id {
        "Assembly.Return" => IconGlyph::FinishSketch,
        "Create.Extrude" | "Part.Extrude" => IconGlyph::Extrude,
        "Create.Revolve" => IconGlyph::Revolve,
        "Create.Sweep" => IconGlyph::Sweep,
        "Create.Loft" => IconGlyph::Loft,
        "Create.Coil" => IconGlyph::Coil,
        "Create.Emboss" => IconGlyph::Emboss,
        "Create.Derive" => IconGlyph::Derive,
        "Create.Rib" => IconGlyph::Rib,
        "Create.Decal" => IconGlyph::Decal,
        "Create.Import" => IconGlyph::Import,
        "Create.Unwrap" => IconGlyph::Unwrap,
        "Modify.Fillet" | "Part.Fillet" => IconGlyph::Fillet,
        "Modify.Chamfer" | "Part.Chamfer" => IconGlyph::Chamfer,
        "Modify.Shell" | "Part.Shell" => IconGlyph::Shell,
        "Modify.MoveBodies" | "Part.MoveBodies" => IconGlyph::Move,
        "Modify.Hole" => IconGlyph::Hole,
        "Modify.Slot" => IconGlyph::SlotCenterToCenter,
        "Modify.Combine" => IconGlyph::ExtrudeJoin,
        "Modify.Draft" => IconGlyph::Chamfer,
        "Modify.Thread" => IconGlyph::Thread,
        "Modify.DeleteFace" => IconGlyph::DeleteFace,
        "Modify.Thicken" => IconGlyph::Shell,
        "Modify.Split" => IconGlyph::Split,
        "Modify.DirectEdit" => IconGlyph::DirectEdit,
        "Modify.Mark" => IconGlyph::Mark,
        "Modify.Finish" => IconGlyph::Finish,
        "Pattern.Rectangular" => IconGlyph::RectangularPattern,
        "Pattern.Circular" => IconGlyph::CircularPattern,
        "Pattern.Mirror" => IconGlyph::Mirror,
        "Surface.Stitch" => IconGlyph::Stitch,
        "Surface.BoundaryPatch" => IconGlyph::BoundaryPatch,
        "Surface.RuledSurface" => IconGlyph::RuledSurface,
        "Surface.Trim" => IconGlyph::Trim,
        "Surface.Extend" => IconGlyph::Trim,
        "Surface.Sculpt" => IconGlyph::Sculpt,
        "Surface.ReplaceFace" => IconGlyph::ReplaceFace,
        "Work.Plane" => IconGlyph::WorkPlane,
        "Work.Axis" => IconGlyph::WorkAxis,
        "Work.Point" => IconGlyph::WorkPoint,
        "Work.UCS" => IconGlyph::WorkCoordinateSystem,
        "Assembly.Extrude" => IconGlyph::Extrude,
        "Assembly.Revolve" => IconGlyph::Revolve,
        "Assembly.Hole" => IconGlyph::Hole,
        "Assembly.Fillet" => IconGlyph::Fillet,
        "Assembly.Chamfer" => IconGlyph::Chamfer,
        "Assembly.Constraint" => IconGlyph::Coincident,
        "Assembly.Joint" => IconGlyph::ConstraintScope,
        "Assembly.Mirror" => IconGlyph::Mirror,
        "Assembly.Pattern" => IconGlyph::RectangularPattern,
        "Assembly.FreeMove" => IconGlyph::FreeMove,
        "Assembly.CreateInPlace" => IconGlyph::CreateInPlaceComponent,
        "Part.Simplify" | "Assembly.Simplify" => IconGlyph::Simplify,
        "Sketch3D.Start" => IconGlyph::CreateSketch,
        "Sketch3D.Line" => IconGlyph::Line,
        "Sketch3D.Spline" => IconGlyph::SplineInterpolation,
        "Sketch3D.Dimension" => IconGlyph::Dimension,
        "Sketch3D.Coincident" => IconGlyph::Coincident,
        "Sketch3D.Parallel" => IconGlyph::Parallel,
        "Sketch3D.Perpendicular" => IconGlyph::Perpendicular,
        "Sketch3D.Tangent" => IconGlyph::Tangent,
        "Sketch3D.Smooth" => IconGlyph::Smooth,
        "Sketch3D.Equal" => IconGlyph::Equal,
        "Sketch3D.Fix" => IconGlyph::Fix,
        "Sketch3D.Trim" => IconGlyph::Trim,
        "Sketch3D.Extend" => IconGlyph::Trim,
        "Sketch3D.Split" => IconGlyph::Split,
        "Sketch3D.Move" => IconGlyph::Move,
        "Sketch.Move" => IconGlyph::Move,
        "Sketch.Copy" => IconGlyph::Copy,
        "Sketch.Rotate" => IconGlyph::Rotate,
        "Sketch.CircularPattern" => IconGlyph::CircularPattern,
        "Sketch.RectangularPattern" => IconGlyph::RectangularPattern,
        "Sketch.Scale" => IconGlyph::Scale,
        "Sketch.Stretch" => IconGlyph::Stretch,
        "Sketch.Offset" => IconGlyph::Offset,
        "Sketch.ProjectGeometry" => IconGlyph::ProjectGeometry,
        "Sketch.Trim" | "Sketch.Extend" => IconGlyph::Trim,
        "Sketch.Split" => IconGlyph::Split,
        "Sketch.Mirror" => IconGlyph::Mirror,
        "Sketch.AutoDimension" => IconGlyph::AutoDimension,
        "Inspect.Measure" => IconGlyph::Measure,
        "Inspect.Zebra" => IconGlyph::Zebra,
        _ => return None,
    })
}

fn tool_glyph(tool: GuiSketchTool) -> IconGlyph {
    match tool {
        GuiSketchTool::Line => IconGlyph::Line,
        GuiSketchTool::MidpointLine => IconGlyph::MidpointLine,
        GuiSketchTool::Rectangle => IconGlyph::Rectangle,
        GuiSketchTool::CenterRectangle => IconGlyph::CenterRectangle,
        GuiSketchTool::ThreePointRectangle => IconGlyph::ThreePointRectangle,
        GuiSketchTool::ThreePointCenterRectangle => IconGlyph::ThreePointCenterRectangle,
        GuiSketchTool::Circle | GuiSketchTool::ThreePointCircle | GuiSketchTool::TangentCircle => {
            IconGlyph::Circle
        }
        GuiSketchTool::CenterPointArc => IconGlyph::CenterPointArc,
        GuiSketchTool::ThreePointArc | GuiSketchTool::TangentArc => IconGlyph::Arc,
        GuiSketchTool::Point => IconGlyph::Point,
        GuiSketchTool::Ellipse => IconGlyph::Ellipse,
        GuiSketchTool::Polygon => IconGlyph::Polygon,
        GuiSketchTool::SlotCenterToCenter => IconGlyph::SlotCenterToCenter,
        GuiSketchTool::SlotOverall => IconGlyph::SlotOverall,
        GuiSketchTool::SlotCenterPoint => IconGlyph::SlotCenterPoint,
        GuiSketchTool::SlotArc => IconGlyph::SlotArc,
        GuiSketchTool::SlotCenterPointArc => IconGlyph::SlotCenterPointArc,
        GuiSketchTool::SplineInterpolation | GuiSketchTool::SplineControlVertex => {
            IconGlyph::SplineInterpolation
        }
        GuiSketchTool::BridgeCurve => IconGlyph::BridgeCurve,
        GuiSketchTool::Fillet => IconGlyph::SketchFillet,
        GuiSketchTool::Chamfer => IconGlyph::SketchChamfer,
        GuiSketchTool::Text | GuiSketchTool::GeometryText => IconGlyph::SketchText,
        GuiSketchTool::EquationCurve => IconGlyph::OnCurve,
    }
}

fn constraint_glyph(constraint: GuiSketchConstraint) -> IconGlyph {
    match constraint {
        GuiSketchConstraint::Horizontal => IconGlyph::Horizontal,
        GuiSketchConstraint::Vertical => IconGlyph::Vertical,
        GuiSketchConstraint::Coincident => IconGlyph::Coincident,
        GuiSketchConstraint::Fix => IconGlyph::Fix,
        GuiSketchConstraint::Parallel => IconGlyph::Parallel,
        GuiSketchConstraint::Perpendicular => IconGlyph::Perpendicular,
        GuiSketchConstraint::Collinear => IconGlyph::Collinear,
        GuiSketchConstraint::Equal => IconGlyph::Equal,
        GuiSketchConstraint::Concentric => IconGlyph::Concentric,
        GuiSketchConstraint::Tangent => IconGlyph::Tangent,
        GuiSketchConstraint::Symmetric => IconGlyph::Symmetric,
        GuiSketchConstraint::Smooth => IconGlyph::Smooth,
    }
}
