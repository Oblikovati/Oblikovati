// SPDX-License-Identifier: GPL-2.0-only
//! SubD-to-NURBS conversion of the quad faces of a Catmull-Clark cage into
//! clamped bicubic B-spline `NurbsSurfacePatch`es and multi-patch ADR-0044 `BrepBodyModel`
//! (Milestone M49 P4, #4257).

use super::{
    SubdCage, SubdError,
    borders::border_edges,
    catmull_clark_subdivide,
    patch_points::{BezierNet, PatchPoints},
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

/// Output of converting a SubD cage into bicubic NURBS patches, one for each face, and an ADR-0044 B-Rep body.
#[derive(Clone, Debug, PartialEq)]
pub struct SubdNurbsConversion {
    pub patches: Vec<NurbsSurfacePatch>,
    pub brep_body: BrepBodyModel,
}

/// Convert each face of `cage`, after `pre_subdiv_levels` of Catmull-Clark subdivision, into a
/// bicubic `NurbsSurfacePatch`, and assemble them into one ADR-0044 `BrepBodyModel`.
///
/// A patch is exact, but not beside a point with a number of faces other than four; there it is
/// close to the surface and joins its neighbors without a gap. More levels make that area smaller.
/// A closed cage gives a solid body.
/// A cage with creases gets at least one level, because a crease is a rule of the subdivision.
///
/// Example: `let conv = subd_to_nurbs_patches(&cage, 2)?;`
pub fn subd_to_nurbs_patches(
    cage: &SubdCage,
    pre_subdiv_levels: usize,
) -> Result<SubdNurbsConversion, SubdError> {
    let has_creases = !cage.edge_creases.is_empty() || !cage.vertex_creases.is_empty();
    let levels = pre_subdiv_levels.max(usize::from(has_creases));
    let refined = catmull_clark_subdivide(cage, levels)?;
    let points = PatchPoints::new(&refined)?;
    let patches = points.nets().map(|net| bicubic_patch(&net));
    let patches = patches.collect::<Result<Vec<_>, _>>()?;
    let mut brep_body = patches_to_brep_body(&patches)?;
    brep_body.lumps = refined
        .pieces()
        .iter()
        .map(|piece| lump_of(piece))
        .collect();
    brep_body.solid = border_edges(refined.faces.iter()).is_empty();
    Ok(SubdNurbsConversion { patches, brep_body })
}

/// Each separate piece of a cage is one lump of the body.
fn lump_of(faces: &[usize]) -> BrepLumpModel {
    let faces = faces.iter().map(|face| *face as i32).collect();
    BrepLumpModel {
        shells: vec![BrepShellModel { faces }],
        wires: Vec::new(),
    }
}

/// Assemble a non-empty slice of `NurbsSurfacePatch`es into a single-shell ADR-0044
/// `BrepBodyModel` so Martensite stitches shared patch boundaries.
///
/// Example: `let body = patches_to_brep_body(&patches)?;`
pub fn patches_to_brep_body(patches: &[NurbsSurfacePatch]) -> Result<BrepBodyModel, SubdError> {
    if patches.is_empty() {
        return Err(SubdError::NoPatches);
    }
    let faces = patches.iter().map(patch_to_brep_face).collect();
    let shell = BrepShellModel {
        faces: (0..patches.len() as i32).collect(),
    };
    Ok(BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![BrepLumpModel {
            shells: vec![shell],
            wires: Vec::new(),
        }],
    })
}

fn patch_to_brep_face(patch: &NurbsSurfacePatch) -> BrepFaceModel {
    BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "bspline".to_string(),
            bspline: Some(patch.to_bspline_surface_model()),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn bicubic_patch(net: &BezierNet) -> Result<NurbsSurfacePatch, SubdError> {
    let clamped = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let net = net.iter().map(|row| row.to_vec()).collect();
    let patch = NurbsSurfacePatch::new(3, 3, clamped.clone(), clamped, net, None)?;
    Ok(patch)
}
