// SPDX-License-Identifier: GPL-2.0-only
//! Panel command tables for the unified 9-panel `Surface` Part ribbon tab (#4248).
use crate::GuiShellAction;

pub(super) type SurfacingRibbonEntry = (&'static str, GuiShellAction);

fn entry(label: &'static str, cmd: &'static str) -> SurfacingRibbonEntry {
    (label, GuiShellAction::Command(cmd))
}

pub(super) fn curves_panel_entries() -> Vec<SurfacingRibbonEntry> {
    let mut entries = vec![
        entry("CV Curve", "Surface.CvCurve"),
        entry("Edit-Point Curve", "Surface.EditPointCurve"),
        entry("New Sketch Curve", "Surface.SketchCurve"),
    ];
    entries.extend(blend_curve_entries());
    entries.extend(keypoint_curve_entries());
    entries.extend(derived_curve_entries());
    entries.extend(reshaped_curve_entries());
    entries.extend(direct_curve_entries());
    entries
}

fn blend_curve_entries() -> [SurfacingRibbonEntry; 8] {
    [
        entry("Blend Curve", "Surface.BlendCurve"),
        entry("Blend Curve Add Points", "Surface.BlendCurveAddPoints"),
        entry("Blend Curve Edit", "Surface.BlendCurveEdit"),
        entry("Blend Curve Planarize", "Surface.BlendCurvePlanarize"),
        entry("Blend Pt Make Master", "Surface.BlendPointMakeMaster"),
        entry("Pick Blend Point", "Surface.PickBlendPoint"),
        entry("Constraint Continuity", "Surface.BlendConstraintContinuity"),
        entry("Detach Constraint", "Surface.BlendConstraintDetach"),
    ]
}

fn keypoint_curve_entries() -> [SurfacingRibbonEntry; 9] {
    [
        entry("Keypoint Line/Arc/Circle", "Surface.KeypointCurve"),
        entry("Lines", "Surface.KeypointLines"),
        entry("Arc", "Surface.KeypointArc"),
        entry("Line-arc", "Surface.KeypointLineArc"),
        entry("Circular Arc", "Surface.KeypointCircle"),
        entry("Ellipse", "Surface.KeypointEllipse"),
        entry("Rectangle", "Surface.KeypointRectangle"),
        entry("Break & Join", "Surface.BreakJoin"),
        entry("Drag Keypoints", "Surface.DragKeypoints"),
    ]
}

fn derived_curve_entries() -> [SurfacingRibbonEntry; 13] {
    [
        entry("Curve Fillet", "Surface.CurveFillet"),
        entry("Reverse", "Surface.ReverseCurve"),
        entry("Rebuild Curve", "Surface.RebuildCurve"),
        entry("Fit Curve", "Surface.FitCurve"),
        entry("Fair Curve", "Surface.FairCurve"),
        entry("Planarize", "Surface.PlanarizeCurve"),
        entry("Project", "Surface.ProjectCos"),
        entry("Curve & COS Offset", "Surface.OffsetCurve"),
        entry("Curve & COS Trim", "Surface.TrimCurve"),
        entry("Combine Curves", "Surface.CombineCurves"),
        entry("Line Tangent", "Surface.LineTangent"),
        entry("Contour", "Surface.Contour"),
        entry("Curve on Surface", "Surface.CurveOnSurface"),
    ]
}

/// The tools that change, cut, or copy a curve (#4405).
fn reshaped_curve_entries() -> [SurfacingRibbonEntry; 5] {
    [
        entry("Stretch", "Surface.StretchCurve"),
        entry("Curve Section", "Surface.CurveSection"),
        entry("Duplicate Curve", "Surface.DuplicateCurve"),
        entry("Transform Curve", "Surface.TransformCurve"),
        entry("Project Tangent", "Surface.ProjectTangent"),
    ]
}

/// The tools without an option window.
fn direct_curve_entries() -> [SurfacingRibbonEntry; 4] {
    [
        entry("Add Points", "Surface.CurveAddPoints"),
        entry("Break at Inflections", "Surface.BreakAtInflections"),
        entry("Intersect & Detach", "Surface.IntersectAndDetach"),
        entry("Sort Sections", "Surface.SortSections"),
    ]
}

pub(super) fn create_panel_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Skin / Loft", "Create.Loft"),
        entry("Network Surface", "Surface.NetworkSurface"),
        entry("Rail", "Surface.Rail"),
        entry("Square", "Surface.Square"),
        entry("Revolve", "Surface.Revolve"),
        entry("Plane", "Surface.Plane"),
        entry("Cylinder", "Surface.Cylinder"),
        entry("Sphere", "Surface.Sphere"),
        entry("Cone", "Surface.Cone"),
        entry("Torus", "Surface.Torus"),
        entry("Cube", "Surface.Cube"),
        entry("SubD", "Surface.Subd"),
        entry("Subdiv Revolve", "Freeform.Revolve"),
        entry("Fillet Flange", "Surface.FilletFlange"),
        entry("Tube Flange", "Surface.TubeFlange"),
        entry("Panel Gap", "Surface.PanelGap"),
    ]
}

