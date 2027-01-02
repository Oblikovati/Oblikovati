// SPDX-License-Identifier: GPL-2.0-only
//! Resolve the source of a circular pattern that has no tool body (#3918, #4425).
use super::{PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure};
use crate::{
    feature::{
        FeatureId,
        chamfer::ChamferDefinition,
        chamfer_options::{ChamferMode, ResolvedChamfer},
        circular_pattern::ResolvedCircularPatternFeatureKind as Target,
        fillet::FilletDefinition,
        fillet_options::ResolvedFillet,
    },
    history::DocumentSnapshot,
};

type Failure = PartFeatureFailure<crate::kernel::EvaluationFailure>;
type CircularTarget<'a> = (&'a [u8], FeatureId, Target<'a>);

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    /// Give the body key, the feature that made the body, and the inputs of the source.
    pub(super) fn resolve_circular_target<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        source: FeatureId,
        definition: &'a PartFeatureDefinition,
    ) -> Result<CircularTarget<'a>, Failure> {
        match definition {
            PartFeatureDefinition::SketchEmboss(emboss) => {
                emboss_target(snapshot, &self.datums, source, emboss)
            }
            PartFeatureDefinition::Fillet(fillet) => fillet_target(snapshot, source, fillet),
            PartFeatureDefinition::Chamfer(chamfer) => chamfer_target(snapshot, source, chamfer),
            other => Err(PartFeatureFailure::Unsupported(format!(
                "circular pattern source {source:?} ({}): expected an extrusion, revolve, sweep, feature mirror, emboss, fillet, or chamfer",
                other.kind()
            ))),
        }
    }
}

fn emboss_target<'a>(
    snapshot: &'a DocumentSnapshot,
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    source: FeatureId,
    emboss: &'a crate::feature::sketch_emboss::SketchEmbossDefinition,
) -> Result<CircularTarget<'a>, Failure> {
    let (key, body_source) = emboss.target_body();
    let emboss = emboss
        .resolve_for_replay(snapshot, datums)
        .map_err(PartFeatureFailure::EmbossInput)?;
    Ok((key, body_source, Target::Emboss { source, emboss }))
}

fn fillet_target<'a>(
    snapshot: &DocumentSnapshot,
    source: FeatureId,
    definition: &'a FilletDefinition,
) -> Result<CircularTarget<'a>, Failure> {
    let fillet = definition
        .resolve(&snapshot.parameters)
        .map_err(PartFeatureFailure::FilletInput)?;
    require_one_radius(source, &fillet)?;
    let edges = definition.edges().len();
    let target = Target::Fillet {
        source,
        fillet,
        edges,
    };
    Ok((definition.body(), definition.body_source(), target))
}

fn chamfer_target<'a>(
    snapshot: &DocumentSnapshot,
    source: FeatureId,
    definition: &'a ChamferDefinition,
) -> Result<CircularTarget<'a>, Failure> {
    let chamfer = definition
        .resolve(&snapshot.parameters)
        .map_err(PartFeatureFailure::ChamferInput)?;
    require_symmetric_chamfer(source, &chamfer)?;
    let edges = definition.edges().len();
    let target = Target::Chamfer {
        source,
        chamfer,
        edges,
    };
    Ok((definition.body(), definition.body_source(), target))
}

/// Edge sets, stations, and setbacks name edges of the seed, which the other places do not have.
fn require_one_radius(source: FeatureId, fillet: &ResolvedFillet) -> Result<(), Failure> {
    let has_one = fillet.edge_sets.is_empty()
        && fillet.variable_points.is_empty()
        && fillet.corner_setback.is_none();
    if has_one {
        return Ok(());
    }
    Err(PartFeatureFailure::Unsupported(format!(
        "pattern source {source:?} (fillet, {:?}): expected one constant radius",
        fillet.mode
    )))
}

/// Only equal distances give the same bevel for each order of the two faces at an edge.
pub(super) fn require_symmetric_chamfer(
    source: FeatureId,
    chamfer: &ResolvedChamfer,
) -> Result<(), Failure> {
    if chamfer.mode == ChamferMode::EqualDistance && chamfer.partial.is_none() {
        return Ok(());
    }
    Err(PartFeatureFailure::Unsupported(format!(
        "pattern source {source:?} (chamfer, {:?}): expected EqualDistance on the full edge",
        chamfer.mode
    )))
}
