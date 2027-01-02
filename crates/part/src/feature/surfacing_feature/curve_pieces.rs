// SPDX-License-Identifier: GPL-2.0-only
//! The curves that a section or a break makes from one curve (#4405).
use super::{
    CurveEditRecipe, CurveParents, SurfacingOperation, inputs::resolve_work_plane_ref,
    resolve::ResolveCtx,
};
use crate::surfacing::curve_tools::reshape::{Cutters, divide_curve};

/// Divide the first source of the feature again. The other sources cut it.
pub(super) fn refresh_pieces(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let SurfacingOperation::CurvePieces {
        curves, parents, ..
    } = op
    else {
        return Ok(());
    };
    let Some(CurveEditRecipe::Divide { division }) = ctx.curve_edit_recipe else {
        return Ok(());
    };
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
    *curves = divide_curve(source, &cutters, division)?;
    let first = ctx.refs.sketch_curve_refs.first();
    let made_by = first.ok_or("curve division: expected a reference to its curve")?;
    let along = (0..).take(curves.len());
    *parents = along
        .map(|place| CurveParents::on_source(made_by, place))
        .collect();
    Ok(())
}
