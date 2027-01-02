// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon, search, and Command Window names of commands whose panel has another name.
use oblikovati_command_core::{CommandCatalog, CommandVocabulary};

/// (name in the ribbon or the search, name of the panel)
const PANEL_NAMES: &[(&str, &str)] = &[
    ("Assemble.FreeMove", "Assembly.FreeMove"),
    ("Assembly.CopyComponents", "Assembly.Copy"),
    ("GetStarted.NewAssembly", "File.NewAssembly"),
    ("GetStarted.NewDrawing", "File.NewDrawing"),
    ("Modify.SketchDrivenPattern", "Part.SketchDrivenPattern"),
    ("edit.redo", "Edit.Redo"),
    ("edit.undo", "Edit.Undo"),
    ("file.save", "File.Save"),
    ("tool.cancel", "Tool.Cancel"),
    ("Drawing.BreakOut", "Drawing.BreakOutView"),
    ("Drawing.Dimension", "Drawing.GeneralDimension"),
    ("Drawing.Text", "Drawing.AddNote"),
    ("Surface.ZebraAnalysis", "Inspect.Zebra"),
    ("Inspect.ZebraAnalysis", "Inspect.Zebra"),
    ("Surface.CurvatureComb", "Inspect.CurvatureComb"),
    ("Surface.Patch", "Surface.BoundaryPatch"),
    ("Surface.Sculpt", "Modify.Sculpt"),
    ("Surface.Ruled", "Surface.RuledSurface"),
    ("Surface.ReplaceFace", "Modify.ReplaceFace"),
    ("Surface.DeleteFace", "Modify.DeleteFace"),
    ("Surface.ThickenOffset", "Modify.ThickenOffset"),
    ("Sketch3D.WorkAxisParallelLine", "WorkAxis.FromGeometry"),
    ("Sketch3D.WorkPlaneTangentParallel", "WorkPlane.Tangent"),
    ("Work.Axis.CircularEdge", "WorkAxis.FromGeometry"),
    ("Work.Axis.NormalToPlane", "WorkAxis.FromGeometry"),
    ("Work.Axis.OnLine", "WorkAxis.FromGeometry"),
    ("Work.Axis.ParallelLine", "WorkAxis.FromGeometry"),
    ("Work.Axis.RevolvedFace", "WorkAxis.FromGeometry"),
    ("Work.Axis.TwoPlanes", "WorkAxis.FromGeometry"),
    ("Work.Plane.AngleToPlane", "WorkPlane.AtAngleAboutAxis"),
    ("Work.Plane.Midplane", "WorkPlane.Midplane"),
    ("Work.Plane.MidplaneTorus", "WorkPlane.Midplane"),
    ("Work.Plane.TangentParallel", "WorkPlane.Tangent"),
    ("Work.Plane.TangentThroughEdge", "WorkPlane.Tangent"),
    ("Work.Plane.TangentThroughPoint", "WorkPlane.Tangent"),
    ("Work.Axis.TwoPoints", "WorkAxis.ThroughPoints"),
    ("Work.Plane.LineThroughPoint", "WorkPlane.LineThroughPoint"),
    ("Work.Plane.NormalToAxis", "WorkPlane.NormalToAxis"),
    ("Work.Plane.NormalToCurve", "WorkPlane.NormalToEdge"),
    (
        "Work.Plane.ParallelThroughPoint",
        "WorkPlane.ParallelThroughPoint",
    ),
    ("Work.Plane.ThreePoints", "WorkPlane.ThroughThreePoints"),
    ("Work.Plane.TwoCoplanarEdges", "WorkPlane.TwoEdges"),
    ("Assembly.Mate", "Assembly.Constraint"),
    ("Modify.BendPart", "Part.BendPart"),
    ("Modify.Finish", "Part.Finish"),
    ("Modify.Mark", "Part.Mark"),
    ("Modify.Slot", "Part.Slot"),
    ("Modify.Thicken", "Part.ThickenOffset"),
    ("Modify.Thread", "Part.Thread"),
    ("Pattern.SketchDriven", "Part.SketchDrivenPattern"),
    ("Repair.Stitch", "Surface.Stitch"),
    ("Sketch.Project", "Sketch.ProjectGeometry"),
    ("Work.Axis", "Part.WorkAxis"),
    ("Work.Plane", "Part.WorkPlane"),
    ("Work.Point", "Part.WorkPoint"),
    ("Work.Point.CenterOfLoop", "WorkPoint.AtReference"),
    ("Work.Point.CenterOfSphere", "WorkPoint.AtReference"),
    ("Work.Point.CenterOfTorus", "WorkPoint.AtReference"),
    ("Work.Point.Grounded", "WorkPoint.Coordinates"),
    ("Work.Point.OnVertex", "WorkPoint.AtReference"),
    ("Work.Point.PlaneAndLine", "WorkPoint.Intersection"),
    ("Work.Point.ThreePlanes", "WorkPoint.Intersection"),
    ("Work.Point.TwoLines", "WorkPoint.Intersection"),
    ("Work.UCS", "Part.Ucs"),
    ("Create.Derive", "Part.Derive"),
    ("Create.Decal", "Part.Decal"),
    ("Create.Import", "Shell.Import"),
    ("Part.Import", "Shell.Import"),
    ("Surface.FitNurbsFromMesh", "Surface.FitSurface"),
    ("Manage.IMate", "Part.CreateIMate"),
    ("Modify.CopyObject", "Part.CopyObject"),
    ("Part.FreeformConvert", "Freeform.Convert"),
    ("Part.FreeformCylinder", "Freeform.Cylinder"),
    ("Part.FreeformFace", "Freeform.Face"),
    ("Part.FreeformSphere", "Freeform.Sphere"),
    ("Part.FreeformTorus", "Freeform.Torus"),
    ("Freeform.AlignForm", "Part.AlignForm"),
];

