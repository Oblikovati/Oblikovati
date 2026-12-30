// SPDX-License-Identifier: GPL-2.0-only
//! Resolve individual feature sources for extrusion and tool patterns.
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
    body_resolution::resolve_body_face, pattern_tool_sources::ToolSlotAccumulator,
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::{PatternFeatureSource, PatternPrismSource},
        sketch_emboss::{EmbossType, ResolvedSketchEmboss, SketchEmbossDefinition},
        sketch_prism::{PrismBoolean, ResolvedSketchPrism, SketchPrismDefinition},
        work_geometry::DatumFaceResolver,
        work_plane::WorkPlaneFaceReference,
    },
    history::{DocumentSnapshot, ResolvedDocumentSketch},
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type EvalFail = PartFeatureFailure<EvaluationFailure>;
pub(super) type ResolvedPatternSources<'a> =
    (BodySlot, Vec<PatternFeatureSource<'a>>, Vec<&'a [u8]>);

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn resolve_pattern_sources<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        source_ids: &[FeatureId],
        solid_mode: bool,
    ) -> Result<ResolvedPatternSources<'a>, EvalFail> {
        let (mut slot, mut sources, mut keys) = (None, Vec::new(), Vec::new());
        for &source in source_ids {
            let authored = snapshot
                .work_geometry
                .get(source)
                .map_err(|c| PartFeatureFailure::Unsupported(c.to_string()))?;
            let mut acc = self.tool_slot_acc(snapshot, backend, &mut slot, &mut keys, solid_mode);
            self.push_pattern_source(&mut acc, source, authored.definition(), &mut sources)?;
        }
        let slot = slot.ok_or_else(missing_source_body_err)?;
        Ok((slot, sources, keys))
    }

    fn push_pattern_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        definition: &'a PartFeatureDefinition,
        sources: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        use PartFeatureDefinition as D;
        match definition {
            D::SketchPrism(prism) => self.push_prism_pattern_source(acc, source, prism, sources),
            D::SketchEmboss(emboss) => {
                self.push_emboss_pattern_source(acc, source, emboss, sources)
            }
            D::Chamfer(chamfer) => self.push_chamfer_pattern_source(acc, source, chamfer, sources),
            D::SketchRevolve(_) | D::SketchSweep(_) | D::Mirror(_) => {
                self.resolve_non_prism_tool_source(acc, source, definition, sources)
            }
            _ => self.push_fallback_solid_source(acc, source, sources),
        }
    }

    fn push_prism_pattern_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        prism: &'a SketchPrismDefinition,
        sources: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        let Some(target) = prism.boolean_target() else {
            return self.push_fallback_solid_or_prism_err(acc, source, sources);
        };
        let (tsrc, tkey) = (target.source(), target.key());
        let slot = self.require_common_slot(acc.backend, acc.slot, source, tsrc, tkey)?;
        let body = &self.bodies[&slot];
        let p = self.resolve_prism_for_pattern_body(acc.snapshot, acc.backend, prism, body)?;
        sources.push(prism_pattern_source(source, p, target.operation()));
        acc.target_keys.push(tkey);
        Ok(())
    }

    fn push_fallback_solid_or_prism_err<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        sources: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        if acc.solid_mode {
            self.require_source_owner(acc.slot, source)?;
            sources.push(PatternFeatureSource::SolidBody { source });
            return Ok(());
        }
        Err(PartFeatureFailure::Unsupported(format!(
            "extrusion pattern source {source:?}: expected a Join or Cut extrusion"
        )))
    }

    fn push_emboss_pattern_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        emboss: &'a SketchEmbossDefinition,
        sources: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        let (body_key, body_source) = emboss.target_body();
        self.require_common_slot(acc.backend, acc.slot, source, body_source, body_key)?;
        let resolved = emboss
            .resolve_for_replay(acc.snapshot, &self.datums)
            .map_err(PartFeatureFailure::EmbossInput)?;
        resolved
            .require_one_profile()
            .map_err(PartFeatureFailure::EmbossInput)?;
        push_emboss_sources(source, &resolved, sources);
        acc.target_keys.push(body_key);
        Ok(())
    }

    fn push_chamfer_pattern_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        chamfer: &'a crate::feature::chamfer::ChamferDefinition,
        sources: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        let (src, key) = (chamfer.body_source(), chamfer.body());
        self.require_common_slot(acc.backend, acc.slot, source, src, key)?;
        let resolved = chamfer
            .resolve(&acc.snapshot.parameters)
            .map_err(PartFeatureFailure::ChamferInput)?;
        super::circular_pattern_target::require_symmetric_chamfer(source, &resolved)?;
        let distance = resolved.distance;
        sources.push(PatternFeatureSource::Chamfer { source, distance });
        acc.target_keys.push(key);
        Ok(())
    }

    fn push_fallback_solid_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        sources: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        if acc.solid_mode {
            self.require_source_owner(acc.slot, source)?;
            sources.push(PatternFeatureSource::SolidBody { source });
            return Ok(());
        }
        Err(PartFeatureFailure::Unsupported(format!(
            "pattern source {source:?}: expected an extrusion, revolve, sweep, mirror, emboss, or chamfer"
        )))
    }

    pub(super) fn resolve_prism_for_pattern_body<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        prism: &'a SketchPrismDefinition,
        body: &NamedSolid,
    ) -> Result<ResolvedSketchPrism<'a>, EvalFail> {
        let resolve_face = |r: &WorkPlaneFaceReference| {
            resolve_body_face(&self.bodies, &self.body_lineage, backend, r)
        };
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &resolve_face,
        };
        prism
            .resolve_with_datums(snapshot, &self.datums, &resolver, |plane, dir| {
                backend.prism_through_all_span(body, plane, dir)
            })
            .map_err(PartFeatureFailure::Inputs)
    }
}

