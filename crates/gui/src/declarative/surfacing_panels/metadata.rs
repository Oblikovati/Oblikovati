// SPDX-License-Identifier: GPL-2.0-only
//! Command ID, title, and prompt metadata for every [`super::SurfacingPanelKind`].

use super::SurfacingPanelKind as K;

/// Single source of truth for `(command_id, title, prompt)` per surfacing panel.
pub(super) const fn panel_meta(kind: K) -> (&'static str, &'static str, &'static str) {
    match kind {
        K::ConstructionPlane => (
            "Surfacing.ConstructionPlane",
            "Construction Plane",
            "Select reference plane or face and specify offset",
        ),
        K::ConstructionPoint => (
            "Surfacing.ConstructionPoint",
            "Construction Point",
            "Pick 3D position or curve keypoint for construction point",
        ),
        K::ConstructionVector => (
            "Surfacing.ConstructionVector",
            "Construction Vector",
            "Pick origin and direction for construction vector",
        ),
        K::PickFilter => (
            "Surfacing.PickFilter",
            "Pick Filter",
            "Choose active surfacing pick filter (Object, CV, Hull, Edge, COS)",
        ),
        K::StudioCamera => (
            "Surfacing.StudioCamera",
            "Studio Camera",
            "Configure studio camera lens, clipping, and true-scale view",
        ),
        K::SymmetryPlane => (
            "Surfacing.SymmetryPlane",
            "Symmetry Plane",
            "Select symmetry work plane and centerline continuity",
        ),
        K::CvSculpt => (
            "Surfacing.CvSculpt",
            "CV Sculpt",
            "Select surface CVs and drag in XYZ, NUV, or Slide frame",
        ),
        K::MoveCvNormal => (
            "Surfacing.MoveCvNormal",
            "Move CV Normal",
            "Select surface CVs to displace along local surface normal",
        ),
        K::ProportionalCvMod => (
            "Surfacing.ProportionalCvMod",
            "Proportional CV",
            "Select anchor CV and adjust falloff radius and profile",
        ),
        K::TransformObject => (
            "Surfacing.TransformObject",
            "Transform Object",
            "Select curves or surfaces to translate, rotate, or scale",
        ),
        K::SetPivot => (
            "Surfacing.SetPivot",
            "Set Pivot",
            "Pick new object pivot point and local axes orientation",
        ),
        K::SurfaceArray => (
            "Surfacing.SurfaceArray",
            "Surface Array",
            "Select source geometry and surface or path array count",
        ),
        K::CvCurve => (
            "Surfacing.CvCurve",
            "CV Curve",
            "Click control vertices in 3D space to author a NURBS curve",
        ),
        K::EditPointCurve => (
            "Surfacing.EditPointCurve",
            "Edit-Point Curve",
            "Click interpolated edit points to fit a 3D NURBS curve",
        ),
        K::KeypointCurve => (
            "Surfacing.KeypointCurve",
            "Keypoint Curve",
            "Choose line, 3-point arc, circle, or ellipse keypoint curve",
        ),
        K::BlendCurve => (
            "Surfacing.BlendCurve",
            "Blend Curve",
            "Select two curves or edges to create a G0-G3 blend curve",
        ),
        K::CurveFillet => (
            "Surfacing.CurveFillet",
            "Curve Fillet",
            "Select two intersecting curves and specify fillet radius",
        ),
        K::OffsetCurve => (
            "Surfacing.OffsetCurve",
            "Offset Curve",
            "Select curve and specify planar or normal offset distance",
        ),
        K::SectionCurve => (
            "Surfacing.SectionCurve",
            "Section Curve",
            "Select surface and cutting plane to extract section curve",
        ),
        K::Skin => (
            "Surfacing.Skin",
            "Skin Surface",
            "Select two or more section curves to loft a Class-A skin surface",
        ),
        K::Rail => (
            "Surfacing.Rail",
            "Rail Surface",
            "Select generation profile and one or two rail curves",
        ),
        K::Square => (
            "Surfacing.Square",
            "Square Surface",
            "Select four closed boundary curves to build a Gordon/Coons patch",
        ),
        K::SurfaceRevolve => (
            "Surfacing.SurfaceRevolve",
            "Surface Revolve",
            "Select 3D profile curve and revolution axis",
        ),
        K::SurfacePrimitive => (
            "Surfacing.SurfacePrimitive",
            "Surface Primitive",
            "Choose NURBS plane, cylinder, sphere, cone, torus, or cube",
        ),
        K::SetPlanar => (
            "Surfacing.SetPlanar",
            "Set Planar",
            "Select closed planar boundary curve to cap with a surface",
        ),
        K::SurfaceOffset => (
            "Surfacing.SurfaceOffset",
            "Surface Offset",
            "Select surface and specify signed normal offset distance",
        ),
        K::SurfaceFillet => (
            "Surfacing.SurfaceFillet",
            "Surface Fillet",
            "Select two surfaces for circular, chordal, or G2 Class-A fillet",
        ),
        K::FreeformBlend => (
            "Surfacing.FreeformBlend",
            "Freeform Blend",
            "Select two surface edges to build a G1-G3 freeform blend",
        ),
        K::Flange => (
            "Surfacing.Flange",
            "Draft Flange",
            "Select surface edge, pull direction, draft angle, and flange length",
        ),
        K::BallCorner => (
            "Surfacing.BallCorner",
            "Ball Corner",
            "Select three converging fillets to close with a Class-A ball corner",
        ),
        K::TubeFlange => (
            "Surfacing.TubeFlange",
            "Tube Flange",
            "Select spine edge and tube radius for automotive tube flange",
        ),
        K::TrimSurface => (
            "Surfacing.TrimSurface",
            "Trim Surface",
            "Select surface and UV loop, curve, or plane trim boundary",
        ),
        K::UntrimSurface => (
            "Surfacing.UntrimSurface",
            "Untrim Surface",
            "Select trimmed face to restore its natural NURBS domain",
        ),
        K::ExtendSurface => (
            "Surfacing.ExtendSurface",
            "Extend Surface",
            "Select boundary edge and specify extend distance and mode",
        ),
        K::ReverseSurface => (
            "Surfacing.ReverseSurface",
            "Reverse Normal",
            "Select surface or shell faces to reverse normal orientation",
        ),
        K::ShellBoolean => (
            "Surfacing.ShellBoolean",
            "Shell Boolean",
            "Select two shells and choose union, subtract, or intersect",
        ),
        K::AlignSurface => (
            "Surfacing.AlignSurface",
            "Align Surface",
            "Select slave and master edges and choose G0-G3 continuity",
        ),
        K::RebuildSurface => (
            "Surfacing.RebuildSurface",
            "Rebuild Surface",
            "Select surface and specify target UV degrees and span counts",
        ),
        K::FairSurface => (
            "Surfacing.FairSurface",
            "Fair Surface",
            "Select surface and tune smoothing factor and boundary locks",
        ),
        K::RebuildCurve => (
            "Surfacing.RebuildCurve",
            "Rebuild Curve",
            "Select curve and specify target NURBS degree and spans",
        ),
        K::FairCurve => (
            "Surfacing.FairCurve",
            "Fair Curve",
            "Select curve and adjust fairing strength and tangent lock",
        ),
        K::PlanarizeCurve => (
            "Surfacing.PlanarizeCurve",
            "Planarize Curve",
            "Select 3D curve and optional projection plane",
        ),
        K::DiagnosticShading => (
            "Surfacing.DiagnosticShading",
            "Diagnostic Shading",
            "Choose viewport diagnostic shader mode and stripe density",
        ),
        K::CurvatureComb => (
            "Surfacing.CurvatureComb",
            "Curvature Comb",
            "Select curves or edges to inspect curvature comb needles",
        ),
        K::SurfaceCurvature => (
            "Surfacing.SurfaceCurvature",
            "Surface Curvature",
            "Select surfaces to evaluate Gaussian, mean, or radius maps",
        ),
        K::DraftAnalysis => (
            "Surfacing.DraftAnalysis",
            "Draft Angle Analysis",
            "Select surfaces and die pull axis to inspect draft angles",
        ),
        K::ZebraAnalysis => (
            "Surfacing.ZebraAnalysis",
            "Zebra Analysis",
            "Select surfaces to inspect Class-A zebra reflection continuity",
        ),
        K::ContinuityCheck => (
            "Surfacing.ContinuityCheck",
            "Continuity Check",
            "Select two mating edges to measure G0-G3 continuity gaps",
        ),
        K::DeviationMap => (
            "Surfacing.DeviationMap",
            "Deviation Map",
            "Select source and target surfaces to compute signed deviation",
        ),
        K::PointLocator => (
            "Surfacing.PointLocator",
            "Point Locator",
            "Pick a 3D point or surface entity to pin an associative locator",
        ),
        K::CurveCurvatureLocator => (
            "Surfacing.CurveCurvatureLocator",
            "Curve Curvature Locator",
            "Select an edge or curve to pin curvature and tangent callouts",
        ),
        K::SurfaceContinuityLocator => (
            "Surfacing.SurfaceContinuityLocator",
            "Surface Continuity Locator",
            "Select mating surface edges to pin G0-G3 continuity gauges",
        ),
        K::MeasureDistance => (
            "Surfacing.MeasureDistance",
            "Measure Distance",
            "Select two entities or probe points to measure exact clearance",
        ),
        K::MinMaxGap => (
            "Surfacing.MinMaxGap",
            "Min/Max Gap",
            "Select two curves or surfaces to locate minimum and maximum gaps",
        ),
        K::SubdPrimitive => (
            "Surfacing.SubdPrimitive",
            "SubD Primitive",
            "Choose a Catmull-Clark box, sphere, cylinder, or torus cage",
        ),
        K::SubdExtrude => (
            "Surfacing.SubdExtrude",
            "SubD Extrude",
            "Select SubD cage faces or edges to extrude along normal or axis",
        ),
        K::SubdCrease => (
            "Surfacing.SubdCrease",
            "SubD Crease",
            "Select SubD edges or vertices and specify crease sharpness",
        ),
        K::SubdBridge => (
            "Surfacing.SubdBridge",
            "SubD Bridge",
            "Select two SubD edge loops to bridge with smooth quad spans",
        ),
        K::SubdToNurbs => (
            "Surfacing.SubdToNurbs",
            "SubD to NURBS",
            "Select a SubD or Freeform cage to convert to Class-A NURBS patches",
        ),
        K::SubdAlignToCurve => (
            "Surfacing.SubdAlignToCurve",
            "SubD Align to Curve",
            "Select SubD boundary edge loop and target 3D curve",
        ),
        K::NurbsToMesh => (
            "Surfacing.NurbsToMesh",
            "NURBS to Mesh",
            "Select NURBS surfaces and specify chordal tessellation tolerance",
        ),
        K::MeshSmooth => (
            "Surfacing.MeshSmooth",
            "Mesh Smooth",
            "Select triangle mesh and tune Taubin smoothing weight and iterations",
        ),
        K::MeshReduce => (
            "Surfacing.MeshReduce",
            "Mesh Reduce",
            "Select triangle mesh and specify target triangle count or ratio",
        ),
        K::MeshHoleFill => (
            "Surfacing.MeshHoleFill",
            "Mesh Hole Fill",
            "Select mesh boundary loops to close with tangent or curvature fairing",
        ),
        K::MeshOffset => (
            "Surfacing.MeshOffset",
            "Mesh Offset",
            "Select triangle mesh and specify signed normal offset distance",
        ),
        K::FitNurbsFromMesh => (
            "Surfacing.FitNurbsFromMesh",
            "Fit NURBS from Mesh",
            "Select scan mesh region and specify target UV degrees and deviation limit",
        ),
        K::LatticeFfd => (
            "Surfacing.LatticeFfd",
            "Lattice FFD",
            "Select target surface and define 3D lattice control point divisions",
        ),
        K::BendDeform => (
            "Surfacing.BendDeform",
            "Bend Deform",
            "Select surface, bend axis, active range, and total bend angle",
        ),
        K::TwistDeform => (
            "Surfacing.TwistDeform",
            "Twist Deform",
            "Select surface, twist axis, active range, and twist angle",
        ),
        K::TaperDeform => (
            "Surfacing.TaperDeform",
            "Taper Deform",
            "Select surface, taper axis, and linear taper scale factor",
        ),
        K::StretchDeform => (
            "Surfacing.StretchDeform",
            "Stretch Deform",
            "Select surface, stretch axis, and positive axial scale ratio",
        ),
        K::CanvasMarkup => (
            "Surfacing.CanvasMarkup",
            "Canvas Markup",
            "Attach 2D sketch plane or viewport review markup strokes and notes",
        ),
        K::LayerCollections => (
            "Surfacing.LayerCollections",
            "Layer Collections",
            "Create, rename, color, lock, and assign surface bodies to studio layers",
        ),
        K::DisplayStyle => (
            "Surfacing.DisplayStyle",
            "Display Style",
            "Switch viewport shading mode, wireframe edges, and ground shadows",
        ),
        K::StudioLighting => (
            "Surfacing.StudioLighting",
            "Studio Lighting",
            "Configure IBL studio rig, key light azimuth, and shadow softness",
        ),
        K::StageWorkspace => (
            "Surfacing.StageWorkspace",
            "Stage & Variants",
            "Manage surfacing stage presets, studio floors, and design variants",
        ),
        K::TurntableAnimation => (
            "Surfacing.TurntableAnimation",
            "Turntable Animation",
            "Configure turntable duration, camera orbit angle, and playback frame rate",
        ),
    }
}