/// A command that opens a panel with one choice made: (command, panel, field, choice).
const PANEL_CHOICES: &[(&str, &str, &str, &str)] = &[
    ("Surface.DeformBend", "Surface.Deform", "mode", "Bend"),
    ("Surface.DeformLattice", "Surface.Deform", "mode", "Lattice"),
    ("Surface.DeformStretch", "Surface.Deform", "mode", "Stretch"),
    ("Surface.DeformTaper", "Surface.Deform", "mode", "Taper"),
    ("Surface.DeformTwist", "Surface.Deform", "mode", "Twist"),
    (
        "Repair.HealErrors",
        "Part.RepairBodies",
        "operation",
        "Heal Errors",
    ),
    (
        "Repair.ReverseNormal",
        "Part.RepairBodies",
        "operation",
        "Reverse Normals",
    ),
    (
        "Surface.Primitive.Sphere",
        "Surface.Primitive",
        "shape",
        "Sphere",
    ),
    (
        "Surface.Primitive.Torus",
        "Surface.Primitive",
        "shape",
        "Torus",
    ),
    ("Surface.FitCurve", "Surface.RebuildCurve", "purpose", "Fit"),
    (
        "Surface.KeypointLines",
        "Surface.KeypointCurve",
        "shape",
        "Line",
    ),
    (
        "Surface.KeypointArc",
        "Surface.KeypointCurve",
        "shape",
        "Arc",
    ),
    (
        "Surface.KeypointLineArc",
        "Surface.KeypointCurve",
        "shape",
        "Line-arc",
    ),
    (
        "Surface.KeypointCircle",
        "Surface.KeypointCurve",
        "shape",
        "Circle",
    ),
    (
        "Surface.KeypointEllipse",
        "Surface.KeypointCurve",
        "shape",
        "Ellipse",
    ),
    (
        "Surface.KeypointRectangle",
        "Surface.KeypointCurve",
        "shape",
        "Rectangle",
    ),
    (
        "Surface.OffsetCurve",
        "Surface.EditCurve",
        "operation",
        "Offset",
    ),
    (
        "Surface.TrimCurve",
        "Surface.EditCurve",
        "operation",
        "Trim",
    ),
    (
        "Surface.CombineCurves",
        "Surface.EditCurve",
        "operation",
        "Combine",
    ),
    (
        "Surface.LineTangent",
        "Surface.EditCurve",
        "operation",
        "Line Tangent",
    ),
    (
        "Surface.StretchCurve",
        "Surface.EditCurve",
        "operation",
        "Stretch",
    ),
    (
        "Surface.CurveSection",
        "Surface.EditCurve",
        "operation",
        "Section",
    ),
    (
        "Surface.DuplicateCurve",
        "Surface.EditCurve",
        "operation",
        "Duplicate",
    ),
    (
        "Surface.TransformCurve",
        "Surface.EditCurve",
        "operation",
        "Transform to Rails",
    ),
    (
        "Surface.ProjectTangent",
        "Surface.EditCurve",
        "operation",
        "Project Tangent",
    ),
    (
        "Surface.NurbsToMesh",
        "Surface.EditMesh",
        "operation",
        "Convert",
    ),
    (
        "Surface.MeshHoleFill",
        "Surface.EditMesh",
        "operation",
        "Fill Holes",
    ),
    ("Surface.Cone", "Surface.Primitive", "shape", "Cone"),
    ("Surface.Cube", "Surface.Primitive", "shape", "Cube"),
    ("Surface.Cylinder", "Surface.Primitive", "shape", "Cylinder"),
    ("Surface.Plane", "Surface.Primitive", "shape", "Plane"),
    ("Surface.Sphere", "Surface.Primitive", "shape", "Sphere"),
    ("Surface.Torus", "Surface.Primitive", "shape", "Torus"),
    (
        "Surface.FairCurve",
        "Surface.EditCurve",
        "operation",
        "Fair",
    ),
    (
        "Surface.MeshOffset",
        "Surface.EditMesh",
        "operation",
        "Offset",
    ),
    (
        "Surface.MeshReduce",
        "Surface.EditMesh",
        "operation",
        "Reduce",
    ),
    (
        "Surface.MeshSmooth",
        "Surface.EditMesh",
        "operation",
        "Smooth",
    ),
    (
        "Surface.MeshWeldVertices",
        "Surface.EditMesh",
        "operation",
        "Weld Vertices",
    ),
    (
        "Surface.MeshStitch",
        "Surface.EditMesh",
        "operation",
        "Stitch",
    ),
    (
        "Surface.MeshRepair",
        "Surface.EditMesh",
        "operation",
        "Repair",
    ),
    (
        "Surface.MeshPatch",
        "Surface.EditMesh",
        "operation",
        "Patch",
    ),
    ("Surface.MeshCut", "Surface.EditMesh", "operation", "Cut"),
    (
        "Surface.MeshSubset",
        "Surface.EditMesh",
        "operation",
        "Subset",
    ),
    (
        "Surface.MeshIntersect",
        "Surface.EditMesh",
        "operation",
        "Intersect",
    ),
    (
        "Surface.MeshProjectCurve",
        "Surface.MeshCurves",
        "operation",
        "Project Along Vector",
    ),
    (
        "Surface.MeshProjectNormal",
        "Surface.MeshCurves",
        "operation",
        "Project Normal",
    ),
    (
        "Surface.MeshBridge",
        "Surface.EditMesh",
        "operation",
        "Bridge",
    ),
    (
        "Surface.MeshPosition",
        "Surface.EditMesh",
        "operation",
        "Position",
    ),
    (
        "Surface.MeshMerge",
        "Surface.EditMesh",
        "operation",
        "Merge",
    ),
    (
        "Surface.MeshBoundaries",
        "Surface.EditMesh",
        "operation",
        "Boundaries",
    ),
    (
        "Surface.SubdivAlignToCurve",
        "Surface.EditSubdiv",
        "operation",
        "Align to Curve",
    ),
    (
        "Surface.SubdivAlignToSurface",
        "Surface.EditSubdiv",
        "operation",
        "Align to Surface",
    ),
    (
        "Surface.SubdivBevel",
        "Surface.EditSubdiv",
        "operation",
        "Bevel",
    ),
    (
        "Surface.SubdivBridge",
        "Surface.EditSubdiv",
        "operation",
        "Bridge",
    ),
    (
        "Surface.SubdivCreaseEdge",
        "Surface.EditSubdiv",
        "operation",
        "Crease",
    ),
    (
        "Surface.SubdivCut",
        "Surface.EditSubdiv",
        "operation",
        "Cut",
    ),
    (
        "Surface.SubdivDelete",
        "Surface.EditSubdiv",
        "operation",
        "Delete",
    ),
    (
        "Surface.SubdivExtract",
        "Surface.EditSubdiv",
        "operation",
        "Extract",
    ),
    (
        "Surface.SubdivExtrude",
        "Surface.EditSubdiv",
        "operation",
        "Extrude",
    ),
    (
        "Surface.SubdivFillHole",
        "Surface.EditSubdiv",
        "operation",
        "Fill Hole",
    ),
    (
        "Surface.SubdivInsertEdge",
        "Surface.EditSubdiv",
        "operation",
        "Insert Edge",
    ),
    (
        "Surface.SubdivPlanarizeEdges",
        "Surface.EditSubdiv",
        "operation",
        "Planarize Edges",
    ),
    (
        "Surface.SubdivSmooth",
        "Surface.EditSubdiv",
        "operation",
        "Smooth",
    ),
    (
        "Surface.SubdivSymmetryAlign",
        "Surface.EditSubdiv",
        "operation",
        "Symmetry Align",
    ),
    (
        "Surface.SubdivThicken",
        "Surface.EditSubdiv",
        "operation",
        "Thicken",
    ),
    (
        "Surface.SubdivUnweldEdges",
        "Surface.EditSubdiv",
        "operation",
        "Unweld Edges",
    ),
    (
        "Surface.SubdivWeld",
        "Surface.EditSubdiv",
        "operation",
        "Weld",
    ),
];

