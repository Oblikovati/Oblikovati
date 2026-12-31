// SPDX-License-Identifier: GPL-2.0-only
//! Unified Surfacing (`Surface` tab) command vocabulary entries (#4248-#4261).
use super::{CommandCategory, CommandContext, CommandSpec};

#[rustfmt::skip]
pub(super) const UNIFIED_SURFACING_COMMANDS: &[CommandSpec] = &[
    // Surface — Create
    CommandSpec::new("Surface.Skin", "SURFSKIN", &["SKIN"], CommandCategory::Surface, CommandContext::Part, "Loft a Class-A skin surface across section curves.", "SURFSKIN (curves)"),
    CommandSpec::new("Surface.Rail", "SURFRAIL", &["RAIL"], CommandCategory::Surface, CommandContext::Part, "Sweep a generation curve along one or two rail curves.", "SURFRAIL (gen) (rail)"),
    CommandSpec::new("Surface.Square", "SURFSQUARE", &["SQUARE"], CommandCategory::Surface, CommandContext::Part, "Build a four-sided Coons/Gordon square surface.", "SURFSQUARE (c1) (c2) (c3) (c4)"),
    CommandSpec::new("Surface.Revolve", "SURFREVOLVE", &[], CommandCategory::Surface, CommandContext::Part, "Revolve a profile curve into a NURBS surface.", "SURFREVOLVE (curve) (axis)"),
    CommandSpec::new("Surface.Primitive.Plane", "SURFPLANE", &[], CommandCategory::Surface, CommandContext::Part, "Create a NURBS plane primitive surface.", "SURFPLANE"),
    CommandSpec::new("Surface.Primitive.Cylinder", "SURFCYLINDER", &[], CommandCategory::Surface, CommandContext::Part, "Create a NURBS cylinder primitive surface.", "SURFCYLINDER"),
    CommandSpec::new("Surface.Primitive.Sphere", "SURFSPHERE", &[], CommandCategory::Surface, CommandContext::Part, "Create a NURBS sphere primitive surface.", "SURFSPHERE"),
    CommandSpec::new("Surface.Primitive.Cone", "SURFCONE", &[], CommandCategory::Surface, CommandContext::Part, "Create a NURBS cone primitive surface.", "SURFCONE"),
    CommandSpec::new("Surface.Primitive.Torus", "SURFTORUS", &[], CommandCategory::Surface, CommandContext::Part, "Create a NURBS torus primitive surface.", "SURFTORUS"),
    CommandSpec::new("Surface.Primitive.Cube", "SURFCUBE", &[], CommandCategory::Surface, CommandContext::Part, "Create a NURBS cube primitive surface.", "SURFCUBE"),
    CommandSpec::new("Surface.SubD", "SUBD", &["SUBDSURFACE"], CommandCategory::Surface, CommandContext::Part, "Create or edit a subdivision surface.", "SUBD"),
    // Surface — Blend & Fillet / Modify
    CommandSpec::new("Surface.Fillet", "SURFFILLET", &["SURFROUND"], CommandCategory::Surface, CommandContext::Part, "Create a Class-A round or G2/G3 fillet between surfaces.", "SURFFILLET (s1) (s2) 5"),
    CommandSpec::new("Surface.Untrim", "SURFUNTRIM", &["UNTRIM"], CommandCategory::Surface, CommandContext::Part, "Restore trimmed regions of a surface.", "SURFUNTRIM (surface)"),
    CommandSpec::new("Surface.Align", "SURFALIGN", &["ALIGNSURF"], CommandCategory::Surface, CommandContext::Part, "Align surface boundary to G0/G1/G2/G3 continuity.", "SURFALIGN (s1) (s2)"),
    CommandSpec::new("Surface.Rebuild", "SURFREBUILD", &["REBUILDSURF"], CommandCategory::Surface, CommandContext::Part, "Rebuild a surface with target degree and span counts.", "SURFREBUILD (surface)"),
    CommandSpec::new("Surface.Fair", "SURFFAIR", &["FAIRSURF"], CommandCategory::Surface, CommandContext::Part, "Fair and smooth curvature distribution on a surface.", "SURFFAIR (surface)"),
    CommandSpec::new("Surface.Detach", "DETACH", &[], CommandCategory::Surface, CommandContext::Part, "Divide a curve or a surface at one parameter.", "DETACH (curve or surface)"),
    CommandSpec::new("Surface.Attach", "ATTACH", &[], CommandCategory::Surface, CommandContext::Part, "Join two curves or two surfaces into one.", "ATTACH (curve or surface) (curve or surface)"),
    // Surface — Curves
    CommandSpec::new("Surface.CvCurve", "CVCURVE", &[], CommandCategory::Surface, CommandContext::Part, "Draw a 3D NURBS curve by control vertices.", "CVCURVE 0,0,0 5,5,0 10,0,0"),
    CommandSpec::new("Surface.EditPointCurve", "EPCURVE", &["EDITPOINTCURVE"], CommandCategory::Surface, CommandContext::Part, "Draw a 3D NURBS curve through edit points.", "EPCURVE 0,0,0 5,5,0 10,0,0"),
    CommandSpec::new("Surface.BlendCurve", "BLENDCURVE", &[], CommandCategory::Surface, CommandContext::Part, "Create a G1/G2/G3 blend curve between two curves.", "BLENDCURVE (c1) (c2)"),
    CommandSpec::new("Surface.KeypointCurve", "KEYPOINTCURVE", &[], CommandCategory::Surface, CommandContext::Part, "Create a keypoint line, arc, or circle curve.", "KEYPOINTCURVE"),
    CommandSpec::new("Surface.CurveFillet", "CURVEFILLET", &[], CommandCategory::Surface, CommandContext::Part, "Create a circular or freeform fillet between curves.", "CURVEFILLET (c1) (c2) 5"),
    CommandSpec::new("Surface.ReverseCurve", "REVERSECURVE", &[], CommandCategory::Surface, CommandContext::Part, "Reverse the parametrization direction of a curve.", "REVERSECURVE (curve)"),
    CommandSpec::new("Surface.RebuildCurve", "REBUILDCURVE", &[], CommandCategory::Surface, CommandContext::Part, "Rebuild a curve to a chosen degree and span count.", "REBUILDCURVE (curve)"),
    CommandSpec::new("Surface.FairCurve", "FAIRCURVE", &[], CommandCategory::Surface, CommandContext::Part, "Smooth curvature comb on a curve.", "FAIRCURVE (curve)"),
    CommandSpec::new("Surface.PlanarizeCurve", "PLANARIZECURVE", &["PLANARIZE"], CommandCategory::Surface, CommandContext::Part, "Project and flatten a 3D curve onto a plane.", "PLANARIZECURVE (curve)"),
    CommandSpec::new("Surface.ProjectCos", "PROJECTCOS", &["COS"], CommandCategory::Surface, CommandContext::Part, "Project a curve onto a surface as a curve-on-surface.", "PROJECTCOS (curve) (surface)"),
    CommandSpec::new("Surface.OffsetCurve", "OFFSETCURVE", &[], CommandCategory::Surface, CommandContext::Part, "Offset a 3D curve or curve-on-surface.", "OFFSETCURVE (curve) 2"),
    CommandSpec::new("Surface.TrimCurve", "TRIMCURVE", &[], CommandCategory::Surface, CommandContext::Part, "Trim a curve where a cutting curve crosses it.", "TRIMCURVE (curve) (cutting curve)"),
    // Surface — Sculpt, Deform & Mesh
    CommandSpec::new("Surface.EditCvs", "EDITCVS", &["CVMOVE"], CommandCategory::Surface, CommandContext::Part, "Interactively sculpt control vertices of curves or surfaces.", "EDITCVS (surface)"),
    CommandSpec::new("Surface.LatticeFfd", "LATTICEFFD", &["FFD"], CommandCategory::Surface, CommandContext::Part, "Deform geometry using a free-form deformation lattice.", "LATTICEFFD (surface)"),
    CommandSpec::new("Surface.DeformLattice", "DEFORMLATTICE", &[], CommandCategory::Surface, CommandContext::Part, "Deform geometry using a free-form deformation lattice.", "DEFORMLATTICE (surface)"),
    CommandSpec::new("Surface.BendDeform", "BENDDEFORM", &[], CommandCategory::Surface, CommandContext::Part, "Apply global bend deformation to surfaces or meshes.", "BENDDEFORM (surface)"),
    CommandSpec::new("Surface.TwistDeform", "TWISTDEFORM", &[], CommandCategory::Surface, CommandContext::Part, "Apply global twist deformation to surfaces or meshes.", "TWISTDEFORM (surface)"),
    CommandSpec::new("Surface.DeformTwist", "DEFORMTWIST", &[], CommandCategory::Surface, CommandContext::Part, "Apply global twist deformation to surfaces or meshes.", "DEFORMTWIST (surface)"),
    CommandSpec::new("Surface.TaperDeform", "TAPERDEFORM", &[], CommandCategory::Surface, CommandContext::Part, "Apply global taper deformation to surfaces or meshes.", "TAPERDEFORM (surface)"),
    CommandSpec::new("Surface.StretchDeform", "STRETCHDEFORM", &[], CommandCategory::Surface, CommandContext::Part, "Apply global stretch deformation to surfaces or meshes.", "STRETCHDEFORM (surface)"),
    CommandSpec::new("Surface.NurbsToMesh", "NURBSTOMESH", &[], CommandCategory::Surface, CommandContext::Part, "Tessellate NURBS surfaces into a polygon mesh.", "NURBSTOMESH (surface)"),
    CommandSpec::new("Surface.MeshSmooth", "MESHSMOOTH", &[], CommandCategory::Surface, CommandContext::Part, "Smooth a polygon mesh.", "MESHSMOOTH (mesh)"),
    CommandSpec::new("Surface.MeshReduce", "MESHREDUCE", &[], CommandCategory::Surface, CommandContext::Part, "Decimate/reduce polygon count of a mesh.", "MESHREDUCE (mesh)"),
    CommandSpec::new("Surface.MeshHoleFill", "MESHHOLEFILL", &["HOLEFILL"], CommandCategory::Surface, CommandContext::Part, "Fill boundary holes in a polygon mesh.", "MESHHOLEFILL (mesh)"),
    CommandSpec::new("Surface.MeshOffset", "MESHOFFSET", &[], CommandCategory::Surface, CommandContext::Part, "Offset a polygon mesh by a distance.", "MESHOFFSET (mesh) 1"),
    CommandSpec::new("Surface.FitNurbsFromMesh", "FITNURBS", &["MESH2NURBS"], CommandCategory::Surface, CommandContext::Part, "Fit analytic NURBS patches from a polygon mesh.", "FITNURBS (mesh)"),
    // Surface — Pivot, Construction Aids & Symmetry
    CommandSpec::new("Surface.CenterPivot", "CENTERPIVOT", &[], CommandCategory::Surface, CommandContext::Part, "Center the active surfacing pivot to selection bounds.", "CENTERPIVOT"),
    CommandSpec::new("Surface.LocalAxes", "LOCALAXES", &[], CommandCategory::Surface, CommandContext::Part, "Toggle local coordinate axes display for surfacing.", "LOCALAXES"),
    CommandSpec::new("Surface.ConstructionPlane", "CPLANE", &[], CommandCategory::Surface, CommandContext::Part, "Create a surfacing construction plane.", "CPLANE"),
    CommandSpec::new("Surface.ToggleConstructionPlane", "TOGGLECPLANE", &[], CommandCategory::Surface, CommandContext::Part, "Toggle active construction plane mode.", "TOGGLECPLANE"),
    CommandSpec::new("Surface.Symmetry", "SYMMETRY", &["SYMMETRICMODELING"], CommandCategory::Surface, CommandContext::Part, "Toggle symmetric surfacing modeling.", "SYMMETRY"),
    CommandSpec::new("Surface.SymmetryPlane", "SYMMETRYPLANE", &[], CommandCategory::Surface, CommandContext::Part, "Set the selected plane as the symmetry plane.", "SYMMETRYPLANE (plane)"),
    CommandSpec::new("Surface.SuspendSymmetry", "SUSPENDSYMMETRY", &[], CommandCategory::Surface, CommandContext::Part, "Turn the symmetry off and keep its plane.", "SUSPENDSYMMETRY"),
    CommandSpec::new("Surface.RealizeMirror", "REALIZEMIRROR", &[], CommandCategory::Surface, CommandContext::Part, "Materialize symmetric mirror surfacing geometry.", "REALIZEMIRROR"),
];
