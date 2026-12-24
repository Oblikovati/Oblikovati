// SPDX-License-Identifier: GPL-2.0-only
//! Canonical command-ID to `GuiShellAction` dispatch table.
use crate::declarative::view_models::sketch::GuiSketchCurveFormat as SketchCurveFormat;
use crate::{
    GuiCubeFace, GuiDimensionAction, GuiDocumentTemplate, GuiNavigationMode, GuiOrientCommand,
    GuiShellAction, GuiSketchConstraint, GuiSketchTool, GuiTemplateKind, GuiTemplateUnits,
    GuiViewCommand,
};

pub(crate) fn resolve_command_id(id: &str) -> Option<GuiShellAction> {
    resolve_sketch(id)
        .or_else(|| resolve_part(id))
        .or_else(|| resolve_env_and_view(id))
}

/// Sketch placement tool command IDs (canonical `Sketch.*` id and its legacy ribbon alias).
const SKETCH_TOOL_IDS: &[(&str, GuiSketchTool)] = &[
    ("Sketch.Line", GuiSketchTool::Line),
    ("sketch-line", GuiSketchTool::Line),
    ("Sketch.MidpointLine", GuiSketchTool::MidpointLine),
    ("sketch-midpoint-line", GuiSketchTool::MidpointLine),
    ("Sketch.Circle", GuiSketchTool::Circle),
    ("sketch-circle", GuiSketchTool::Circle),
    ("Sketch.Circle.ThreePoint", GuiSketchTool::ThreePointCircle),
    ("sketch-three-point-circle", GuiSketchTool::ThreePointCircle),
    ("Sketch.Arc", GuiSketchTool::ThreePointArc),
    ("Sketch.ThreePointArc", GuiSketchTool::ThreePointArc),
    ("sketch-three-point-arc", GuiSketchTool::ThreePointArc),
    ("Sketch.Arc.CenterPoint", GuiSketchTool::CenterPointArc),
    ("sketch-center-arc", GuiSketchTool::CenterPointArc),
    ("Sketch.Rectangle", GuiSketchTool::Rectangle),
    ("sketch-rectangle", GuiSketchTool::Rectangle),
    ("Sketch.Rectangle.Center", GuiSketchTool::CenterRectangle),
    ("sketch-center-rectangle", GuiSketchTool::CenterRectangle),
    (
        "Sketch.Rectangle.ThreePoint",
        GuiSketchTool::ThreePointRectangle,
    ),
    (
        "sketch-three-point-rectangle",
        GuiSketchTool::ThreePointRectangle,
    ),
    (
        "Sketch.Rectangle.ThreePointCenter",
        GuiSketchTool::ThreePointCenterRectangle,
    ),
    (
        "sketch-three-point-center-rectangle",
        GuiSketchTool::ThreePointCenterRectangle,
    ),
    ("Sketch.Point", GuiSketchTool::Point),
    ("sketch-point", GuiSketchTool::Point),
    ("Sketch.Polygon", GuiSketchTool::Polygon),
    ("sketch-polygon", GuiSketchTool::Polygon),
    ("Sketch.Ellipse", GuiSketchTool::Ellipse),
    ("sketch-ellipse", GuiSketchTool::Ellipse),
    ("Sketch.Spline", GuiSketchTool::SplineInterpolation),
    (
        "sketch-spline-interpolation",
        GuiSketchTool::SplineInterpolation,
    ),
    ("Sketch.Slot", GuiSketchTool::SlotCenterToCenter),
    ("Sketch.StraightSlot", GuiSketchTool::SlotCenterToCenter),
    (
        "sketch-slot-center-to-center",
        GuiSketchTool::SlotCenterToCenter,
    ),
    ("Sketch.Slot.Arc", GuiSketchTool::SlotArc),
    ("sketch-slot-arc", GuiSketchTool::SlotArc),
    ("Sketch.Text", GuiSketchTool::Text),
    ("sketch-text", GuiSketchTool::Text),
    ("Sketch.Fillet", GuiSketchTool::Fillet),
    ("sketch-fillet", GuiSketchTool::Fillet),
    ("Sketch.Chamfer", GuiSketchTool::Chamfer),
    ("sketch-chamfer", GuiSketchTool::Chamfer),
];