pub(super) fn blend_fillet_panel_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Round / Fillet", "Surface.Fillet"),
        entry("Symmetric Fillet", "Surface.SymmetricFillet"),
    ]
}

pub(super) fn modify_panel_entries() -> Vec<SurfacingRibbonEntry> {
    let mut entries = shape_entries();
    entries.extend(object_entries());
    entries
}

fn shape_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Trim", "Surface.Trim"),
        entry("Untrim", "Surface.Untrim"),
        entry("Extend", "Surface.Extend"),
        entry("Align", "Surface.Align"),
        entry("Rebuild", "Surface.Rebuild"),
        entry("Fair", "Surface.Fair"),
        entry("Attach", "Surface.Attach"),
        entry("Detach", "Surface.Detach"),
        entry("Reverse Surface UV", "Surface.ReverseUv"),
        entry("Geometric Orientation", "Surface.GeometricOrientation"),
        entry("Symmetry Plane Align", "Surface.SymmetryPlaneAlign"),
        entry("Zero Transforms", "Surface.ZeroTransforms"),
    ]
}

/// The commands for complete objects.
fn object_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Move", "Surface.Move"),
        entry("Scale", "Surface.Scale"),
        entry("Non-p Scale", "Surface.ScaleNonProportional"),
        entry("Rotational Scale", "Surface.RotationalScale"),
        entry("Place Tool", "Surface.PlaceTool"),
        entry("Duplicate Object", "Edit.DuplicateObject"),
        entry("Duplicate Mirror", "Edit.DuplicateMirror"),
        entry("Expand Instances", "Edit.ExpandInstances"),
        entry("Query Edit", "Edit.QueryEdit"),
        entry("Group", "Edit.Group"),
        entry("Ungroup", "Edit.Ungroup"),
        entry("Reinvoke Last", "Edit.ReinvokeLast"),
    ]
}

pub(super) fn sculpt_refine_panel_entries() -> Vec<SurfacingRibbonEntry> {
    let sculpt = vec![
        entry("Edit CVs", "Surface.EditCvs"),
        entry("Patch Precision", "Surface.PatchPrecision"),
        entry("Move CV", "Surface.MoveCv"),
        entry("Move CV Normal", "Surface.MoveCvNormal"),
        entry("Lattice FFD", "Surface.DeformLattice"),
        entry("Bend", "Surface.DeformBend"),
        entry("Twist", "Surface.DeformTwist"),
        entry("Taper", "Surface.DeformTaper"),
        entry("Stretch", "Surface.DeformStretch"),
    ];
    let pivot = vec![
        entry("Center Pivot", "Surface.CenterPivot"),
        entry("Set Pivot", "Surface.SetPivot"),
        entry("Local Axes", "Surface.LocalAxes"),
    ];
    [sculpt, pivot].concat()
}

/// The tools for meshes; example: `mesh_panel_entries().len()`. They have their own panel, because
/// the list of a collapsed panel does not scroll (#4405).
pub(super) fn mesh_panel_entries() -> Vec<SurfacingRibbonEntry> {
    [mesh_entries(), mesh_curve_entries()].concat()
}

