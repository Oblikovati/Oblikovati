// SPDX-License-Identifier: GPL-2.0-only
//! Multi-body and auto-scoped exact B-Rep prism Booleans (#4356).
use super::{
    blend::{combine::clone_boolean_tool, extrusion_boolean::BooleanTool},
    simplify_evaluation::shape_bounding_box,
    *,
};
use crate::feature::sketch_prism::PrismBoolean;
use martensite_tkbo::{bop_algo::Operation, brep_algo_api::BRepAlgoAPIBooleanOperation};
use martensite_tkbrep::{topexp, toptools::IndexedMapOfShape};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(crate) fn evaluate_multibody_prism_boolean(
        &mut self,
        feature: FeatureId,
        targets: &[&NamedSolid],
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        self.record_evaluation();
        if targets.is_empty() {
            return Err(prism_failure(
                feature,
                format!("extrude {kind} targets []: expected at least one target solid body"),
            ));
        }
        let tools = self.build_prism_boolean_tools(feature, input, kind)?;
        self.apply_prism_tools_to_targets(feature, targets, &tools, kind)
    }

    pub(crate) fn evaluate_auto_prism_boolean(
        &mut self,
        feature: FeatureId,
        candidates: &[&NamedSolid],
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
    ) -> Result<(Vec<usize>, Vec<NamedSolid>), PartFeatureFailure<EvaluationFailure>> {
        self.record_evaluation();
        if candidates.is_empty() {
            return Err(prism_failure(
                feature,
                format!(
                    "extrude {kind} auto-scope: found 0 solid bodies; expected at least one active solid body"
                ),
            ));
        }
        let tools = self.build_prism_boolean_tools(feature, input, kind)?;
        let matched = self.select_intersected_candidates(feature, candidates, &tools, kind)?;
        let selected: Vec<&NamedSolid> = matched.iter().map(|&i| candidates[i]).collect();
        let results = self.apply_prism_tools_to_targets(feature, &selected, &tools, kind)?;
        Ok((matched, results))
    }

    fn build_prism_boolean_tools(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
    ) -> Result<Vec<BooleanTool>, PartFeatureFailure<EvaluationFailure>> {
        if input.symmetric && input.taper_radians != 0.0 {
            return self
                .build_symmetric_tapered_tool(feature, input)
                .map(|tool| vec![tool]);
        }
        let policy = self.resolution.ok_or_else(|| {
            PartFeatureFailure::Unsupported(format!(
                "extrude {kind}: expected certified prism replay"
            ))
        })?;
        let snapshots = self.build_prism_snapshots(feature, policy, input)?;
        snapshots
            .iter()
            .map(|snap| snap.boolean_tool(self.history, self.document))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|msg| prism_failure(feature, msg))
    }

    fn build_symmetric_tapered_tool(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<BooleanTool, PartFeatureFailure<EvaluationFailure>> {
        let solid = self
            .evaluate_symmetric_tapered_prism(feature, input)
            .map_err(PartFeatureFailure::Kernel)?;
        solid
            .combine_boolean_tool(self.history, self.document)
            .map_err(|msg| prism_failure(feature, msg))
    }

    fn build_prism_snapshots(
        &mut self,
        feature: FeatureId,
        policy: PrismResolutionPolicy,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<Vec<NamedPrismSnapshot>, PartFeatureFailure<EvaluationFailure>> {
        if !input.additional_outputs.is_empty() {
            return self
                .evaluate_certified_prism_outputs(feature, policy, input)
                .map_err(PartFeatureFailure::Kernel);
        }
        self.evaluate_certified_prism(feature, policy, input)
            .map(|snap| vec![snap])
            .map_err(PartFeatureFailure::Kernel)
    }

    fn select_intersected_candidates(
        &self,
        feature: FeatureId,
        candidates: &[&NamedSolid],
        tools: &[BooleanTool],
        kind: PrismBoolean,
    ) -> Result<Vec<usize>, PartFeatureFailure<EvaluationFailure>> {
        let tool_bbox = combined_tool_bbox(tools).map_err(|msg| prism_failure(feature, msg))?;
        let mut matched = Vec::new();
        for (idx, body) in candidates.iter().enumerate() {
            if self.candidate_matches_prism_scope(feature, body, tool_bbox, tools, kind)? {
                matched.push(idx);
            }
        }
        if matched.is_empty() {
            return Err(prism_failure(
                feature,
                format!(
                    "extrude {kind} auto-scope: profile affects 0 of {} active solid bodies; expected profile to intersect or touch at least one solid body",
                    candidates.len()
                ),
            ));
        }
        Ok(matched)
    }

    fn candidate_matches_prism_scope(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tool_bbox: [f64; 6],
        tools: &[BooleanTool],
        kind: PrismBoolean,
    ) -> Result<bool, PartFeatureFailure<EvaluationFailure>> {
        let body_bbox = body
            .bounding_box(self.history, self.document)
            .map_err(|msg| prism_failure(feature, msg))?;
        if !bboxes_overlap(body_bbox, tool_bbox, crate::tolerances::PLANARITY_SEW_TOL) {
            return Ok(false);
        }
        let body_shape = body
            .native_shape(self.history, self.document)
            .map_err(|msg| prism_failure(feature, msg))?;
        match kind {
            PrismBoolean::Cut | PrismBoolean::Intersect => {
                any_tool_overlaps_solid(body_shape, tools)
                    .map_err(|msg| prism_failure(feature, msg))
            }
            PrismBoolean::Join => {
                any_tool_touches_solid(body_shape, tools).map_err(|msg| prism_failure(feature, msg))
            }
        }
    }

    fn apply_prism_tools_to_targets(
        &self,
        feature: FeatureId,
        targets: &[&NamedSolid],
        tools: &[BooleanTool],
        kind: PrismBoolean,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        if kind == PrismBoolean::Join {
            let joined = self.apply_multibody_join(feature, targets, tools)?;
            return Ok(vec![joined]);
        }
        targets
            .iter()
            .map(|body| self.apply_single_body_boolean(feature, body, tools, kind))
            .collect()
    }

    fn apply_multibody_join(
        &self,
        feature: FeatureId,
        targets: &[&NamedSolid],
        tools: &[BooleanTool],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let mut combined_tools =
            clone_tools(tools, "extrude Join tool").map_err(|msg| prism_failure(feature, msg))?;
        for secondary in &targets[1..] {
            let secondary_tool = secondary
                .combine_boolean_tool(self.history, self.document)
                .map_err(|msg| prism_failure(feature, msg))?;
            combined_tools.push(secondary_tool);
        }
        self.execute_prism_boolean_tools(feature, targets[0], combined_tools, PrismBoolean::Join)
    }

    fn apply_single_body_boolean(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tools: &[BooleanTool],
        kind: PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let cloned = clone_tools(tools, &format!("extrude {kind} tool"))
            .map_err(|msg| prism_failure(feature, msg))?;
        self.execute_prism_boolean_tools(feature, body, cloned, kind)
    }

    fn execute_prism_boolean_tools(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tools: Vec<BooleanTool>,
        kind: PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let candidate = body
            .extrusion_boolean_tools(self.history, self.document, tools, kind)
            .map_err(|msg| prism_failure(feature, msg))?;
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(|msg| prism_failure(feature, msg))?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }
}

pub(super) fn prism_failure(
    feature: FeatureId,
    message: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}

fn clone_tools(tools: &[BooleanTool], label: &str) -> Result<Vec<BooleanTool>, String> {
    tools
        .iter()
        .map(|tool| clone_boolean_tool(tool, label))
        .collect()
}

fn combined_tool_bbox(tools: &[BooleanTool]) -> Result<[f64; 6], String> {
    let mut iter = tools.iter();
    let first = iter
        .next()
        .ok_or_else(|| "extrude tools []: expected at least one tool solid".to_owned())?;
    let mut acc = shape_bounding_box(&first.shape)?;
    for tool in iter {
        let next = shape_bounding_box(&tool.shape)?;
        acc = merge_bboxes(acc, next);
    }
    Ok(acc)
}

fn merge_bboxes(a: [f64; 6], b: [f64; 6]) -> [f64; 6] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].min(b[2]),
        a[3].max(b[3]),
        a[4].max(b[4]),
        a[5].max(b[5]),
    ]
}

