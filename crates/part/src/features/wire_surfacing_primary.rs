// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for canonical F04 primary surfacing kind `boundaryPatch` deserializing canonical `oblikovati_api::wire::featureargs::*` DTOs
//! (#4251, #4261).

use crate::{
    document::PartDocument,
    document_sketch::PlacedSketch,
    eval::PartEvaluationService,
    feature::{
        boundary_patch::{
            BoundaryCondition, BoundaryCurveRef, BoundaryEdgeSet, BoundaryPatchDefinition,
            BoundaryPatchRecipe,
        },
        part::PartFeatureDefinition,
    },
    features::{
        feature_args::refuse_unused,
        wire_helpers::{dto::resolve_open_or_closed_profile, wire_err},
        wire_surfacing_boundary_patch::build_edge_loop_patch,
        wire_surfacing_refs::eval_length_expr_or,
    },
};
use oblikovati_api::wire::featureargs::{BoundaryPatch, KIND_BOUNDARY_PATCH};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for canonical `boundaryPatch`.
pub(crate) fn wire_add_boundary_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: BoundaryPatch =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_BOUNDARY_PATCH, e))?;
    if let Some(edge_refs) = args.edge_loop_refs.as_deref().filter(|r| !r.is_empty()) {
        return build_edge_loop_patch(doc, eval, &args, edge_refs);
    }
    build_sketch_boundary_patch(doc, &args)
}

fn sketch_boundary_recipe(edges: Vec<BoundaryCurveRef>) -> BoundaryPatchRecipe {
    let edge_set = BoundaryEdgeSet {
        edges,
        condition: BoundaryCondition::Free,
        weight: 1.0,
    };
    BoundaryPatchRecipe {
        version: 1,
        automatic_edge_chain: true,
        edge_sets: vec![edge_set],
        guide_rails: Vec::new(),
    }
}

fn build_sketch_boundary_patch(
    doc: &PartDocument,
    args: &BoundaryPatch,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    refuse_edge_only_args(doc, args)?;
    let sketch = doc
        .sketches()
        .at_wire_index(args.sketch_index)
        .map_err(|cause| wire_err("boundaryPatch.sketchIndex", cause))?;
    let recipe = sketch_boundary_recipe(profile_edges(doc, sketch, args.profile_index)?);
    let def = BoundaryPatchDefinition::from_recipe(recipe)
        .map_err(|cause| wire_err(KIND_BOUNDARY_PATCH, cause))?;
    Ok((
        "BoundaryPatch".to_owned(),
        PartFeatureDefinition::BoundaryPatch(Box::new(def)),
    ))
}

/// A sketch profile is flat and has no neighbour faces, so these arguments have no effect on it.
fn refuse_edge_only_args(doc: &PartDocument, args: &BoundaryPatch) -> Result<(), DomainError> {
    let condition = args.condition.trim().to_ascii_lowercase();
    let crown = eval_length_expr_or(doc, &args.crown, 0.0, "boundaryPatch.crown")?;
    let is_set = |list: &Option<Vec<String>>| list.as_ref().is_some_and(|list| !list.is_empty());
    let unused = [
        (
            "condition",
            !["", "free", "g0"].contains(&condition.as_str()),
        ),
        ("tangentWeight", ![0.0, 1.0].contains(&args.tangent_weight)),
        ("crown", crown != 0.0),
        ("guideRailRefs", is_set(&args.guide_rail_refs)),
        ("boundaryContinuities", is_set(&args.boundary_continuities)),
    ];
    refuse_unused("boundaryPatch of a sketch", &unused)
}

fn profile_edges(
    doc: &PartDocument,
    sketch: &PlacedSketch,
    profile: i64,
) -> Result<Vec<BoundaryCurveRef>, DomainError> {
    let refuse = |_| wire_err(format!("boundaryPatch.profileIndex {profile}"), "0 or more");
    let profile = usize::try_from(profile).map_err(refuse)?;
    let selection = resolve_open_or_closed_profile(doc, sketch.id(), profile, None, false)?;
    let curves = selection
        .outer
        .iter()
        .chain(selection.holes.iter().flatten());
    let edge =
        |curve: &crate::feature::sketch_prism::SketchDirectedCurve| BoundaryCurveRef::SketchCurve {
            sketch: sketch.id(),
            entity: curve.curve,
        };
    Ok(curves.map(edge).collect())
}
