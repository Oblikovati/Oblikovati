// SPDX-License-Identifier: GPL-2.0-only
//! Mapping from shell actions, sketch tools, and constraints to ribbon icon glyphs.
use super::IconGlyph;
use crate::{GuiShellAction, GuiSketchConstraint, GuiSketchTool};

pub(crate) fn action_glyph(action: &GuiShellAction) -> Option<IconGlyph> {
    use crate::declarative::view_models::sketch::GuiSketchCurveFormat as Fmt;
    Some(match action {
        GuiShellAction::Command(id) => return command_glyph(id),
        GuiShellAction::RunCommand(id) => return command_glyph(id),
        GuiShellAction::PlaceSketchTool(tool) => tool_glyph(*tool),
        GuiShellAction::ConstrainSketch(constraint) => constraint_glyph(*constraint),
        GuiShellAction::Dimension(crate::GuiDimensionAction::Start) => IconGlyph::Dimension,
        GuiShellAction::Appearance(crate::GuiAppearanceAction::OpenBrowser) => {
            IconGlyph::AppearanceBrowser
        }
        GuiShellAction::ToggleSketchFormat(Fmt::Construction) => IconGlyph::Construction,
        GuiShellAction::ToggleSketchFormat(Fmt::Centerline) => IconGlyph::Centerline,
        GuiShellAction::ToggleCenterPointFormat => IconGlyph::CenterPoint,
        _ => return simple_action_glyph(action),
    })
}

fn simple_action_glyph(action: &GuiShellAction) -> Option<IconGlyph> {
    Some(match action {
        GuiShellAction::NewPart => IconGlyph::NewPart,
        GuiShellAction::NewDocumentWindow => IconGlyph::NewWindow,
        GuiShellAction::DeleteSketchSelection => IconGlyph::Delete,
        GuiShellAction::ChooseSketchPlane => IconGlyph::CreateSketch,
        GuiShellAction::FinishSketch => IconGlyph::FinishSketch,
        GuiShellAction::Home | GuiShellAction::LookAtSelection => IconGlyph::Home,
        GuiShellAction::Save => IconGlyph::Save,
        GuiShellAction::UpdatePart => IconGlyph::Update,
        GuiShellAction::OpenIProperties => IconGlyph::Preferences,
        GuiShellAction::Undo | GuiShellAction::OpenHistoryBrowser => IconGlyph::Undo,
        GuiShellAction::Redo => IconGlyph::Redo,
        GuiShellAction::OpenPreciseInput => IconGlyph::PreciseInput,
        GuiShellAction::OpenSelectionFilter => IconGlyph::Find,
        GuiShellAction::OpenAssemblyBom => IconGlyph::BillOfMaterials,
        _ => return feature_action_glyph(action),
    })
}

fn feature_action_glyph(action: &GuiShellAction) -> Option<IconGlyph> {
    Some(match action {
        GuiShellAction::OpenExtrude => IconGlyph::Extrude,
        GuiShellAction::OpenFillet => IconGlyph::Fillet,
        GuiShellAction::OpenChamfer => IconGlyph::Chamfer,
        GuiShellAction::OpenShellFeature => IconGlyph::Shell,
        GuiShellAction::OpenMoveBody => IconGlyph::Move,
        GuiShellAction::OpenOffsetPlane => IconGlyph::WorkPlane,
        _ => return None,
    })
}

