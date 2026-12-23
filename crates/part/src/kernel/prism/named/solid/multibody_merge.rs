// SPDX-License-Identifier: GPL-2.0-only
//! Merge all solid prisms from a multi-profile New Solid extrusion into a single solid body (#4364).
use super::multibody_extrude::{bboxes_overlap, exact_fuse_merges_solids, prism_failure};
use super::*;
use crate::feature::combine::CombineOperation;
use crate::identity::ReferenceEnvelope;
use martensite_tkbrep::{brep::BRepBuilder, topods::Compound};

type LumpCompound = (Shape, PrismResolution, Vec<(Vec<u8>, Shape)>);

impl CertifiedNamedSolidEvaluator<'_> {
    /// Merge all profiles of a multi-profile New Solid extrusion into one solid body:
    /// touching profiles are Boolean-unioned into clean single solids, and any remaining
    /// disjoint lumps are combined into one multi-lump solid body.
    pub(crate) fn merge_prism_outputs_into_single_solid(
        &self,
        feature: FeatureId,
        bodies: Vec<NamedSolid>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if bodies.len() <= 1 {
            let msg = "multi-profile extrude []: expected at least one solid".into();
            return bodies
                .into_iter()
                .next()
                .ok_or_else(|| prism_failure(feature, msg));
        }
        let bboxes = self.collect_output_bboxes(feature, &bodies)?;
        let groups = self.group_touching_outputs(feature, &bodies, &bboxes)?;
        let mut pool: Vec<Option<NamedSolid>> = bodies.into_iter().map(Some).collect();
        let components: Vec<NamedSolid> = groups
            .into_iter()
            .map(|group| self.merge_output_group(feature, &group, &mut pool))
            .collect::<Result<_, _>>()?;
        match <[NamedSolid; 1]>::try_from(components) {
            Ok([single]) => Ok(single),
            Err(lumps) => self.combine_disjoint_lumps(feature, lumps),
        }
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
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let base = take_pool_body(feature, pool, group[0])?;
        if group.len() == 1 {
            return Ok(base);
        }
        let extras: Vec<NamedSolid> = group[1..]
            .iter()
            .map(|&idx| take_pool_body(feature, pool, idx))
            .collect::<Result<_, _>>()?;
        let extra_refs: Vec<&NamedSolid> = extras.iter().collect();
        self.union_group_solids(feature, &base, &extra_refs)
    }

    fn union_group_solids(
        &self,
        feature: FeatureId,
        base: &NamedSolid,
        tools: &[&NamedSolid],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let candidate = base
            .combine_candidate(
                self.history,
                self.document,
                tools,
                None,
                CombineOperation::Join,
            )
            .map_err(|err| prism_failure(feature, format!("multi-profile union: {err:?}")))?;
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(|msg| prism_failure(feature, msg))?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }

    fn combine_disjoint_lumps(
        &self,
        feature: FeatureId,
        lumps: Vec<NamedSolid>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let primary_key = lumps[0]
            .body_reference_key(self.history, self.document)
            .map_err(|msg| prism_failure(feature, msg))?
            .to_vec();
        let (compound, resolution, subentities) = self.collect_lump_compound(feature, &lumps)?;
        let named = BlendNamedTopology::from_lump_entries(
            self.history,
            self.document,
            primary_key,
            compound,
            resolution,
            subentities,
        )
        .map_err(|msg| prism_failure(feature, msg))?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }

    fn collect_lump_compound(
        &self,
        feature: FeatureId,
        lumps: &[NamedSolid],
    ) -> Result<LumpCompound, PartFeatureFailure<EvaluationFailure>> {
        let builder = BRepBuilder::default();
        let mut compound = Compound::default();
        builder.make_compound(&mut compound);
        let mut subentities = Vec::new();
        let mut resolution = None;
        for lump in lumps {
            let tool = lump
                .combine_boolean_tool(self.history, self.document)
                .map_err(|msg| prism_failure(feature, msg))?;
            builder
                .add(&mut compound, &tool.shape)
                .map_err(|err| prism_failure(feature, format!("multi-lump compound: {err}")))?;
            resolution = resolution.or(tool.resolution);
            append_non_body_sources(&mut subentities, tool.sources);
        }
        let resolved = resolution.ok_or_else(|| {
            prism_failure(
                feature,
                "multi-lump extrude: expected certified resolution".into(),
            )
        })?;
        Ok((Shape::from(compound), resolved, subentities))
    }
}

fn append_non_body_sources(target: &mut Vec<(Vec<u8>, Shape)>, sources: Vec<(Vec<u8>, Shape)>) {
    for (key, shape) in sources {
        if ReferenceEnvelope::decode(&key).is_ok_and(|env| env.kind != 4) {
            target.push((key, shape));
        }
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
