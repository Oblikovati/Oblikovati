// SPDX-License-Identifier: GPL-2.0-only
//! The edits of a curve that give it another length, place, or end, and the copy of a curve (#4405).
use super::{
    super::{inputs::resolve_surface_body_ref_before, resolve::ResolveCtx},
    CurveEditRecipe,
};
use crate::surfacing::{
    NurbsCurve3D,
    curve_tools::reshape::{
        ChainFit, ContactTarget, RailTransform, TangentProjection, extend_curve, fit_chain,
        project_tangent, stretch_curve, transform_to_rails,
    },
    fillets_blends::{SurfaceEdgeSide, extract_isoparam_across},
    primary_surfaces::NurbsSurfacePatch,
};
use serde::{Deserialize, Serialize};

/// An edit whose first source is the curve, and the other sources come after it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum CurveReshape {
    /// The curve goes on through more points, in cm.
    AddPoints {
        points: Vec<[f64; 3]>,
        at_start: bool,
    },
    /// One end goes to a position in cm. A floating curve also gets other parameters.
    Stretch {
        moves_start: bool,
        position: [f64; 3],
        is_floating: bool,
    },
    /// The same curve as a free curve.
    Duplicate {
        /// The source is this curve of the surface of the feature, and not its first curve.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        iso: Option<IsoLine>,
    },
    /// One curve for the chain of all sources.
    Fit { fit: ChainFit },
    /// The second and the third source are the rails.
    ToRails {
        transform: RailTransform,
        #[serde(default)]
        params: [Option<f64>; 2],
    },
    /// The target is the surface of the feature, or the second and the third source.
    ProjectTangent { options: TangentProjection },
}

/// A curve in a surface where one parameter is a fraction of its range.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IsoLine {
    /// V is the constant parameter, else U.
    pub constant_v: bool,
    pub at: f64,
}

impl IsoLine {
    /// The exact curve in `patch`.
    ///
    /// # Example
    /// `let middle = IsoLine { constant_v: true, at: 0.5 }.on(&patch)?;`
    pub(crate) fn on(self, patch: &NurbsSurfacePatch) -> Result<NurbsCurve3D, String> {
        let side = match self.constant_v {
            true => SurfaceEdgeSide::UMax,
            false => SurfaceEdgeSide::VMax,
        };
        extract_isoparam_across(patch, side, self.at)
    }
}

impl CurveReshape {
    fn made_from(
        &self,
        sources: &[NurbsCurve3D],
        surface: Option<&NurbsSurfacePatch>,
    ) -> Result<NurbsCurve3D, String> {
        if let Self::Duplicate { iso: Some(iso) } = self {
            return iso.on(surface.ok_or("duplicate: expected the surface of the curve")?);
        }
        let source = sources.first();
        self.made_of(
            source.ok_or("curve edit has 0 curves: expected one curve or more")?,
            sources,
            surface,
        )
    }

    fn stretched(&self, source: &NurbsCurve3D) -> Result<NurbsCurve3D, String> {
        match self {
            Self::Stretch {
                moves_start,
                position,
                is_floating,
            } => stretch_curve(source, *moves_start, *position, *is_floating),
            _ => Ok(source.clone()),
        }
    }

    fn made_of(
        &self,
        source: &NurbsCurve3D,
        sources: &[NurbsCurve3D],
        surface: Option<&NurbsSurfacePatch>,
    ) -> Result<NurbsCurve3D, String> {
        match self {
            Self::Duplicate { .. } => Ok(source.clone()),
            Self::AddPoints { points, at_start } => extend_curve(source, points, *at_start),
            Self::Stretch { .. } => self.stretched(source),
            Self::Fit { fit } => fit_chain(sources, *fit),
            Self::ToRails { transform, params } => {
                transform_to_rails(source, two_others(sources)?, *params, *transform)
            }
            Self::ProjectTangent { options } => {
                project_tangent(source, &contact_target(sources, surface)?, options)
            }
        }
    }
}

fn contact_target<'a>(
    sources: &'a [NurbsCurve3D],
    surface: Option<&'a NurbsSurfacePatch>,
) -> Result<ContactTarget<'a>, String> {
    Ok(match surface {
        Some(patch) => ContactTarget::Surface(patch),
        None => ContactTarget::Crossing(two_others(sources)?),
    })
}

fn two_others(sources: &[NurbsCurve3D]) -> Result<[&NurbsCurve3D; 2], String> {
    match sources {
        [_, first, second] => Ok([first, second]),
        _ => Err(format!(
            "curve edit has {} curves: expected 3, the curve and two others",
            sources.len()
        )),
    }
}

/// Make the curve of a [`CurveReshape`] again from its current sources.
pub(crate) fn refresh_reshaped_curve(
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(CurveEditRecipe::Reshape { reshape }) = ctx.curve_edit_recipe else {
        return Ok(());
    };
    let surface = ctx.refs.body_refs.first();
    let patch = surface.map(|it| resolve_surface_body_ref_before(ctx.snapshot, it, ctx.self_id));
    let patch = patch.transpose()?.map(|(patch, _)| patch);
    *curve = reshape.made_from(&ctx.resolve_curves()?, patch.as_ref())?;
    Ok(())
}

#[cfg(test)]
#[path = "curve_reshape_tests.rs"]
mod tests;
