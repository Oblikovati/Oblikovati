// SPDX-License-Identifier: GPL-2.0-only
//! The cage of a profile curve that turns about an axis through the origin (#4405).
use super::{
    CurveEditRecipe, SurfacingOperation,
    cage_combine::refresh_combined_cage,
    cage_edit::refresh_edited_cage,
    cage_thicken::refresh_thick_cage,
    resolve::ResolveCtx,
    resolve_mesh_subd::{CageTuple, refresh_subd_surface},
};
use crate::surfacing::{
    NurbsCurve3D,
    subd::{CageSweep, subd_revolve_sweep},
};
use serde::{Deserialize, Serialize};

/// More segments than this in one direction make a cage that nobody can edit by hand.
const MOST_SEGMENTS: usize = 64;

/// How a profile curve makes a subdivision body.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CageRevolve {
    pub axis: [f64; 3],
    /// The angles at which the turn starts and ends.
    pub sweep_rad: [f64; 2],
    pub radial_segments: usize,
    pub profile_segments: usize,
}

impl CageRevolve {
    /// The vertices and the faces of the cage, and the subdivision levels that it needs. The
    /// profile points have equal distances along the curve.
    pub(crate) fn cage(&self, profile: &NurbsCurve3D) -> Result<LeveledCage, String> {
        self.check_segments()?;
        let points = profile.sample_by_arc_length(self.profile_segments + 1);
        let sweep = CageSweep {
            angles: self.sweep_rad,
            segments: self.radial_segments,
        };
        let made = subd_revolve_sweep(&points, [0.0; 3], self.axis, sweep);
        let (vertices, faces): CageTuple = made
            .map(|cage| (cage.vertices, cage.faces))
            .map_err(|cause| cause.to_string())?;
        let levels = levels_for(&faces);
        Ok((vertices, faces, levels))
    }

    fn check_segments(&self) -> Result<(), String> {
        let counts = [
            ("radialSegments", self.radial_segments),
            ("profileSegments", self.profile_segments),
        ];
        let is_wrong = |count: usize| !(1..=MOST_SEGMENTS).contains(&count);
        match counts.into_iter().find(|(_, count)| is_wrong(*count)) {
            Some((name, count)) => Err(format!("1 to {MOST_SEGMENTS} {name}, got {count}")),
            None => Ok(()),
        }
    }
}

/// The vertices, the faces and the subdivision levels of a cage.
type LeveledCage = (Vec<[f64; 3]>, Vec<Vec<usize>>, usize);

/// Make the cage of a subdivision body again from its profile curve or its source body.
pub(super) fn refresh_cage(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let is_made = refresh_thick_cage(op, ctx)?
        || refresh_combined_cage(op, ctx)?
        || refresh_edited_cage(op, ctx)?;
    match is_made {
        true => Ok(()),
        false => refresh_plain_cage(op, ctx),
    }
}

fn refresh_plain_cage(op: &mut SurfacingOperation, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    if let SurfacingOperation::SubdSurface {
        vertices,
        faces,
        subdiv_levels,
        ..
    } = op
    {
        match revolved_cage(ctx)? {
            Some(cage) => (*vertices, *faces, *subdiv_levels) = cage,
            None => refresh_subd_surface(vertices, faces, ctx)?,
        }
    }
    Ok(())
}

/// The cage of the live profile curve, when a profile makes the cage.
fn revolved_cage(ctx: &ResolveCtx<'_>) -> Result<Option<LeveledCage>, String> {
    let Some(CurveEditRecipe::CageRevolve { revolve }) = ctx.curve_edit_recipe else {
        return Ok(None);
    };
    let profile = ctx.first_curve()?;
    profile.map(|profile| revolve.cage(&profile)).transpose()
}

/// A point on the axis gives faces with three sides, which are smooth only after one level.
fn levels_for(faces: &[Vec<usize>]) -> usize {
    usize::from(faces.iter().any(|face| face.len() != 4))
}