pub(super) fn bboxes_overlap(a: [f64; 6], b: [f64; 6], tol: f64) -> bool {
    a[3] + tol >= b[0]
        && b[3] + tol >= a[0]
        && a[4] + tol >= b[1]
        && b[4] + tol >= a[1]
        && a[5] + tol >= b[2]
        && b[5] + tol >= a[2]
}

fn any_tool_overlaps_solid(body: &Shape, tools: &[BooleanTool]) -> Result<bool, String> {
    for tool in tools {
        if exact_common_has_volume(body, &tool.shape)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn any_tool_touches_solid(body: &Shape, tools: &[BooleanTool]) -> Result<bool, String> {
    for tool in tools {
        if exact_fuse_merges_solids(body, &tool.shape)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn exact_common_has_volume(body: &Shape, tool: &Shape) -> Result<bool, String> {
    let Some(shape) = run_exact_probe_boolean(body, tool, Operation::Common)? else {
        return Ok(false);
    };
    if solid_count(&shape)? == 0 {
        return Ok(false);
    }
    let props = crate::kernel::checked_shape::analytic_properties(&shape, "extrude scope common")
        .map_err(|err| err.to_string())?;
    Ok(props.volume > 0.0)
}

pub(super) fn exact_fuse_merges_solids(body: &Shape, tool: &Shape) -> Result<bool, String> {
    let Some(shape) = run_exact_probe_boolean(body, tool, Operation::Fuse)? else {
        return Ok(false);
    };
    Ok(solid_count(&shape)? < solid_count(body)? + solid_count(tool)?)
}

fn run_exact_probe_boolean(
    body: &Shape,
    tool: &Shape,
    op: Operation,
) -> Result<Option<Shape>, String> {
    let mut boolean = BRepAlgoAPIBooleanOperation::new();
    let mut args = List::default();
    args.append(body.clone());
    let mut tools = List::default();
    tools.append(tool.clone());
    boolean.set_arguments(&args);
    boolean.set_tools(&tools);
    boolean.set_run_parallel(crate::kernel::checked_shape::kernel_parallel_enabled());
    boolean.set_operation(op);
    boolean.build().map_err(|err| err.to_string())?;
    if !boolean.is_done() || boolean.has_errors() {
        return Ok(None);
    }
    Ok(Some(boolean.shape().clone()))
}

fn solid_count(shape: &Shape) -> Result<usize, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, ShapeEnum::Solid, &mut map)
        .map_err(|err| format!("map solids: {err}"))?;
    Ok(map.extent())
}