/// Geometric constraint command IDs (canonical `Sketch.*` id and its `constraint-*` alias).
const SKETCH_CONSTRAINT_IDS: &[(&str, GuiSketchConstraint)] = &[
    ("Sketch.Coincident", GuiSketchConstraint::Coincident),
    ("constraint-coincident", GuiSketchConstraint::Coincident),
    ("Sketch.Collinear", GuiSketchConstraint::Collinear),
    ("constraint-collinear", GuiSketchConstraint::Collinear),
    ("Sketch.Concentric", GuiSketchConstraint::Concentric),
    ("constraint-concentric", GuiSketchConstraint::Concentric),
    ("Sketch.Equal", GuiSketchConstraint::Equal),
    ("constraint-equal", GuiSketchConstraint::Equal),
    ("Sketch.Fix", GuiSketchConstraint::Fix),
    ("constraint-fix", GuiSketchConstraint::Fix),
    ("Sketch.Horizontal", GuiSketchConstraint::Horizontal),
    ("constraint-horizontal", GuiSketchConstraint::Horizontal),
    ("Sketch.Vertical", GuiSketchConstraint::Vertical),
    ("constraint-vertical", GuiSketchConstraint::Vertical),
    ("Sketch.Parallel", GuiSketchConstraint::Parallel),
    ("constraint-parallel", GuiSketchConstraint::Parallel),
    ("Sketch.Perpendicular", GuiSketchConstraint::Perpendicular),
    (
        "constraint-perpendicular",
        GuiSketchConstraint::Perpendicular,
    ),
    ("Sketch.Tangent", GuiSketchConstraint::Tangent),
    ("constraint-tangent", GuiSketchConstraint::Tangent),
    ("Sketch.Symmetric", GuiSketchConstraint::Symmetric),
    ("constraint-symmetric", GuiSketchConstraint::Symmetric),
    ("Sketch.Smooth", GuiSketchConstraint::Smooth),
    (
        "Sketch.Constrain.Coincident",
        GuiSketchConstraint::Coincident,
    ),
    ("Sketch.Constrain.Collinear", GuiSketchConstraint::Collinear),
    (
        "Sketch.Constrain.Concentric",
        GuiSketchConstraint::Concentric,
    ),
    ("Sketch.Constrain.Fix", GuiSketchConstraint::Fix),
    ("Sketch.Constrain.Parallel", GuiSketchConstraint::Parallel),
    (
        "Sketch.Constrain.Perpendicular",
        GuiSketchConstraint::Perpendicular,
    ),
    (
        "Sketch.Constrain.Horizontal",
        GuiSketchConstraint::Horizontal,
    ),
    ("Sketch.Constrain.Vertical", GuiSketchConstraint::Vertical),
    ("Sketch.Constrain.Tangent", GuiSketchConstraint::Tangent),
    ("Sketch.Constrain.Smooth", GuiSketchConstraint::Smooth),
    ("Sketch.Constrain.Symmetric", GuiSketchConstraint::Symmetric),
    ("Sketch.Constrain.Equal", GuiSketchConstraint::Equal),
];

fn lookup_id<T: Copy>(table: &[(&str, T)], id: &str) -> Option<T> {
    table.iter().find(|(key, _)| *key == id).map(|(_, v)| *v)
}

fn resolve_sketch(id: &str) -> Option<GuiShellAction> {
    lookup_id(SKETCH_TOOL_IDS, id)
        .map(GuiShellAction::PlaceSketchTool)
        .or_else(|| lookup_id(SKETCH_CONSTRAINT_IDS, id).map(GuiShellAction::ConstrainSketch))
        .or_else(|| resolve_sketch_session(id))
        .or_else(|| resolve_sketch_modify(id))
}

fn resolve_sketch_session(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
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
        "Sketch.PreciseInput" => A::OpenPreciseInput,
        "Sketch3D.Line" => A::Command("Sketch3D.Line"),
        "Sketch3D.Finish" => A::Command("Sketch3D.Finish"),
        _ => return None,
    })
}

fn resolve_sketch_modify(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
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
        "Assembly.CreateSketch" => A::ChooseSketchPlane,
        "Assembly.Extrude" => A::Command("Assembly.Extrude"),
        "Assembly.Revolve" => A::Command("Assembly.Revolve"),
        "Assembly.Hole" => A::Command("Assembly.Hole"),
        "Assembly.Fillet" => A::Command("Assembly.Fillet"),
        "Assembly.Chamfer" => A::Command("Assembly.Chamfer"),
        "Assembly.Mirror" => A::Command("Assembly.Mirror"),
        "Assembly.Pattern" => A::Command("Assembly.Pattern"),
        "Assembly.BOM" => A::OpenAssemblyBom,
        "Assembly.FreeMove" => A::Command("Assembly.FreeMove"),
        _ => return None,
    })
}

fn navigate(mode: GuiNavigationMode) -> GuiShellAction {
    GuiShellAction::ViewCommand(GuiViewCommand::Navigate(Some(mode)))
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
        "View.Pan" => navigate(GuiNavigationMode::Pan),
        "View.Zoom" => navigate(GuiNavigationMode::Zoom),
        "View.ZoomWindow" => navigate(GuiNavigationMode::ZoomWindow),
        "View.ZoomSelected" => navigate(GuiNavigationMode::ZoomSelected),
        "View.Orbit" => navigate(GuiNavigationMode::Orbit),
        "View.ConstrainedOrbit" => navigate(GuiNavigationMode::ConstrainedOrbit),
        "View.ZoomAll" => A::Command("View.ZoomAll"),
        "Manage.Update" => A::UpdatePart,
        "Tools.CommandBar" | "View.CommandWindow" => A::Command("Tools.CommandBar"),
        "Tools.IProperties" => A::OpenIProperties,
        "Tools.HistoryBrowser" => A::OpenHistoryBrowser,
        "Tools.SelectionFilter" => A::OpenSelectionFilter,
        _ => return None,
    })
}
