// SPDX-License-Identifier: GPL-2.0-only
//! Cages that a bridge or a mirror makes from the cage of a body, which they follow (#4405).
use super::{
    CurveEditRecipe, SurfacingGeometryRef, SurfacingOperation,
    cage_thicken::{source_cage, to_operation},
    inputs_resolve::resolve_work_plane_ref,
    resolve::ResolveCtx,
};
use crate::{
    eval_source::PartEvalSnapshot,
    feature::FeatureId,
    surfacing::subd::{BridgePath, BridgeShape, MirrorPlane},
};
use serde::{Deserialize, Serialize};

/// New faces between two sets of faces of one cage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CageBridge {
    /// The numbers of the cage faces of each side.
    pub sides: [Vec<usize>; 2],
    /// The number of faces along the bridge.
    pub rows: usize,
    /// The number of full turns of the bridge.
    pub twists: f64,
}

impl CageBridge {
    /// The cage of the body that `source` names, as it is before `before`, with the bridge.
    pub(crate) fn operation(
        &self,
        snapshot: &PartEvalSnapshot,
        source: &SurfacingGeometryRef,
        before: Option<FeatureId>,
    ) -> Result<SurfacingOperation, String> {
        let (cage, level) = source_cage(snapshot, source, before)?;
        let path = BridgePath {
            rows: self.rows,
            twists: self.twists,
        };
        let made = cage.bridged(&self.sides, path, BridgeShape::Blend);
        let made = made.map_err(|cause| cause.to_string())?;
        // The corners of the holes are irregular points, which need one level to be smooth.
        Ok(to_operation(made, level.max(1)))
    }
}

/// The mirror image of a cage, alone or joined to the cage.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CageMirror {
    /// The largest distance of a vertex from its image that the weld closes. No weld without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weld_cm: Option<f64>,
    /// The cage and its image meet, thus the result takes the place of the source. Without it the
    /// image is a body of its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_joined: bool,
}

impl From<CageMirror> for CurveEditRecipe {
    fn from(mirror: CageMirror) -> Self {
        Self::CageMirror { mirror }
    }
}

/// The body that gets a mirror image, and the mirror plane.
#[derive(Clone, Copy)]
pub(crate) struct MirrorSource<'a> {
    pub(crate) body: &'a SurfacingGeometryRef,
    pub(crate) plane: &'a SurfacingGeometryRef,
    pub(crate) before: Option<FeatureId>,
}

impl<'a> MirrorSource<'a> {
    /// `before` is the feature that reads the source; it sees only the features before it.
    pub(crate) fn new(
        body: &'a SurfacingGeometryRef,
        plane: &'a SurfacingGeometryRef,
        before: Option<FeatureId>,
    ) -> Self {
        Self {
            body,
            plane,
            before,
        }
    }
}

impl CageMirror {
    /// The recipe for a weld distance. It finds whether the cage meets its image.
    pub(crate) fn new(
        weld_cm: Option<f64>,
        snapshot: &PartEvalSnapshot,
        source: MirrorSource<'_>,
    ) -> Result<Self, String> {
        let is_joined = match weld_cm {
            None => false,
            Some(tolerance) => {
                let cage = source_cage(snapshot, source.body, source.before)?.0;
                let joined = cage.joined_with_image(plane_of(snapshot, source)?, tolerance);
                joined.map_err(|cause| cause.to_string())?.is_some()
            }
        };
        Ok(Self { weld_cm, is_joined })
    }

    pub(crate) fn operation(
        &self,
        snapshot: &PartEvalSnapshot,
        source: MirrorSource<'_>,
    ) -> Result<SurfacingOperation, String> {
        let (cage, level) = source_cage(snapshot, source.body, source.before)?;
        let plane = plane_of(snapshot, source)?;
        let made = match self.weld_cm.filter(|_| self.is_joined) {
            None => cage.mirrored(plane).map(Some),
            Some(tolerance) => cage.joined_with_image(plane, tolerance),
        };
        let made = made.map_err(|cause| cause.to_string())?;
        let made = made.ok_or("the body does not meet its image at the mirror plane now")?;
        Ok(to_operation(made, level.max(1)))
    }
}

fn plane_of(snapshot: &PartEvalSnapshot, source: MirrorSource<'_>) -> Result<MirrorPlane, String> {
    let (origin, normal) = resolve_work_plane_ref(snapshot, source.plane)?;
    MirrorPlane::new(origin, normal).map_err(|cause| cause.to_string())
}

/// Make the cage again when a bridge or a mirror makes it. False for all other cages.
pub(super) fn refresh_combined_cage(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    let body = || ctx.first_surf_ref().ok_or("expected the body of the cage");
    let plane = || ctx.work_plane_ref().ok_or("expected a mirror plane");
    *op = match ctx.curve_edit_recipe {
        Some(CurveEditRecipe::CageBridge { bridge }) => {
            bridge.operation(ctx.snapshot, body()?, ctx.self_id)?
        }
        Some(CurveEditRecipe::CageMirror { mirror }) => {
            let source = MirrorSource::new(body()?, plane()?, ctx.self_id);
            mirror.operation(ctx.snapshot, source)?
        }
        _ => return Ok(false),
    };
    Ok(true)
}
