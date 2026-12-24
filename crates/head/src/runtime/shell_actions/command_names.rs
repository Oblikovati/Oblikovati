// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon, search, and Command Window names of commands whose panel has another name.
use oblikovati_command_core::CommandVocabulary;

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
    ("Drawing.NewSheet", "Drawing.AddSheet"),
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
    ("Work.Axis.CircularEdge", "WorkAxis.FromGeometry"),
    ("Work.Axis.NormalToPlane", "WorkAxis.FromGeometry"),
    ("Work.Axis.OnLine", "WorkAxis.Line"),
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
    ("Assembly.CreateInPlace", "Assembly.InPlaceEdit"),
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
    ("Work.UCS", "Part.Ucs"),
    ("Create.Derive", "Part.Derive"),
    ("Create.Import", "Shell.Import"),
    ("Part.Import", "Shell.Import"),
    ("Surface.EditCvs", "Surface.CvSculpt"),
    ("Surface.FitNurbsFromMesh", "Surface.FitSurface"),
    ("Manage.IMate", "Part.CreateIMate"),
    ("Modify.CopyObject", "Part.CopyObject"),
    ("Part.FreeformConvert", "Freeform.Convert"),
    ("Part.FreeformCylinder", "Freeform.Cylinder"),
    ("Part.FreeformFace", "Freeform.Face"),
    ("Part.FreeformSphere", "Freeform.Sphere"),
    ("Part.FreeformTorus", "Freeform.Torus"),
    ("Surface.Skin", "Surface.NetworkSurface"),
];

/// A command that opens a panel with one choice made: (command, panel, field, choice).
const PANEL_CHOICES: &[(&str, &str, &str, &str)] = &[
    ("Assembly.Angle", "Assembly.Constraint", "type", "Angle"),
    ("Assembly.Flush", "Assembly.Constraint", "type", "Flush"),
    ("Assembly.Insert", "Assembly.Constraint", "type", "Insert"),
    ("Assembly.Tangent", "Assembly.Constraint", "type", "Tangent"),
    ("Assembly.JointBall", "Assembly.Joint", "type", "Ball"),
    (
        "Assembly.JointCylindrical",
        "Assembly.Joint",
        "type",
        "Cylindrical",
    ),
    ("Assembly.JointPlanar", "Assembly.Joint", "type", "Planar"),
    ("Assembly.JointRigid", "Assembly.Joint", "type", "Rigid"),
    (
        "Assembly.JointRotational",
        "Assembly.Joint",
        "type",
        "Rotational",
    ),
    ("Assembly.JointSlider", "Assembly.Joint", "type", "Slider"),
    (
        "Assembly.CircularPattern",
        "Assembly.Pattern",
        "mode",
        "Circular",
    ),
    (
        "Assembly.RectangularPattern",
        "Assembly.Pattern",
        "mode",
        "Rectangular",
    ),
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
    (
        "Surface.ReverseCurve",
        "Surface.EditCurve",
        "operation",
        "Reverse",
    ),
    (
        "Surface.RebuildCurve",
        "Surface.EditCurve",
        "operation",
        "Rebuild",
    ),
    (
        "Surface.PlanarizeCurve",
        "Surface.EditCurve",
        "operation",
        "Planarize",
    ),
    (
        "Surface.OffsetCurve",
        "Surface.EditCurve",
        "operation",
        "Offset",
    ),
    (
        "Surface.CurveFillet",
        "Surface.EditCurve",
        "operation",
        "Fillet",
    ),
    (
        "Surface.ProjectCos",
        "Surface.EditCurve",
        "operation",
        "Project",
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
    entry.map_or(command, |(_, panel)| panel)
}

/// Commands of the ribbon and the search that have no work in this version, in sorted order.
pub(in crate::runtime) const UNAVAILABLE_COMMANDS: &[&str] = &[
    "Create.Decal",
    "Drawing.Balloon",
    "Drawing.ChamferNote",
    "Drawing.DeleteBreak",
    "Drawing.StartSketch",
    "Freeform.AlignForm",
    "Freeform.Bridge",
    "Freeform.ConvertToNurbs",
    "Freeform.Crease",
    "Freeform.EditForm",
    "Freeform.Finish",
    "Freeform.Flatten",
    "Freeform.InsertEdge",
    "Freeform.MakeUniform",
    "Freeform.MatchEdge",
    "Freeform.MergeEdges",
    "Freeform.Mirror",
    "Freeform.Subdivide",
    "Freeform.Symmetry",
    "Freeform.Thicken",
    "Freeform.ToggleSmooth",
    "Freeform.WeldVertices",
    "Manage.ContentCenter",
    "Manage.ExtractIFeature",
    "Manage.InsertIFeature",
    "Part.FinishAnalysis",
    "Part.ShapeGenerator",
    "Presentation.InsertModel",
    "Repair.FindErrors",
    "Repair.Finish",
    "Repair.IntersectFaces",
    "Sketch.ImportPoints",
    "Sketch.InsertAcad",
    "Sketch.InsertImage",
    "Sketch3D.Coincident",
    "Sketch3D.Collinear",
    "Sketch3D.ConstraintVisibility",
    "Sketch3D.Construction",
    "Sketch3D.DrivenDimension",
    "Sketch3D.Equal",
    "Sketch3D.Extend",
    "Sketch3D.Fix",
    "Sketch3D.ImportPoints",
    "Sketch3D.Mirror",
    "Sketch3D.Move",
    "Sketch3D.Parallel",
    "Sketch3D.ParallelX",
    "Sketch3D.ParallelXY",
    "Sketch3D.ParallelXZ",
    "Sketch3D.ParallelY",
    "Sketch3D.ParallelYZ",
    "Sketch3D.ParallelZ",
    "Sketch3D.Perpendicular",
    "Sketch3D.Split",
    "Sketch3D.Tangent",
    "Sketch3D.Trim",
    "Surface.AlignCPlane",
    "Surface.CenterPivot",
    "Surface.LocalAxes",
    "Surface.SetPivot",
    "Surface.Subd",
    "View.Analysis",
    "View.CenterOfGravity",
    "View.MateGlyphs",
    "View.SliceGraphics",
    "Work.Plane.Geom",
    "Work.Plane.Slice",
    "Work.Plane.Toggle",
    "Work.Plane.View",
];

/// Whether `command` has no work in this version.
pub(in crate::runtime) fn is_unavailable(command: &str) -> bool {
    UNAVAILABLE_COMMANDS.contains(&panel_name(command))
}

/// Why a part command has no work: (command, reason).
const REASONS: &[(&str, &str)] = &[
    ("Create.Decal", NO_DECAL),
    ("Part.Decal", NO_DECAL),
    ("Manage.ExtractIFeature", NO_IFEATURE),
    ("Manage.InsertIFeature", NO_IFEATURE),
    ("Part.ExtractIFeature", NO_IFEATURE),
    ("Part.InsertIFeature", NO_IFEATURE),
    (
        "Part.ShapeGenerator",
        "the API has no methods for a shape study",
    ),
    ("Surface.CenterPivot", NO_PIVOT),
    ("Surface.LocalAxes", NO_PIVOT),
    ("Surface.SetPivot", NO_PIVOT),
];
const NO_DECAL: &str = "the view cannot draw the picture of a decal";
const NO_IFEATURE: &str = "parts have no iFeature files";
const NO_PIVOT: &str = "the transform manipulator of a surface has no pivot that can move";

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
