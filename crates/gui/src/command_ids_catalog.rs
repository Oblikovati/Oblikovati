// SPDX-License-Identifier: GPL-2.0-only
//! Canonical command-ID to `GuiShellAction` dispatch table.
use crate::declarative::view_models::sketch::GuiSketchCurveFormat as SketchCurveFormat;
use crate::{
    GuiCubeFace, GuiDimensionAction, GuiDocumentTemplate, GuiOrientCommand, GuiShellAction,
    GuiSketchConstraint, GuiSketchTool, GuiTemplateKind, GuiTemplateUnits,
};

pub(crate) fn resolve_command_id(id: &str) -> Option<GuiShellAction> {
    resolve_sketch(id)
        .or_else(|| resolve_part(id))
        .or_else(|| resolve_env_and_view(id))
}

fn resolve_sketch(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "Sketch.Line" | "sketch-line" => A::PlaceSketchTool(GuiSketchTool::Line),
        "Sketch.MidpointLine" | "sketch-midpoint-line" => {
            A::PlaceSketchTool(GuiSketchTool::MidpointLine)
        }
        "Sketch.Circle" | "sketch-circle" => A::PlaceSketchTool(GuiSketchTool::Circle),
        "Sketch.Circle.ThreePoint" | "sketch-three-point-circle" => {
            A::PlaceSketchTool(GuiSketchTool::ThreePointCircle)
        }
        "Sketch.Arc" | "sketch-three-point-arc" => A::PlaceSketchTool(GuiSketchTool::ThreePointArc),
        "Sketch.Arc.CenterPoint" | "sketch-center-arc" => {
            A::PlaceSketchTool(GuiSketchTool::CenterPointArc)
        }
        "Sketch.Rectangle" | "sketch-rectangle" => A::PlaceSketchTool(GuiSketchTool::Rectangle),
        "Sketch.Rectangle.Center" | "sketch-center-rectangle" => {
            A::PlaceSketchTool(GuiSketchTool::CenterRectangle)
        }
        "Sketch.Rectangle.ThreePoint" | "sketch-three-point-rectangle" => {
            A::PlaceSketchTool(GuiSketchTool::ThreePointRectangle)
        }
        "Sketch.Rectangle.ThreePointCenter" | "sketch-three-point-center-rectangle" => {
            A::PlaceSketchTool(GuiSketchTool::ThreePointCenterRectangle)
        }
        "Sketch.Point" | "sketch-point" => A::PlaceSketchTool(GuiSketchTool::Point),
        "Sketch.Polygon" | "sketch-polygon" => A::PlaceSketchTool(GuiSketchTool::Polygon),
        "Sketch.Ellipse" | "sketch-ellipse" => A::PlaceSketchTool(GuiSketchTool::Ellipse),
        "Sketch.Spline" | "sketch-spline-interpolation" => {
            A::PlaceSketchTool(GuiSketchTool::SplineInterpolation)
        }
        "Sketch.Slot" | "sketch-slot-center-to-center" => {
            A::PlaceSketchTool(GuiSketchTool::SlotCenterToCenter)
        }
        "Sketch.Slot.Arc" | "sketch-slot-arc" => A::PlaceSketchTool(GuiSketchTool::SlotArc),
        "Sketch.Text" | "sketch-text" => A::PlaceSketchTool(GuiSketchTool::Text),
        "Sketch.Dimension" | "dimension" => A::Dimension(GuiDimensionAction::Start),
        "Sketch.AutoDimension" => A::Command("Sketch.AutoDimension"),
        "Sketch.Centerline" => A::ToggleSketchFormat(SketchCurveFormat::Centerline),
        "Sketch.Construction" => A::ToggleSketchFormat(SketchCurveFormat::Construction),
        "Sketch.Project" | "Sketch.ProjectGeometry" | "sketch-project-geometry" => {
            A::Command("Sketch.ProjectGeometry")
        }
        "Sketch.Create2D" => A::ChooseSketchPlane,
        "Sketch.Create3D" => A::Command("Sketch3D.Start"),
        "Sketch.Finish" => A::FinishSketch,
        "Sketch.Fillet" | "sketch-fillet" => A::PlaceSketchTool(GuiSketchTool::Fillet),
        "Sketch.Chamfer" | "sketch-chamfer" => A::PlaceSketchTool(GuiSketchTool::Chamfer),
        "Sketch.Trim" | "sketch-trim" => A::Command("Sketch.Trim"),
        "Sketch.Extend" | "sketch-extend" => A::Command("Sketch.Extend"),
        "Sketch.Split" | "sketch-split" => A::Command("Sketch.Split"),
        "Sketch.Offset" | "sketch-offset" => A::Command("Sketch.Offset"),
        "Sketch.Move" | "sketch-move" => A::Command("Sketch.Move"),
        "Sketch.Copy" | "sketch-copy" => A::Command("Sketch.Copy"),
        "Sketch.Rotate" | "sketch-rotate" => A::Command("Sketch.Rotate"),
        "Sketch.Scale" | "sketch-scale" => A::Command("Sketch.Scale"),
        "Sketch.Stretch" | "sketch-stretch" => A::Command("Sketch.Stretch"),
        "Sketch.Mirror" | "sketch-mirror" => A::Command("Sketch.Mirror"),
        "Sketch.CircularPattern" => A::Command("Sketch.CircularPattern"),
        "Sketch.Constrain.Coincident" | "Sketch.Coincident" => {
            A::ConstrainSketch(GuiSketchConstraint::Coincident)
        }
        "Sketch.Constrain.Collinear" => A::ConstrainSketch(GuiSketchConstraint::Collinear),
        "Sketch.Constrain.Concentric" => A::ConstrainSketch(GuiSketchConstraint::Concentric),
        "Sketch.Constrain.Fix" => A::ConstrainSketch(GuiSketchConstraint::Fix),
        "Sketch.Constrain.Parallel" => A::ConstrainSketch(GuiSketchConstraint::Parallel),
        "Sketch.Constrain.Perpendicular" => A::ConstrainSketch(GuiSketchConstraint::Perpendicular),
        "Sketch.Constrain.Horizontal" => A::ConstrainSketch(GuiSketchConstraint::Horizontal),
        "Sketch.Constrain.Vertical" => A::ConstrainSketch(GuiSketchConstraint::Vertical),
        "Sketch.Constrain.Tangent" => A::ConstrainSketch(GuiSketchConstraint::Tangent),
        "Sketch.Constrain.Smooth" | "Sketch.Smooth" => {
            A::ConstrainSketch(GuiSketchConstraint::Smooth)
        }
        "Sketch.Constrain.Symmetric" => A::ConstrainSketch(GuiSketchConstraint::Symmetric),
        "Sketch.Constrain.Equal" => A::ConstrainSketch(GuiSketchConstraint::Equal),
        "Sketch3D.Line" => A::Command("Sketch3D.Line"),
        _ => return None,
    })
}

