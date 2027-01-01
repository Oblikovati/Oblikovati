// SPDX-License-Identifier: GPL-2.0-only
//! The cage of a subdivision body with a thickness, which follows the body that it replaces (#4405).
use super::{
    CurveEditRecipe, SubdEdgeCrease, SurfacingGeometryRef, SurfacingOperation,
    freeform_promote::freeform_to_subd_cage, inputs_resolve::feature_prefix_slice,
    resolve::ResolveCtx,
};
use crate::{
    eval_source::PartEvalSnapshot,
    feature::{AuthoredFeature, FeatureId, part::PartFeatureDefinition},
    surfacing::subd::{SubdCage, ThickenBorder, canonical_edge},
    vec3,
};
use serde::{Deserialize, Serialize};

/// How a sheet of a cage gets a thickness.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CageThicken {
    /// A negative thickness is on the other side of the sheet.
    pub thickness_cm: f64,
    pub border: ThickenBorder,
    /// No axis goes along the normals of the cage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis: Option<[f64; 3]>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flip: bool,
}

impl CageThicken {
    /// The cage with a thickness of the body that `source` names, as it is before `before`.
    pub(crate) fn operation(
        &self,
        snapshot: &PartEvalSnapshot,
        source: &SurfacingGeometryRef,
        before: Option<FeatureId>,
    ) -> Result<SurfacingOperation, String> {
        let (cage, level) = source_cage(snapshot, source, before)?;
        let thickness = if self.flip {
            -self.thickness_cm
        } else {
            self.thickness_cm
        };
        let made = cage.thickened(thickness, self.axis, self.border);
        let made = made.map_err(|cause| cause.to_string())?;
        // The corners of the border are irregular points, which need one level to be smooth.
        Ok(to_operation(made, level.max(1)))
    }
}

/// Make the cage again when this recipe makes it. False for all other cages.
pub(super) fn refresh_thick_cage(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    let Some(CurveEditRecipe::CageThicken { thicken }) = ctx.curve_edit_recipe else {
        return Ok(false);
    };
    let source = ctx.first_surf_ref();
    let source = source.ok_or("thickness of a cage: expected the body that gets it")?;
    *op = thicken.operation(ctx.snapshot, source, ctx.self_id)?;
    Ok(true)
}

/// The operation that makes the smooth surface of `cage`.
///
/// Example: `let made = to_operation(cage, 1);`
pub(crate) fn to_operation(cage: SubdCage, subdiv_levels: usize) -> SurfacingOperation {
    let creases = cage.edge_creases.into_iter();
    let creases = creases.map(|((v0, v1), sharpness)| SubdEdgeCrease { v0, v1, sharpness });
    SurfacingOperation::SubdSurface {
        vertices: cage.vertices,
        faces: cage.faces,
        subdiv_levels,
        edge_creases: creases.collect(),
        vertex_creases: cage.vertex_creases,
    }
}

/// The cage of a body with its edits, and its number of subdivision levels.
pub(crate) fn source_cage(
    snapshot: &PartEvalSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Result<(SubdCage, usize), String> {
    let mut features = feature_prefix_slice(snapshot, before).iter();
    let feature = features.find(|feature| Some(feature.id()) == source.bound_feature_id());
    cage_made_by(
        snapshot,
        feature.ok_or("the body: expected a feature before this one")?,
    )
}

/// The name of `feature` and the cage of its body with its edits.
pub(crate) fn cage_of_feature(
    snapshot: &PartEvalSnapshot,
    feature: FeatureId,
) -> Result<(String, SubdCage), String> {
    let mut features = feature_prefix_slice(snapshot, None).iter();
    let found = features.find(|it| it.id() == feature);
    let found = found.ok_or_else(|| format!("expected a subdivision body, got {feature:?}"))?;
    let (cage, _) =
        cage_made_by(snapshot, found).map_err(|cause| format!("{}: {cause}", found.name()))?;
    Ok((found.name().to_owned(), cage))
}

fn cage_made_by(
    snapshot: &PartEvalSnapshot,
    feature: &AuthoredFeature<PartFeatureDefinition>,
) -> Result<(SubdCage, usize), String> {
    let found = match feature.definition() {
        PartFeatureDefinition::Freeform(body) => {
            let cage = freeform_to_subd_cage(snapshot, body)?;
            Some(with_edits(cage, snapshot, feature.id()))
        }
        PartFeatureDefinition::Surfacing(made) => {
            cage_of(made.resolve_with_snapshot(snapshot, Some(feature.id()))?)
        }
        _ => None,
    };
    found.ok_or_else(|| no_cage(feature.name()))
}

fn no_cage(name: &str) -> String {
    format!("body {name:?} has no control cage: expected a subdivision body")
}

fn with_edits(
    mut cage: SubdCage,
    snapshot: &PartEvalSnapshot,
    feature: FeatureId,
) -> (SubdCage, usize) {
    let Some(edits) = snapshot.freeform_cages.get(&feature.0) else {
        return (cage, 0);
    };
    for (vertex, offset) in &edits.vertex_offsets {
        if let Some(at) = cage.vertices.get_mut(*vertex) {
            *at = vec3::add(*at, *offset);
        }
    }
    let creases = edits.edge_creases.iter();
    let creases = creases.map(|([a, b], sharpness)| (canonical_edge(*a, *b), *sharpness));
    cage.edge_creases.extend(creases);
    (cage, edits.level.clamp(0, 3) as usize)
}

fn cage_of(made: SurfacingOperation) -> Option<(SubdCage, usize)> {
    let SurfacingOperation::SubdSurface {
        vertices,
        faces,
        subdiv_levels,
        edge_creases,
        vertex_creases,
    } = made
    else {
        return None;
    };
    let cage = SubdCage {
        vertices,
        faces,
        edge_creases: edge_creases.iter().map(sharpness_of_edge).collect(),
        vertex_creases,
    };
    Some((cage, subdiv_levels))
}

fn sharpness_of_edge(crease: &SubdEdgeCrease) -> ((usize, usize), f64) {
    (canonical_edge(crease.v0, crease.v1), crease.sharpness)
}
