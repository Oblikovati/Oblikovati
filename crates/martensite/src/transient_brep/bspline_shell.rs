// SPDX-License-Identifier: GPL-2.0-only
//! Fast O(F) manifold shell assembly for conformal multi-patch untrimmed BSpline bodies
//! (e.g. SubD-to-NURBS bicubic patch meshes) using `BRepBuilderAPIFastSewing` (#4257).

use super::nurbs::build_bspline_surface;
use martensite_tkbrep::{topexp::Explorer, topods::Shape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIFastSewing;
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;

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
    let mut fast = BRepBuilderAPIFastSewing::new(FAST_SEW_TOL);
    let mut keys = Vec::with_capacity(def.faces.len());
    for &fi_i32 in &def.lumps[0].shells[0].faces {
        let fi = fi_i32 as usize;
        let face_def = &def.faces[fi];
        let Some(bspline) = face_def.surface.bspline.as_ref() else {
            return Ok(None);
        };
        let surface = build_bspline_surface(bspline)?;
        let added = fast
            .add_surface(&surface)
            .map_err(|cause| format!("fast sewing add_surface[{fi}]: {cause}"))?;
        if !added {
            return Ok(None);
        }
        let key = if face_def.associative_id != 0 {
            format!("face:{}", face_def.associative_id)
        } else {
            format!("face:{fi}")
        };
        keys.push(key);
    }
    fast.perform();
    let status = fast.get_statuses(None).unwrap_or(1);
    let result = fast.get_result();
    if status != 0 || result.is_null() {
        return Ok(None);
    }
    let Some(shell) = unwrap_single_shell(result)? else {
        return Ok(None);
    };
    Ok(Some((shell, keys)))
}

fn unwrap_single_shell(shape: &Shape) -> Result<Option<Shape>, String> {
    match shape
        .shape_type()
        .map_err(|cause| format!("fast sewing shape_type: {cause}"))?
    {
        ShapeEnum::Shell => return Ok(Some(shape.clone())),
        ShapeEnum::Compound => {}
        _ => return Ok(None),
    }
    let mut explorer = Explorer::new(shape, ShapeEnum::Shell, ShapeEnum::Shape)
        .map_err(|cause| format!("fast sewing shell explorer: {cause}"))?;
    let mut single: Option<Shape> = None;
    while explorer.more() {
        if single.is_some() {
            return Ok(None);
        }
        single = Some(explorer.current().clone());
        explorer
            .next()
            .map_err(|cause| format!("fast sewing shell explorer next: {cause}"))?;
    }
    Ok(single)
}

fn is_eligible(def: &BrepBodyModel) -> bool {
    if def.solid || def.faces.len() <= 1 || !def.edges.is_empty() {
        return false;
    }
    if def.lumps.len() != 1
        || def.lumps[0].shells.len() != 1
        || !def.lumps[0].wires.is_empty()
        || def.lumps[0].shells[0].faces.len() != def.faces.len()
    {
        return false;
    }
    def.faces.iter().all(|f| {
        f.surface.kind == "bspline"
            && f.loops.is_empty()
            && f.curves_on_surface.is_empty()
            && !f.param_reversed
            && f.surface
                .bspline
                .as_ref()
                .is_some_and(|s| !s.periodic_u && !s.periodic_v)
    })
}