const COMMAND_GLYPHS: &[(&str, IconGlyph)] = &[
    ("Assembly.Return", IconGlyph::FinishSketch),
    ("Create.Extrude", IconGlyph::Extrude),
    ("Part.Extrude", IconGlyph::Extrude),
    ("Create.Revolve", IconGlyph::Revolve),
    ("Create.Sweep", IconGlyph::Sweep),
    ("Create.Loft", IconGlyph::Loft),
    ("Create.Coil", IconGlyph::Coil),
    ("Create.Emboss", IconGlyph::Emboss),
    ("Create.Derive", IconGlyph::Derive),
    ("Create.Rib", IconGlyph::Rib),
    ("Create.Decal", IconGlyph::Decal),
    ("Create.Import", IconGlyph::Import),
    ("Create.Unwrap", IconGlyph::Unwrap),
    ("Create.Primitive.Box", IconGlyph::FreeformBox),
    ("Create.Primitive.Cylinder", IconGlyph::FreeformCylinder),
    ("Create.Primitive.Sphere", IconGlyph::FreeformSphere),
    ("Create.Primitive.Torus", IconGlyph::FreeformTorus),
    ("Modify.Fillet", IconGlyph::Fillet),
    ("Part.Fillet", IconGlyph::Fillet),
    ("Modify.Chamfer", IconGlyph::Chamfer),
    ("Part.Chamfer", IconGlyph::Chamfer),
    ("Modify.Shell", IconGlyph::Shell),
    ("Part.Shell", IconGlyph::Shell),
    ("Modify.MoveBodies", IconGlyph::Move),
    ("Part.MoveBodies", IconGlyph::Move),
    ("Modify.Hole", IconGlyph::Hole),
    ("Modify.Slot", IconGlyph::SlotCenterToCenter),
    ("Modify.Combine", IconGlyph::ExtrudeJoin),
    ("Modify.Draft", IconGlyph::Chamfer),
    ("Modify.Thread", IconGlyph::Thread),
    ("Modify.DeleteFace", IconGlyph::DeleteFace),
    ("Modify.Thicken", IconGlyph::Shell),
    ("Modify.Split", IconGlyph::Split),
    ("Modify.DirectEdit", IconGlyph::DirectEdit),
    ("Modify.Mark", IconGlyph::Mark),
    ("Modify.Finish", IconGlyph::Finish),
    ("Pattern.Rectangular", IconGlyph::RectangularPattern),
    ("Pattern.Circular", IconGlyph::CircularPattern),
    ("Pattern.Mirror", IconGlyph::Mirror),
    ("Surface.Stitch", IconGlyph::Stitch),
    ("Surface.ShellStitch", IconGlyph::Stitch),
    ("Surface.BoundaryPatch", IconGlyph::BoundaryPatch),
    ("Surface.SetPlanar", IconGlyph::BoundaryPatch),
    ("Surface.RuledSurface", IconGlyph::RuledSurface),
    ("Surface.Trim", IconGlyph::Trim),
    ("Surface.Extend", IconGlyph::Trim),
    ("Surface.Sculpt", IconGlyph::Sculpt),
    ("Surface.ReplaceFace", IconGlyph::ReplaceFace),
    ("Work.Plane", IconGlyph::WorkPlane),
    ("Work.Axis", IconGlyph::WorkAxis),
    ("Work.Point", IconGlyph::WorkPoint),
    ("Work.UCS", IconGlyph::WorkCoordinateSystem),
    ("Assembly.Extrude", IconGlyph::Extrude),
    ("Assembly.Revolve", IconGlyph::Revolve),
    ("Assembly.Hole", IconGlyph::Hole),
    ("Assembly.Fillet", IconGlyph::Fillet),
    ("Assembly.Chamfer", IconGlyph::Chamfer),
    ("Assembly.Constraint", IconGlyph::Coincident),
    ("Assembly.Joint", IconGlyph::ConstraintScope),
    ("Assembly.Mirror", IconGlyph::Mirror),
    ("Assembly.Pattern", IconGlyph::RectangularPattern),
    ("Assembly.FreeMove", IconGlyph::FreeMove),
    ("Assembly.CreateInPlace", IconGlyph::CreateInPlaceComponent),
    ("Part.Simplify", IconGlyph::Simplify),
    ("Assembly.Simplify", IconGlyph::Simplify),
    ("Sketch3D.Start", IconGlyph::CreateSketch),
    ("Sketch3D.Line", IconGlyph::Line),
    ("Sketch3D.Spline", IconGlyph::SplineInterpolation),
    ("Sketch3D.Dimension", IconGlyph::Dimension),
    ("Sketch3D.Coincident", IconGlyph::Coincident),
    ("Sketch3D.Parallel", IconGlyph::Parallel),
    ("Sketch3D.Perpendicular", IconGlyph::Perpendicular),
    ("Sketch3D.Tangent", IconGlyph::Tangent),
    ("Sketch3D.Smooth", IconGlyph::Smooth),
    ("Sketch3D.Equal", IconGlyph::Equal),
    ("Sketch3D.Fix", IconGlyph::Fix),
    ("Sketch3D.Trim", IconGlyph::Trim),
    ("Sketch3D.Extend", IconGlyph::Trim),
    ("Sketch3D.Split", IconGlyph::Split),
    ("Sketch3D.Move", IconGlyph::Move),
    ("Sketch.Move", IconGlyph::Move),
    ("Sketch.Copy", IconGlyph::Copy),
    ("Sketch.Rotate", IconGlyph::Rotate),
    ("Sketch.CircularPattern", IconGlyph::CircularPattern),
    ("Sketch.RectangularPattern", IconGlyph::RectangularPattern),
    ("Sketch.Scale", IconGlyph::Scale),
    ("Sketch.Stretch", IconGlyph::Stretch),
    ("Sketch.Offset", IconGlyph::Offset),
    ("Sketch.ProjectGeometry", IconGlyph::ProjectGeometry),
    ("Sketch.Trim", IconGlyph::Trim),
    ("Sketch.Extend", IconGlyph::Trim),
    ("Sketch.Split", IconGlyph::Split),
    ("Sketch.Mirror", IconGlyph::Mirror),
    ("Sketch.AutoDimension", IconGlyph::AutoDimension),
    ("Inspect.Measure", IconGlyph::Measure),
    ("Inspect.Zebra", IconGlyph::Zebra),
    ("File.NewPart", IconGlyph::NewPart),
    ("GetStarted.NewPart", IconGlyph::NewPart),
    ("File.Save", IconGlyph::Save),
    ("file.save", IconGlyph::Save),
    ("Edit.Copy", IconGlyph::Copy),
    ("Edit.Undo", IconGlyph::Undo),
    ("edit.undo", IconGlyph::Undo),
    ("Edit.Redo", IconGlyph::Redo),
    ("edit.redo", IconGlyph::Redo),
    ("View.Home", IconGlyph::Home),
    ("View.LookAt", IconGlyph::Home),
    ("Manage.Update", IconGlyph::Update),
    ("Tools.IProperties", IconGlyph::Preferences),
    ("Tools.HistoryBrowser", IconGlyph::Undo),
    ("Tools.SelectionFilter", IconGlyph::Find),
    ("Assembly.BOM", IconGlyph::BillOfMaterials),
    ("WorkPlane.Offset", IconGlyph::WorkPlane),
    ("Sketch.Create2D", IconGlyph::CreateSketch),
    ("Assembly.CreateSketch", IconGlyph::CreateSketch),
    ("Sketch.Finish", IconGlyph::FinishSketch),
    ("Sketch.Dimension", IconGlyph::Dimension),
    ("Sketch.PreciseInput", IconGlyph::PreciseInput),
    ("Sketch.Construction", IconGlyph::Construction),
    ("Sketch.Centerline", IconGlyph::Centerline),
    ("Sketch.Line", IconGlyph::Line),
    ("Sketch.Circle", IconGlyph::Circle),
    ("Sketch.Rectangle", IconGlyph::Rectangle),
    ("Sketch.Arc", IconGlyph::Arc),
    ("Sketch.ThreePointArc", IconGlyph::Arc),
    ("Sketch.Point", IconGlyph::Point),
    ("Sketch.Ellipse", IconGlyph::Ellipse),
    ("Sketch.Polygon", IconGlyph::Polygon),
    ("Sketch.Spline", IconGlyph::SplineInterpolation),
    ("Sketch.Fillet", IconGlyph::SketchFillet),
    ("Sketch.Chamfer", IconGlyph::SketchChamfer),
    ("Sketch.Text", IconGlyph::SketchText),
];

