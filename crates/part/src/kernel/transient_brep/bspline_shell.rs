// SPDX-License-Identifier: GPL-2.0-only
//! Fast O(F) manifold shell assembly for conformal multi-patch untrimmed BSpline bodies
//! (e.g. SubD-to-NURBS bicubic patch meshes) using `BRepBuilderAPIFastSewing` (#4257).

use super::nurbs::build_bspline_surface;
use crate::feature::non_parametric_base::BrepBodyModel;
use martensite_tkbrep::{topexp::Explorer, topods::Shape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIFastSewing;

const FAST_SEW_TOL: f64 = 1e-5;

/// Attempt O(F) `BRepBuilderAPIFastSewing` for conformal multi-patch untrimmed BSpline shells.
/// Returns `Ok(None)` when the body is ineligible or fast sewing reports non-zero status, so the
/// caller falls back to general `BRepBuilderAPISewing`.
pub(crate) fn try_build_bspline_patch_shell(
    def: &BrepBodyModel,
) -> Result<Option<(Shape, Vec<String>)>, String> {
    if !is_eligible(def) {
        return Ok(None);
    }
    let Some((mut fast, keys)) = add_bspline_patches(def)? else {
        return Ok(None);
    };
    fast.perform();
    let result = fast.get_result();
    if fast.get_statuses(None).unwrap_or(1) != 0 || result.is_null() {
        return Ok(None);
    }
    Ok(unwrap_single_shell(result)?.map(|shell| (shell, keys)))
}

fn add_bspline_patches(
    def: &BrepBodyModel,
) -> Result<Option<(BRepBuilderAPIFastSewing, Vec<String>)>, String> {
    let mut fast = BRepBuilderAPIFastSewing::new(FAST_SEW_TOL);
    let mut keys = Vec::with_capacity(def.faces.len());
    for &fi_i32 in &def.lumps[0].shells[0].faces {
        let Some(key) = add_one_patch(&mut fast, &def.faces[fi_i32 as usize], fi_i32 as usize)?
        else {
            return Ok(None);
        };
        keys.push(key);
    }
    Ok(Some((fast, keys)))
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
    let single_shell = def.lumps.len() == 1
        && def.lumps[0].shells.len() == 1
        && def.lumps[0].wires.is_empty()
        && def.lumps[0].shells[0].faces.len() == def.faces.len();
    !def.solid
        && def.faces.len() > 1
        && def.edges.is_empty()
        && single_shell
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
