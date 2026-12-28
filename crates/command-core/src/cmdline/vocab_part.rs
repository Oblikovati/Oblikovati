// SPDX-License-Identifier: GPL-2.0-only
//! Part, classic Surface, Work Plane, and Mold/Freeform/Mesh command vocabulary entries.
use super::{CommandCategory, CommandContext, CommandSpec};

#[rustfmt::skip]
pub(super) const PART_AND_SURFACE_COMMANDS: &[CommandSpec] = &[
    // Part — create
    CommandSpec::new("Create.Extrude", "EXTRUDE", &["EXT"], CommandCategory::PartCreate, CommandContext::Part, "Extrude a profile into a solid.", "EXTRUDE (profile) 10"),
    CommandSpec::new("Create.Revolve", "REVOLVE", &["REV"], CommandCategory::PartCreate, CommandContext::Part, "Revolve a profile about an axis.", "REVOLVE (profile) (axis) 360"),
    CommandSpec::new("Create.Sweep", "SWEEP", &["SW"], CommandCategory::PartCreate, CommandContext::Part, "Sweep a profile along a path.", "SWEEP (profile) (path)"),
    CommandSpec::new("Create.Loft", "LOFT", &[], CommandCategory::PartCreate, CommandContext::Part, "Loft between two or more profiles.", "LOFT (profile1) (profile2)"),
    CommandSpec::new("Create.Coil", "HELIX", &["COIL"], CommandCategory::PartCreate, CommandContext::Part, "Create a helical coil from a profile.", "HELIX (profile) (axis)"),
    CommandSpec::new("Create.Rib", "RIB", &[], CommandCategory::PartCreate, CommandContext::Part, "Create a rib/web from an open profile.", "RIB (profile) 2"),
    CommandSpec::new("Create.Emboss", "EMBOSS", &[], CommandCategory::PartCreate, CommandContext::Part, "Emboss or engrave sketch geometry onto a face.", "EMBOSS (profile) 1"),
    CommandSpec::new("Create.Decal", "DECAL", &[], CommandCategory::PartCreate, CommandContext::Part, "Apply a decal image to a face.", "DECAL (face) (image)"),
    CommandSpec::new("Create.Grill", "GRILL", &[], CommandCategory::PartCreate, CommandContext::Part, "Create a grill feature in a plastic part.", "GRILL (boundary)"),
    CommandSpec::new("Create.Import", "IMPORT", &["IMPORTCAD"], CommandCategory::PartCreate, CommandContext::Part, "Import STEP or STL geometry into the active part.", "IMPORT (file)"),
    // Part — modify
    CommandSpec::new("Modify.Hole", "HOLE", &[], CommandCategory::PartModify, CommandContext::Part, "Place a hole feature.", "HOLE (point) 6"),
    CommandSpec::new("Modify.Boss", "BOSS", &[], CommandCategory::PartModify, CommandContext::Part, "Create a plastic boss feature.", "BOSS (point)"),
    CommandSpec::new("Modify.Fillet", "FILLETEDGE", &[], CommandCategory::PartModify, CommandContext::Part, "Round one or more solid edges.", "FILLETEDGE (edges) 2"),
    CommandSpec::new("Modify.Chamfer", "CHAMFEREDGE", &[], CommandCategory::PartModify, CommandContext::Part, "Bevel one or more solid edges.", "CHAMFEREDGE (edges) 2"),
    CommandSpec::new("Modify.Shell", "SHELL", &[], CommandCategory::PartModify, CommandContext::Part, "Hollow a solid to a wall thickness.", "SHELL (faces) 2"),
    CommandSpec::new("Modify.Thread", "THREAD", &[], CommandCategory::PartModify, CommandContext::Part, "Apply a thread to a cylindrical face.", "THREAD (face) M6"),
    CommandSpec::new("Modify.Thicken", "THICKEN", &[], CommandCategory::PartModify, CommandContext::Part, "Thicken a surface into a solid.", "THICKEN (surface) 2"),
    CommandSpec::new("Modify.Draft", "DRAFT", &["TAPER"], CommandCategory::PartModify, CommandContext::Part, "Apply a draft angle to faces.", "DRAFT (faces) (pull) 3"),
    CommandSpec::new("Modify.FaceOffset", "OFFSETFACE", &[], CommandCategory::PartModify, CommandContext::Part, "Offset a solid face.", "OFFSETFACE (face) 2"),
    CommandSpec::new("Modify.DeleteFace", "DELETEFACE", &[], CommandCategory::PartModify, CommandContext::Part, "Delete a face from a solid.", "DELETEFACE (face)"),
    CommandSpec::new("Modify.ReplaceFace", "REPLACEFACE", &[], CommandCategory::PartModify, CommandContext::Part, "Replace a solid face with a surface.", "REPLACEFACE (face) (surface)"),
    CommandSpec::new("Modify.MoveFace", "MOVEFACE", &[], CommandCategory::PartModify, CommandContext::Part, "Move a solid face.", "MOVEFACE (face) 0,0 0,2"),
    CommandSpec::new("Modify.Combine", "COMBINE", &["UNION", "SUBTRACT", "INTERSECT"], CommandCategory::PartModify, CommandContext::Part, "Boolean-combine bodies (union, cut or intersect).", "UNION (body1) (body2)"),
    CommandSpec::new("Modify.Split", "SLICE", &["SPLITBODY"], CommandCategory::PartModify, CommandContext::Part, "Split a body with a plane or surface.", "SLICE (body) (plane)"),
    CommandSpec::new("Modify.DirectEdit", "DIRECTEDIT", &["PRESSPULL"], CommandCategory::PartModify, CommandContext::Part, "Directly push/pull or edit solid geometry.", "PRESSPULL (face) 5"),
    CommandSpec::new("Modify.MoveBodies", "MOVEBODY", &["3DMOVE"], CommandCategory::PartModify, CommandContext::Part, "Move solid bodies by a vector.", "3DMOVE (body) 0,0,0 0,0,10"),
    CommandSpec::new("Modify.Mirror", "MIRRORBODY", &["EQUAL"], CommandCategory::PartModify, CommandContext::Part, "Mirror a solid body about a plane.", "MIRRORBODY (body) (plane)"),
    CommandSpec::new("Modify.RectangularPattern", "RECTPATTERN", &[], CommandCategory::PartModify, CommandContext::Part, "Pattern features/bodies in rows and columns.", "RECTPATTERN (feature) 3 2"),
    CommandSpec::new("Modify.CircularPattern", "CIRCLEPATTERN", &[], CommandCategory::PartModify, CommandContext::Part, "Pattern features/bodies around an axis.", "CIRCLEPATTERN (feature) (axis) 6"),
    CommandSpec::new("Modify.SketchDrivenPattern", "SKETCHPATTERN", &[], CommandCategory::PartModify, CommandContext::Part, "Pattern features at sketch points.", "SKETCHPATTERN (feature) (sketch)"),
    CommandSpec::new("Modify.Hull", "HULL", &[], CommandCategory::PartModify, CommandContext::Part, "Create the convex hull of selected bodies.", "HULL (body1) (body2)"),
    CommandSpec::new("Part.Simplify", "SIMPLIFY", &[], CommandCategory::PartModify, CommandContext::Part, "Remove bodies or replace them with envelopes.", "SIMPLIFY (body)"),
    CommandSpec::new("Part.RepairBodies", "REPAIRBODIES", &["REPAIR"], CommandCategory::PartModify, CommandContext::Part, "Stitch, reverse normals, or heal errors on a body.", "REPAIRBODIES (body)"),
    // Classic surfaces
    CommandSpec::new("Surface.Patch", "SURFPATCH", &["PATCH"], CommandCategory::Surface, CommandContext::Part, "Create a surface patch from boundary edges.", "SURFPATCH (edges)"),
    CommandSpec::new("Surface.Trim", "SURFTRIM", &[], CommandCategory::Surface, CommandContext::Part, "Trim a surface with a cutting object.", "SURFTRIM (surface) (curve)"),
    CommandSpec::new("Surface.Extend", "SURFEXTEND", &[], CommandCategory::Surface, CommandContext::Part, "Extend a surface edge.", "SURFEXTEND (edge) 5"),
    CommandSpec::new("Surface.Offset", "SURFOFFSET", &[], CommandCategory::Surface, CommandContext::Part, "Offset a surface by a distance.", "SURFOFFSET (surface) 2"),
    CommandSpec::new("Surface.Ruled", "RULESURF", &["RULED"], CommandCategory::Surface, CommandContext::Part, "Create a ruled surface between two curves.", "RULESURF (curve1) (curve2)"),
    CommandSpec::new("Surface.Stitch", "SURFSTITCH", &["STITCH"], CommandCategory::Surface, CommandContext::Part, "Stitch surfaces into a quilt or solid.", "SURFSTITCH (surfaces)"),
    CommandSpec::new("Surface.Sculpt", "SCULPT", &[], CommandCategory::Surface, CommandContext::Part, "Sculpt a solid from bounding surfaces.", "SCULPT (surfaces)"),
    CommandSpec::new("Surface.MidSurface", "MIDSURFACE", &[], CommandCategory::Surface, CommandContext::Part, "Create a midsurface between face pairs.", "MIDSURFACE (faces)"),
    // Work planes
    CommandSpec::new("WorkPlane.Offset", "WORKPLANE", &["PLANE"], CommandCategory::WorkPlane, CommandContext::Part, "Create a work plane offset from a face/plane.", "WORKPLANE (face) 10"),
    CommandSpec::new("WorkPlane.Midplane", "MIDPLANE", &[], CommandCategory::WorkPlane, CommandContext::Part, "Create a work plane midway between two faces.", "MIDPLANE (face1) (face2)"),
    CommandSpec::new("WorkPlane.ThreePoints", "PLANE3P", &[], CommandCategory::WorkPlane, CommandContext::Part, "Create a work plane through three points.", "PLANE3P (p1) (p2) (p3)"),
    CommandSpec::new("WorkPlane.Tangent", "TANPLANE", &[], CommandCategory::WorkPlane, CommandContext::Part, "Create a work plane tangent to a face.", "TANPLANE (face) (plane)"),
    CommandSpec::new("WorkPlane.NormalToAxis", "NORMALPLANE", &[], CommandCategory::WorkPlane, CommandContext::Part, "Create a work plane normal to an axis at a point.", "NORMALPLANE (axis) (point)"),
    // Mold, freeform & mesh
    CommandSpec::new("Mold.CoreCavity", "CORECAVITY", &[], CommandCategory::MoldFreeformMesh, CommandContext::Part, "Generate core and cavity from a part.", "CORECAVITY (part)"),
    CommandSpec::new("Freeform.Box", "FREEFORMBOX", &[], CommandCategory::MoldFreeformMesh, CommandContext::Part, "Create a freeform (T-spline) box.", "FREEFORMBOX 0,0,0 10,10,10"),
    CommandSpec::new("Freeform.Plane", "FREEFORMPLANE", &[], CommandCategory::MoldFreeformMesh, CommandContext::Part, "Create a freeform (T-spline) plane.", "FREEFORMPLANE (plane) 10 10"),
    CommandSpec::new("Freeform.QuadBall", "QUADBALL", &[], CommandCategory::MoldFreeformMesh, CommandContext::Part, "Create a freeform (T-spline) quadball.", "QUADBALL 0,0,0 5"),
    CommandSpec::new("Freeform.AlignForm", "ALIGNFORM", &["Part.AlignForm"], CommandCategory::MoldFreeformMesh, CommandContext::Part, "Align freeform geometry to a target plane.", "ALIGNFORM"),
    CommandSpec::new("Mesh.Place", "MESHPLACE", &["IMPORTMESH"], CommandCategory::MoldFreeformMesh, CommandContext::Part, "Import or place a mesh body.", "MESHPLACE (file)"),
];
