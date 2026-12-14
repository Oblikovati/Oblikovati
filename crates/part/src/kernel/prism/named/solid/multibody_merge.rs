// SPDX-License-Identifier: GPL-2.0-only
//! Merge touching solid prisms from a multi-profile New Solid extrusion (#4364).
use super::multibody_extrude::{bboxes_overlap, exact_fuse_merges_solids, prism_failure};
use super::*;
use crate::feature::combine::CombineOperation;

impl CertifiedNamedSolidEvaluator<'_> {
    /// Merge connected components of touching solids into single bodies while keeping disjoint
    /// components separate. Each returned entry carries the lowest input index of its component.
    pub(crate) fn merge_touching_prism_outputs(
        &self,
        feature: FeatureId,
        bodies: Vec<NamedSolid>,
    ) -> Result<Vec<(usize, NamedSolid)>, PartFeatureFailure<EvaluationFailure>> {
        if bodies.len() <= 1 {
            return Ok(bodies.into_iter().enumerate().collect());
        }
        let bboxes = self.collect_output_bboxes(feature, &bodies)?;
        let groups = self.group_touching_outputs(feature, &bodies, &bboxes)?;
        let mut pool: Vec<Option<NamedSolid>> = bodies.into_iter().map(Some).collect();
        groups
            .into_iter()
            .map(|group| self.merge_output_group(feature, &group, &mut pool))
            .collect()
    }

    fn collect_output_bboxes(
        &self,
        feature: FeatureId,
        bodies: &[NamedSolid],
    ) -> Result<Vec<[f64; 6]>, PartFeatureFailure<EvaluationFailure>> {
        bodies
            .iter()
            .map(|body| {
                body.bounding_box(self.history, self.document)
                    .map_err(|msg| prism_failure(feature, msg))
            })
            .collect()
    }

    fn group_touching_outputs(
        &self,
        feature: FeatureId,
        bodies: &[NamedSolid],
        bboxes: &[[f64; 6]],
    ) -> Result<Vec<Vec<usize>>, PartFeatureFailure<EvaluationFailure>> {
        let mut visited = vec![false; bodies.len()];
        let mut groups = Vec::new();
        for start in 0..bodies.len() {
            if visited[start] {
                continue;
            }
            let mut group =
                self.collect_touching_component(feature, start, bodies, bboxes, &mut visited)?;
            group.sort_unstable();
            groups.push(group);
        }
        Ok(groups)
    }

    fn collect_touching_component(
        &self,
        feature: FeatureId,
        start: usize,
        bodies: &[NamedSolid],
        bboxes: &[[f64; 6]],
        visited: &mut [bool],
    ) -> Result<Vec<usize>, PartFeatureFailure<EvaluationFailure>> {
        let mut queue = vec![start];
        let mut component = Vec::new();
        visited[start] = true;
        while let Some(cur) = queue.pop() {
            component.push(cur);
            self.enqueue_touching_neighbors(feature, cur, bodies, bboxes, visited, &mut queue)?;
        }
        Ok(component)
    }

    fn enqueue_touching_neighbors(
        &self,
        feature: FeatureId,
        cur: usize,
        bodies: &[NamedSolid],
        bboxes: &[[f64; 6]],
        visited: &mut [bool],
        queue: &mut Vec<usize>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        for next in 0..bodies.len() {
            if visited[next] {
                continue;
            }
            if self.outputs_touch(
                feature,
                &bodies[cur],
                &bodies[next],
                bboxes[cur],
                bboxes[next],
            )? {
                visited[next] = true;
                queue.push(next);
            }
        }
        Ok(())
    }

    fn outputs_touch(
        &self,
        feature: FeatureId,
        first: &NamedSolid,
        second: &NamedSolid,
        first_bbox: [f64; 6],
        second_bbox: [f64; 6],
    ) -> Result<bool, PartFeatureFailure<EvaluationFailure>> {
        if !bboxes_overlap(
            first_bbox,
            second_bbox,
            crate::tolerances::PLANARITY_SEW_TOL,
        ) {
            return Ok(false);
        }
        let shape_a = first
            .native_shape(self.history, self.document)
            .map_err(|msg| prism_failure(feature, msg))?;
        let shape_b = second
            .native_shape(self.history, self.document)
            .map_err(|msg| prism_failure(feature, msg))?;
        exact_fuse_merges_solids(shape_a, shape_b).map_err(|msg| prism_failure(feature, msg))
    }

    fn merge_output_group(
        &self,
        feature: FeatureId,
        group: &[usize],
        pool: &mut [Option<NamedSolid>],
    ) -> Result<(usize, NamedSolid), PartFeatureFailure<EvaluationFailure>> {
        let base_idx = group[0];
        let base = take_pool_body(feature, pool, base_idx)?;
        if group.len() == 1 {
            return Ok((base_idx, base));
        }
        let extras: Vec<NamedSolid> = group[1..]
            .iter()
            .map(|&idx| take_pool_body(feature, pool, idx))
            .collect::<Result<_, _>>()?;
        let extra_refs: Vec<&NamedSolid> = extras.iter().collect();
        let merged = self.union_group_solids(feature, &base, &extra_refs)?;
        Ok((base_idx, merged))
    }

    fn union_group_solids(
        &self,
        feature: FeatureId,
        base: &NamedSolid,
        tools: &[&NamedSolid],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let candidate = base
            .combine_candidate(self.history, self.document, tools, CombineOperation::Join)
            .map_err(|err| prism_failure(feature, format!("multi-profile union: {err:?}")))?;
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(|msg| prism_failure(feature, msg))?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }
}

fn take_pool_body(
    feature: FeatureId,
    pool: &mut [Option<NamedSolid>],
    index: usize,
) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
    pool[index]
        .take()
        .ok_or_else(|| prism_failure(feature, format!("merge group index {index}: missing body")))
}