/// The panel, the field, and the choice of `command`.
pub(in crate::runtime) fn panel_choice(
    command: &str,
) -> Option<(&'static str, &'static str, &'static str)> {
    let entry = PANEL_CHOICES.iter().find(|(name, ..)| *name == command);
    entry.map(|(_, panel, field, choice)| (*panel, *field, *choice))
}

/// The panel name of `command`, or `command` itself.
pub(in crate::runtime) fn panel_name(command: &str) -> &str {
    let entry = PANEL_NAMES.iter().find(|(name, _)| *name == command);
    entry.map_or_else(|| CommandCatalog::current_id(command), |(_, panel)| panel)
}

/// Commands of the ribbon and the search that have no work in this version, in sorted order.
pub(in crate::runtime) const UNAVAILABLE_COMMANDS: &[&str] = &[
    "Drawing.Balloon",
    "Manage.ContentCenter",
    "Manage.ExtractIFeature",
    "Manage.InsertIFeature",
    "Presentation.InsertModel",
    "Repair.FindErrors",
    "Repair.Finish",
    "Repair.IntersectFaces",
    "Sketch3D.Move",
    "Sketch3D.Split",
    "Surface.AlignCPlane",
    "Surface.LocalAxes",
    "Surface.Subd",
    "View.MateGlyphs",
    "Work.Plane.Geom",
    "Work.Plane.Slice",
    "Work.Plane.View",
];