fn resolve_part(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "Create.Extrude" | "Part.Extrude" | "extrude" => A::OpenExtrude,
        "Create.Revolve" | "Part.Revolve" => A::Command("Create.Revolve"),
        "Create.Sweep" | "Part.Sweep" => A::Command("Create.Sweep"),
        "Create.Loft" | "Part.Loft" => A::Command("Create.Loft"),
        "Create.Coil" => A::Command("Create.Coil"),
        "Create.Emboss" => A::Command("Create.Emboss"),
        "Create.Rib" => A::Command("Create.Rib"),
        "Create.Decal" => A::Command("Create.Decal"),
        "Create.Derive" => A::Command("Create.Derive"),
        "Modify.Fillet" | "Part.Fillet" | "fillet" => A::OpenFillet,
        "Modify.Chamfer" | "Part.Chamfer" | "chamfer" => A::OpenChamfer,
        "Modify.Shell" | "Part.Shell" => A::OpenShellFeature,
        "Modify.Hole" | "Part.Hole" => A::Command("Modify.Hole"),
        "Modify.Slot" => A::Command("Modify.Slot"),
        "Modify.Combine" => A::Command("Modify.Combine"),
        "Modify.Draft" => A::Command("Modify.Draft"),
        "Modify.Thread" => A::Command("Modify.Thread"),
        "Modify.DeleteFace" => A::Command("Modify.DeleteFace"),
        "Modify.Thicken" => A::Command("Modify.Thicken"),
        "Modify.Split" => A::Command("Modify.Split"),
        "Modify.DirectEdit" => A::Command("Modify.DirectEdit"),
        "Modify.MoveBodies" => A::OpenMoveBody,
        "Pattern.Rectangular" => A::Command("Pattern.Rectangular"),
        "Pattern.Circular" => A::Command("Pattern.Circular"),
        "Pattern.Mirror" => A::Command("Pattern.Mirror"),
        "Work.Plane" | "WorkPlane.Offset" => A::Command("WorkPlane.Offset"),
        "WorkPlane.Midplane" => A::Command("WorkPlane.Midplane"),
        "Work.Axis" => A::Command("Work.Axis"),
        "Work.Point" => A::Command("Work.Point"),
        "Work.UCS" => A::Command("Work.UCS"),
        "Surface.Stitch" => A::Command("Surface.Stitch"),
        "Surface.BoundaryPatch" | "Surface.Patch" => A::Command("Surface.BoundaryPatch"),
        "Surface.RuledSurface" | "Surface.Ruled" => A::Command("Surface.RuledSurface"),
        "Surface.Trim" => A::Command("Surface.Trim"),
        "Surface.Extend" => A::Command("Surface.Extend"),
        "Surface.Sculpt" => A::Command("Surface.Sculpt"),
        "Surface.ReplaceFace" => A::Command("Surface.ReplaceFace"),
        "Surface.Skin" => A::Command("Surface.Skin"),
        "Surface.Rail" => A::Command("Surface.Rail"),
        "Surface.Square" => A::Command("Surface.Square"),
        "Surface.CvCurve" => A::Command("Surface.CvCurve"),
        "Surface.EditCvs" => A::Command("Surface.EditCvs"),
        "Surface.FitNurbsFromMesh" => A::Command("Surface.FitNurbsFromMesh"),
        "Surface.Symmetry" => A::Command("Surface.Symmetry"),
        "Assembly.Constraint" | "Assembly.Mate" => A::Command("Assembly.Constraint"),
        "Assembly.Joint" | "Assembly.JointRigid" => A::Command("Assembly.Joint"),
        "Assembly.Mirror" => A::Command("Assembly.Mirror"),
        "Assembly.Pattern" => A::Command("Assembly.Pattern"),
        "Assembly.BOM" => A::OpenAssemblyBom,
        "Assembly.FreeMove" => A::Command("Assembly.FreeMove"),
        _ => return None,
    })
}