/// These tools have their own panel, because the list of a collapsed panel does not scroll. With
/// them, the list of Sculpt & Refine is longer than the window (#4405).
pub(super) fn subdiv_panel_entries() -> Vec<SurfacingRibbonEntry> {
    let align = vec![
        entry("Subdiv Align to Curve", "Surface.SubdivAlignToCurve"),
        entry("Subdiv Align to Surface", "Surface.SubdivAlignToSurface"),
    ];
    [align, subdiv_form_entries()].concat()
}

fn subdiv_form_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Subdiv Bevel", "Surface.SubdivBevel"),
        entry("Subdiv Bridge", "Surface.SubdivBridge"),
        entry("Subdiv Check Model", "Surface.SubdivCheckModel"),
        entry("Crease Subdiv Edge", "Surface.SubdivCreaseEdge"),
        entry("Subdiv Cut", "Surface.SubdivCut"),
        entry("Subdiv Delete", "Surface.SubdivDelete"),
        entry("Subdiv Extract", "Surface.SubdivExtract"),
        entry("Subdiv Extrude", "Surface.SubdivExtrude"),
        entry("Subdiv Fill Hole", "Surface.SubdivFillHole"),
        entry("Subdiv Insert Edge", "Surface.SubdivInsertEdge"),
        entry("Subdiv Planarize Edges", "Surface.SubdivPlanarizeEdges"),
        entry("Subdiv Smooth", "Surface.SubdivSmooth"),
        entry("Subdiv Symmetry Align", "Surface.SubdivSymmetryAlign"),
        entry("Subdiv Thicken", "Surface.SubdivThicken"),
        entry("Subdiv Unweld Edges", "Surface.SubdivUnweldEdges"),
        entry("Subdiv Weld", "Surface.SubdivWeld"),
    ]
}

fn mesh_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("NURBS to Mesh", "Surface.NurbsToMesh"),
        entry("Mesh Smooth", "Surface.MeshSmooth"),
        entry("Mesh Reduce", "Surface.MeshReduce"),
        entry("Hole Fill", "Surface.MeshHoleFill"),
        entry("Mesh Offset", "Surface.MeshOffset"),
        entry("Mesh Weld Vertices", "Surface.MeshWeldVertices"),
        entry("Mesh Stitch", "Surface.MeshStitch"),
        entry("Mesh Merge", "Surface.MeshMerge"),
        entry("Mesh Bridge", "Surface.MeshBridge"),
        entry("Mesh Boundaries", "Surface.MeshBoundaries"),
        entry("Reverse Mesh Orientation", "Surface.MeshReverse"),
        entry("Mesh Repair", "Surface.MeshRepair"),
        entry("Mesh Patch", "Surface.MeshPatch"),
        entry("Mesh Positioning", "Surface.MeshPosition"),
        entry("Fit NURBS from Mesh", "Surface.FitSurface"),
    ]
}

/// The tools that cut a mesh, and the tools that make curves on it.
fn mesh_curve_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Mesh Cut", "Surface.MeshCut"),
        entry("Mesh Subset", "Surface.MeshSubset"),
        entry("Mesh Intersect", "Surface.MeshIntersect"),
        entry("Mesh Project Curve", "Surface.MeshProjectCurve"),
        entry("Mesh Project Normal", "Surface.MeshProjectNormal"),
    ]
}

pub(super) fn solidify_panel_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Stitch", "Surface.Stitch"),
        entry("Shell Stitch", "Surface.ShellStitch"),
        entry("Thicken / Offset", "Modify.Thicken"),
        entry("Sculpt", "Surface.Sculpt"),
        entry("Boundary Patch", "Surface.BoundaryPatch"),
        entry("Set Planar", "Surface.SetPlanar"),
    ]
}

pub(super) fn work_symmetry_panel_entries() -> Vec<SurfacingRibbonEntry> {
    let mut entries = work_feature_entries();
    entries.extend(frame_symmetry_entries());
    entries
}