pub(crate) fn command_glyph(id: &str) -> Option<IconGlyph> {
    COMMAND_GLYPHS
        .iter()
        .find_map(|(key, glyph)| (*key == id).then_some(*glyph))
}

const TOOL_GLYPHS: &[(GuiSketchTool, IconGlyph)] = &[
    (GuiSketchTool::Line, IconGlyph::Line),
    (GuiSketchTool::MidpointLine, IconGlyph::MidpointLine),
    (GuiSketchTool::Rectangle, IconGlyph::Rectangle),
    (GuiSketchTool::CenterRectangle, IconGlyph::CenterRectangle),
    (
        GuiSketchTool::ThreePointRectangle,
        IconGlyph::ThreePointRectangle,
    ),
    (
        GuiSketchTool::ThreePointCenterRectangle,
        IconGlyph::ThreePointCenterRectangle,
    ),
    (GuiSketchTool::Circle, IconGlyph::Circle),
    (GuiSketchTool::ThreePointCircle, IconGlyph::Circle),
    (GuiSketchTool::TangentCircle, IconGlyph::Circle),
    (GuiSketchTool::CenterPointArc, IconGlyph::CenterPointArc),
    (GuiSketchTool::ThreePointArc, IconGlyph::Arc),
    (GuiSketchTool::TangentArc, IconGlyph::Arc),
    (GuiSketchTool::Point, IconGlyph::Point),
    (GuiSketchTool::Ellipse, IconGlyph::Ellipse),
    (GuiSketchTool::Polygon, IconGlyph::Polygon),
    (
        GuiSketchTool::SlotCenterToCenter,
        IconGlyph::SlotCenterToCenter,
    ),
    (GuiSketchTool::SlotOverall, IconGlyph::SlotOverall),
    (GuiSketchTool::SlotCenterPoint, IconGlyph::SlotCenterPoint),
    (GuiSketchTool::SlotArc, IconGlyph::SlotArc),
    (
        GuiSketchTool::SlotCenterPointArc,
        IconGlyph::SlotCenterPointArc,
    ),
    (
        GuiSketchTool::SplineInterpolation,
        IconGlyph::SplineInterpolation,
    ),
    (
        GuiSketchTool::SplineControlVertex,
        IconGlyph::SplineInterpolation,
    ),
    (GuiSketchTool::BridgeCurve, IconGlyph::BridgeCurve),
    (GuiSketchTool::Fillet, IconGlyph::SketchFillet),
    (GuiSketchTool::Chamfer, IconGlyph::SketchChamfer),
    (GuiSketchTool::Text, IconGlyph::SketchText),
    (GuiSketchTool::GeometryText, IconGlyph::SketchText),
    (GuiSketchTool::EquationCurve, IconGlyph::OnCurve),
];

fn tool_glyph(tool: GuiSketchTool) -> IconGlyph {
    TOOL_GLYPHS
        .iter()
        .find_map(|(candidate, glyph)| (*candidate == tool).then_some(*glyph))
        .unwrap_or(IconGlyph::Line)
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
