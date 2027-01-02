// SPDX-License-Identifier: GPL-2.0-only
//! The curves that a section or a break makes from one curve (#4405).
use super::{
    CurveEditRecipe, CurveParents, SurfacingOperation, inputs::resolve_work_plane_ref,
    resolve::ResolveCtx,
};
use crate::surfacing::{
    NurbsCurve3D,
    curve_tools::reshape::{CurveDivision, Cutters, divide_curve},
};

/// Divide the first source of the feature again. The other sources cut it.
pub(super) fn refresh_pieces(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    if let SurfacingOperation::CurvePieces {
        curves, parents, ..
    } = op
        && let Some(CurveEditRecipe::Divide { division }) = ctx.curve_edit_recipe
    {
        *curves = divided(division, ctx)?;
        *parents = along_source(curves.len(), ctx)?;
    }
    Ok(())
}

/// The parents of `count` pieces, which have their numbers from the start of the source.
fn along_source(count: usize, ctx: &ResolveCtx<'_>) -> Result<Vec<CurveParents>, String> {
    let source = ctx.refs.sketch_curve_refs.first();
    let source = source.ok_or("curve division: expected a reference to its curve")?;
    let places = (0..).take(count);
    Ok(places
        .map(|place| CurveParents::on_source(source, place))
        .collect())
}

fn divided(division: &CurveDivision, ctx: &ResolveCtx<'_>) -> Result<Vec<NurbsCurve3D>, String> {
    let sources = ctx.resolve_curves()?;
    let [source, cutters @ ..] = sources.as_slice() else {
        return Err("curve division has 0 curves: expected one curve or more".into());
    };
    let plane = ctx.work_plane_ref();
    let plane = plane.map(|plane| resolve_work_plane_ref(ctx.snapshot, plane));
    let cutters = Cutters {
        curves: cutters,
        plane: plane.transpose()?,
    };
    divide_curve(source, &cutters, division)
}