fn missing_source_body_err() -> EvalFail {
    PartFeatureFailure::BodyReference("extrusion pattern: expected a source body".into())
}

fn push_emboss_sources<'a>(
    source: FeatureId,
    r: &ResolvedSketchEmboss<'a>,
    out: &mut Vec<PatternFeatureSource<'a>>,
) {
    let rev = r.direction_reversed;
    let d = r.depth;
    let ops: &[(f64, PrismBoolean)] = match r.emboss_type {
        EmbossType::EmbossFromFace => &[(if rev { -d } else { d }, PrismBoolean::Join)],
        EmbossType::EngraveFromFace => &[(if rev { d } else { -d }, PrismBoolean::Cut)],
        EmbossType::EmbossEngraveFromPlane => &[(d, PrismBoolean::Join), (-d, PrismBoolean::Cut)],
    };
    for &(depth, op) in ops {
        out.push(make_emboss_prism_source(source, r, depth, op));
    }
}

fn make_emboss_prism_source<'a>(
    source: FeatureId,
    resolved: &ResolvedSketchEmboss<'a>,
    signed_depth: f64,
    operation: PrismBoolean,
) -> PatternFeatureSource<'a> {
    let prism = emboss_resolved_prism(resolved, signed_depth);
    PatternFeatureSource::Prism(Box::new(PatternPrismSource {
        source,
        prism,
        operation,
    }))
}

fn emboss_resolved_prism<'a>(
    r: &ResolvedSketchEmboss<'a>,
    signed_depth: f64,
) -> ResolvedSketchPrism<'a> {
    ResolvedSketchPrism {
        sketch: ResolvedDocumentSketch { ..r.sketch },
        sweep_start: r.sketch.plane,
        selection: r.selection,
        additional_outputs: &[],
        displacement: [0.0, 0.0, signed_depth],
        taper_radians: r.taper,
        second_taper_radians: 0.0,
        neutral: None,
        flip_side_to_cut: false,
        surface: false,
        thin_feature: None,
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
    }
}

fn prism_pattern_source<'a>(
    source: FeatureId,
    prism: ResolvedSketchPrism<'a>,
    operation: PrismBoolean,
) -> PatternFeatureSource<'a> {
    PatternFeatureSource::Prism(Box::new(PatternPrismSource {
        source,
        prism,
        operation,
    }))
}