/// Whether `command` has no work in this version.
pub(in crate::runtime) fn is_unavailable(command: &str) -> bool {
    UNAVAILABLE_COMMANDS.contains(&panel_name(command))
}

/// Why a part command has no work: (command, reason).
const REASONS: &[(&str, &str)] = &[
    ("Manage.ExtractIFeature", NO_IFEATURE),
    ("Manage.InsertIFeature", NO_IFEATURE),
    ("Part.ExtractIFeature", NO_IFEATURE),
    ("Part.InsertIFeature", NO_IFEATURE),
    ("Surface.LocalAxes", NO_LOCAL_AXES),
];
const NO_IFEATURE: &str = "parts have no iFeature files";
const NO_LOCAL_AXES: &str = "an object has no local axes that can turn";

fn reason(command: &str) -> String {
    let found = REASONS.iter().find(|(name, _)| *name == command);
    found.map_or_else(String::new, |(_, reason)| format!(": {reason}"))
}

/// Refuse a command of the list or of the Command Manual by name. The caller first tries all places that can start it.
pub(in crate::runtime) fn require_available(command: &str) -> Result<(), String> {
    let vocabulary = CommandVocabulary::default_vocabulary();
    if UNAVAILABLE_COMMANDS.contains(&command) || vocabulary.by_action_id(command).is_some() {
        let reason = reason(command);
        return Err(format!(
            "{command} is not available in this version{reason}"
        ));
    }
    Ok(())
}
