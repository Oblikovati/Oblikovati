// SPDX-License-Identifier: GPL-2.0-only
//! Fast O(F) manifold shell assembly for conformal multi-patch untrimmed BSpline bodies
//! (e.g. SubD-to-NURBS bicubic patch meshes) using `BRepBuilderAPIFastSewing` (#4257).

use super::{
    definition_lumps::{compound, promote_solid_or_keep},
    nurbs::build_bspline_surface,
};
use crate::feature::non_parametric_base::{BrepBodyModel, BrepLumpModel};
use martensite_tkbrep::{topexp::Explorer, topods::Shape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIFastSewing;

const FAST_SEW_TOL: f64 = 1e-5;

/// Attempt O(F) `BRepBuilderAPIFastSewing` for conformal multi-patch untrimmed BSpline shells, one
/// for each lump. A closed shell of a solid definition becomes a solid.
/// Returns `Ok(None)` when the body is ineligible or fast sewing reports non-zero status, so the
/// caller falls back to general `BRepBuilderAPISewing`.
///
/// Example: `if let Some((shape, keys)) = try_build_bspline_patch_shell(&definition)? { .. }`
pub(crate) fn try_build_bspline_patch_shell(
    def: &BrepBodyModel,
) -> Result<Option<(Shape, Vec<String>)>, String> {
    if !is_eligible(def) {
        return Ok(None);
    }
    let (mut pieces, mut keys) = (Vec::new(), Vec::with_capacity(def.faces.len()));
    for lump in &def.lumps {
        let Some(shell) = sew_patches(def, &lump.shells[0].faces, &mut keys)? else {
            return Ok(None);
        };
        pieces.push(shell);
    }
    if def.solid {
        pieces = pieces.into_iter().map(promote_solid_or_keep).collect();
    }
    Ok(Some((one_shape(pieces)?, keys)))
}

fn one_shape(mut pieces: Vec<Shape>) -> Result<Shape, String> {
    match pieces.len() {
        1 => Ok(pieces.remove(0)),
        _ => compound(&pieces),
    }
}

fn sew_patches(
    def: &BrepBodyModel,
    faces: &[i32],
    keys: &mut Vec<String>,
) -> Result<Option<Shape>, String> {
    let mut fast = BRepBuilderAPIFastSewing::new(FAST_SEW_TOL);
    for &number in faces {
        let face = number as usize;
        let Some(key) = add_one_patch(&mut fast, &def.faces[face], face)? else {
            return Ok(None);
        };
        keys.push(key);
    }
    fast.perform();
    let result = fast.get_result();
    if fast.get_statuses(None).unwrap_or(1) != 0 || result.is_null() {
        return Ok(None);
    }
    unwrap_single_shell(result)
}

fn add_one_patch(
    fast: &mut BRepBuilderAPIFastSewing,
    face_def: &crate::feature::non_parametric_base::BrepFaceModel,
    fi: usize,
) -> Result<Option<String>, String> {
    let Some(bspline) = face_def.surface.bspline.as_ref() else {
        return Ok(None);
    };
    let surface = build_bspline_surface(bspline)?;
    let added = fast
        .add_surface(&surface)
        .map_err(|c| format!("fast sewing add_surface[{fi}]: {c}"))?;
    Ok(added.then(|| patch_face_key(fi, face_def.associative_id)))
}

fn patch_face_key(fi: usize, associative_id: i32) -> String {
    if associative_id != 0 {
        format!("face:{associative_id}")
    } else {
        format!("face:{fi}")
    }
}

fn unwrap_single_shell(shape: &Shape) -> Result<Option<Shape>, String> {
    match shape
        .shape_type()
        .map_err(|c| format!("fast sewing shape_type: {c}"))?
    {
        ShapeEnum::Shell => Ok(Some(shape.clone())),
        ShapeEnum::Compound => find_only_shell(shape),
        _ => Ok(None),
    }
}

fn find_only_shell(shape: &Shape) -> Result<Option<Shape>, String> {
    let mut explorer = Explorer::new(shape, ShapeEnum::Shell, ShapeEnum::Shape)
        .map_err(|c| format!("fast sewing shell explorer: {c}"))?;
    let mut single: Option<Shape> = None;
    while explorer.more() {
        if single.is_some() {
            return Ok(None);
        }
        single = Some(explorer.current().clone());
        explorer
            .next()
            .map_err(|c| format!("fast sewing shell explorer next: {c}"))?;
    }
    Ok(single)
}

fn is_eligible(def: &BrepBodyModel) -> bool {
    let has_one_shell = |lump: &BrepLumpModel| lump.shells.len() == 1 && lump.wires.is_empty();
    let in_shells = def.lumps.iter().flat_map(|lump| &lump.shells);
    let in_shells: usize = in_shells.map(|shell| shell.faces.len()).sum();
    !def.lumps.is_empty()
        && def.lumps.iter().all(has_one_shell)
        && in_shells == def.faces.len()
        && def.faces.len() > 1
        && def.edges.is_empty()
        && def.faces.iter().all(face_is_eligible)
}

fn face_is_eligible(f: &crate::feature::non_parametric_base::BrepFaceModel) -> bool {
    f.surface.kind == "bspline"
        && f.loops.is_empty()
        && f.curves_on_surface.is_empty()
        && !f.param_reversed
        && f.surface
            .bspline
            .as_ref()
            .is_some_and(|s| !s.periodic_u && !s.periodic_v)
}