fn resolve_env_and_view(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "File.NewPart" | "GetStarted.NewPart" => A::NewPart,
        "File.NewAssembly" => A::CreateDocument(GuiDocumentTemplate {
            kind: GuiTemplateKind::Assembly,
            units: GuiTemplateUnits::Metric,
        }),
        "File.NewDrawing" => A::CreateDocument(GuiDocumentTemplate {
            kind: GuiTemplateKind::Drawing,
            units: GuiTemplateUnits::Metric,
        }),
        "File.Save" | "file.save" => A::Save,
        "Edit.Undo" | "edit.undo" | "undo" => A::Undo,
        "Edit.Redo" | "edit.redo" | "redo" => A::Redo,
        "View.Home" | "view-home" => A::Home,
        "View.Front" | "View.Orient.Front" => A::OrientView {
            command: GuiOrientCommand::Face(GuiCubeFace::Front),
            fit: true,
            animate: true,
        },
        "View.Top" => A::OrientView {
            command: GuiOrientCommand::Face(GuiCubeFace::Top),
            fit: true,
            animate: true,
        },
        "View.Right" => A::OrientView {
            command: GuiOrientCommand::Face(GuiCubeFace::Right),
            fit: true,
            animate: true,
        },
        "View.LookAt" => A::LookAtSelection,
        "View.ZoomAll" => A::Command("View.ZoomAll"),
        "Manage.Update" => A::UpdatePart,
        "Tools.CommandBar" | "View.CommandWindow" => A::Command("Tools.CommandBar"),
        "Tools.IProperties" => A::OpenIProperties,
        "Tools.HistoryBrowser" => A::OpenHistoryBrowser,
        "Tools.SelectionFilter" => A::OpenSelectionFilter,
        _ => return None,
    })
}