fn work_feature_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Work Plane", "Work.Plane"),
        entry("View Plane", "Work.Plane.View"),
        entry("Slice Plane", "Work.Plane.Slice"),
        entry("3-Point Plane", "Work.Plane.ThreePoints"),
        entry("Geom Plane", "Work.Plane.Geom"),
        entry("Work Point", "Work.Point"),
        entry("Work Axis", "Work.Axis"),
        entry("Construction Plane", "Surface.ConstructionPlane"),
        entry("Construction Point", "Surface.ConstructionPoint"),
    ]
}

fn frame_symmetry_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Set Construction Plane", "Surface.SetConstructionPlane"),
        entry(
            "Toggle Construction Plane",
            "Surface.ToggleConstructionPlane",
        ),
        entry(
            "Construction Plane Editor",
            "Surface.ConstructionPlaneEditor",
        ),
        entry("Symmetric Modeling", "Surface.Symmetry"),
        entry("Symmetry Plane", "Surface.SymmetryPlane"),
        entry("Align to C-Plane", "Surface.AlignCPlane"),
        entry("Suspend", "Surface.SuspendSymmetry"),
        entry("Realize Mirror", "Surface.RealizeMirror"),
        entry("Grid Preset", "View.GridPreset"),
    ]
}

pub(super) fn evaluate_panel_entries() -> Vec<SurfacingRibbonEntry> {
    let mut entries = measurement_entries();
    entries.extend(window_entries());
    entries.extend(comparison_entries());
    entries.extend([
        entry("Annotate", "Inspect.Annotate"),
        entry("Move Locator", "Inspect.MoveLocator"),
        entry("Delete Locators", "Inspect.DeleteLocators"),
    ]);
    entries
}

fn measurement_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Measure Distance", "Inspect.MeasureDistance"),
        entry("Measure Radius", "Inspect.MeasureRadius"),
        entry("Measure Diameter", "Inspect.MeasureDiameter"),
        entry("Measure Angle", "Inspect.MeasureAngle"),
        entry("Measure Arc Length", "Inspect.MeasureArcLength"),
        entry("Dynamic Measurement", "Inspect.DynamicMeasurement"),
        entry("Curve Curvature", "Inspect.CurveCurvature"),
        entry("Min/Max Curvature", "Inspect.MinMaxCurvature"),
        entry("Curvature Evaluation", "Inspect.CurvatureEvaluation"),
        entry("Horizon", "Inspect.Horizon"),
        entry("Closest Point", "Inspect.ClosestPoint"),
        entry("Dynamic Section", "Inspect.DynamicSection"),
        entry("Visual Clip", "Inspect.VisualClip"),
        entry("Check Model", "Inspect.CheckModel"),
        entry("Cross Section Editor", "Inspect.CrossSections"),
        entry("Mass Properties", "Inspect.MassProperties"),
    ]
}

/// Windows that show values of the session, or that change how the application works.
fn window_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Information Window", "Inspect.InformationWindow"),
        entry("Error Log", "Tools.ErrorLog"),
        entry("General Preferences", "Tools.GeneralPreferences"),
        entry("Selection Options", "Tools.SelectionOptions"),
    ]
}

/// The tools that compare two objects at many places.
fn comparison_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        entry("Deviation", "Inspect.Deviation"),
        entry("Curve to Curve", "Inspect.CurveDeviation"),
        entry("Curve to Surface", "Inspect.CurveSurfaceDeviation"),
        entry("Surface to Surface", "Inspect.SurfaceDeviation"),
        entry("Mesh to Surface", "Inspect.MeshDeviation"),
        entry("Deviation Map", "Inspect.DeviationMap"),
        entry("Object to Plane", "Inspect.PlaneDeviation"),
        entry("Gap Check", "Inspect.GapCheck"),
        entry("Contact Analysis", "Inspect.ContactAnalysis"),
        entry("Surface Continuity", "Inspect.SurfaceContinuity"),
        entry("Curve Continuity", "Inspect.CurveContinuity"),
        entry("Angular Deviation", "Inspect.AngularDeviation"),
        entry("Deviation Table", "Inspect.DeviationTable"),
        entry("Deviation Panel", "Inspect.DeviationPanel"),
    ]
}
