// SPDX-License-Identifier: GPL-2.0-only
//! Recursive mirror-source resolution for feature patterns (#4367).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
    pattern_tool_sources::ToolSlotAccumulator,
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::PatternToolSource,
        mirror::{MirrorDefinition, MirrorMode},
        move_body::ResolvedBodyMotion,
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid},
};
use std::collections::BTreeSet;

const MAX_MIRROR_RECURSION_DEPTH: usize = 16;
type EvalFail = PartFeatureFailure<EvaluationFailure>;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn collect_mirror_tools<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        mirror_id: FeatureId,
        mirror: &'a MirrorDefinition,
        depth: usize,
        visited: &mut BTreeSet<FeatureId>,
    ) -> Result<Vec<PatternToolSource<'a>>, EvalFail> {
        check_mirror_recursion(mirror_id, depth, visited)?;
        let plane = self.resolve_mirror_plane(mirror)?;
        let refl = ResolvedBodyMotion::Reflection {
            origin: plane.origin,
            normal: plane.normal,
        };
        let collected =
            self.collect_mirror_children(acc, &mirror.recipe().sources, depth, visited, refl)?;
        visited.remove(&mirror_id);
        self.verify_mirror_lineage(acc.slot, mirror_id)?;
        Ok(collected)
    }

    fn collect_mirror_children<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        sources: &[FeatureId],
        depth: usize,
        visited: &mut BTreeSet<FeatureId>,
        refl: ResolvedBodyMotion,
    ) -> Result<Vec<PatternToolSource<'a>>, EvalFail> {
        let mut collected = Vec::new();
        for &child in sources {
            for mut tool in self.resolve_mirror_child_tools(acc, child, depth + 1, visited)? {
                tool.pre_motions.push(refl);
                collected.push(tool);
            }
        }
        Ok(collected)
    }

    fn resolve_mirror_child_tools<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        child: FeatureId,
        depth: usize,
        visited: &mut BTreeSet<FeatureId>,
    ) -> Result<Vec<PatternToolSource<'a>>, EvalFail> {
        let authored = acc
            .snapshot
            .work_geometry
            .get(child)
            .map_err(unsupported_str)?;
        self.dispatch_mirror_child_def(acc, child, authored.definition(), depth, visited)
    }

    fn dispatch_mirror_child_def<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        child: FeatureId,
        def: &'a PartFeatureDefinition,
        depth: usize,
        visited: &mut BTreeSet<FeatureId>,
    ) -> Result<Vec<PatternToolSource<'a>>, EvalFail> {
        use PartFeatureDefinition as D;
        match def {
            D::SketchPrism(p) => self.resolve_prism_as_tool(acc, child, p).map(|t| vec![t]),
            D::SketchRevolve(r) => self.resolve_revolve_as_tool(acc, child, r).map(|t| vec![t]),
            D::SketchSweep(s) => self.resolve_sweep_as_tool(acc, child, s).map(|t| vec![t]),
            D::Mirror(n) if n.mode() == MirrorMode::Features => {
                self.collect_mirror_tools(acc, child, n, depth, visited)
            }
            other => Err(unsupported_mirror_child_err(child, other.kind())),
        }
    }

    fn verify_mirror_lineage(
        &self,
        slot: &Option<BodySlot>,
        mirror_id: FeatureId,
    ) -> Result<(), EvalFail> {
        let current = slot
            .ok_or_else(|| mirror_body_ref_err(mirror_id, "expected at least one source body"))?;
        if !self
            .body_lineage
            .candidates(mirror_id)
            .any(|id| id == current)
        {
            return Err(mirror_body_ref_err(
                mirror_id,
                "expected a healthy mirror on the common current body",
            ));
        }
        Ok(())
    }
}

fn mirror_body_ref_err(mirror_id: FeatureId, msg: &str) -> EvalFail {
    PartFeatureFailure::BodyReference(format!("mirror source {mirror_id:?}: {msg}"))
}

fn unsupported_str(cause: impl std::fmt::Display) -> EvalFail {
    PartFeatureFailure::Unsupported(cause.to_string())
}

fn unsupported_mirror_child_err(child: FeatureId, kind: &str) -> EvalFail {
    PartFeatureFailure::Unsupported(format!(
        "mirror child source {child:?} ({kind}): expected an extrusion, revolve, sweep, or feature mirror"
    ))
}

fn check_mirror_recursion(
    mirror_id: FeatureId,
    depth: usize,
    visited: &mut BTreeSet<FeatureId>,
) -> Result<(), EvalFail> {
    if depth >= MAX_MIRROR_RECURSION_DEPTH {
        return Err(PartFeatureFailure::Unsupported(format!(
            "mirror source {mirror_id:?}: recursion depth {depth} exceeds limit {MAX_MIRROR_RECURSION_DEPTH}"
        )));
    }
    if !visited.insert(mirror_id) {
        return Err(PartFeatureFailure::Unsupported(format!(
            "mirror source {mirror_id:?}: cyclic mirror feature reference"
        )));
    }
    Ok(())
}

/// Find the target body `(source_feature, key)` for a Features-mode mirror recursively (#4367).
pub(super) fn mirror_target_body_ref(
    snapshot: &DocumentSnapshot,
    mirror_id: FeatureId,
    mirror: &MirrorDefinition,
    depth: usize,
) -> Result<(FeatureId, Vec<u8>), EvalFail> {
    if depth >= MAX_MIRROR_RECURSION_DEPTH {
        return Err(PartFeatureFailure::Unsupported(format!(
            "mirror source {mirror_id:?}: recursion depth {depth} exceeds limit {MAX_MIRROR_RECURSION_DEPTH}"
        )));
    }
    let first = *mirror.recipe().sources.first().ok_or_else(|| {
        PartFeatureFailure::Unsupported(format!("mirror source {mirror_id:?}: expected sources"))
    })?;
    let authored = snapshot.work_geometry.get(first).map_err(unsupported_str)?;
    target_body_ref_for_def(snapshot, first, authored.definition(), depth + 1)
}

fn target_body_ref_for_def(
    snapshot: &DocumentSnapshot,
    source_id: FeatureId,
    definition: &PartFeatureDefinition,
    depth: usize,
) -> Result<(FeatureId, Vec<u8>), EvalFail> {
    if let Some(res) = sketch_target_body_ref(source_id, definition) {
        return res;
    }
    match definition {
        PartFeatureDefinition::Mirror(m) if m.mode() == MirrorMode::Features => {
            mirror_target_body_ref(snapshot, source_id, m, depth)
        }
        other => Err(PartFeatureFailure::Unsupported(format!(
            "mirror source {source_id:?} ({}): expected a boolean extrusion, revolve, sweep, or mirror",
            other.kind()
        ))),
    }
}

fn sketch_target_body_ref(
    id: FeatureId,
    definition: &PartFeatureDefinition,
) -> Option<Result<(FeatureId, Vec<u8>), EvalFail>> {
    use PartFeatureDefinition as D;
    let (target, kind) = match definition {
        D::SketchPrism(p) => (
            p.boolean_target().map(|t| (t.source(), t.key())),
            "extrusion",
        ),
        D::SketchRevolve(r) => (r.boolean_target().map(|(_, k, s)| (s, k)), "revolve"),
        D::SketchSweep(s) => (s.boolean_target().map(|(_, k, src)| (src, k)), "sweep"),
        _ => return None,
    };
    Some(target.map(|(s, k)| (s, k.to_vec())).ok_or_else(|| {
        PartFeatureFailure::Unsupported(format!("mirror source {id:?}: expected a boolean {kind}"))
    }))
}
