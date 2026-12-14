// SPDX-License-Identifier: GPL-2.0-only
//! Validate detached solid Booleans and carry input lineage into the result.
use super::*;
use crate::feature::sketch_prism::PrismBoolean;
use martensite_tkbo::{bop_algo::Operation, brep_algo_api::BRepAlgoAPIBooleanOperation};
use martensite_tkbrep::{topexp, toptools::IndexedMapOfShape};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;

pub(crate) struct BooleanTool {
    pub shape: Shape,
    pub sources: Vec<(Vec<u8>, Shape)>,
    pub resolution: Option<PrismResolution>,
}

#[derive(Debug)]
pub(crate) enum BooleanFailure {
    Refused(String),
    UnchangedCut { faces: usize, message: String },
}

impl From<String> for BooleanFailure {
    fn from(message: String) -> Self {
        Self::Refused(message)
    }
}

impl std::fmt::Display for BooleanFailure {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(message) | Self::UnchangedCut { message, .. } => {
                output.write_str(message)
            }
        }
    }
}

pub(super) struct BooleanCandidateSpec<'a> {
    pub input: BlendInputTopology<'a>,
    pub history: &'a DocumentEditHistory,
    pub document: DocumentGuid,
    pub tools: Vec<BooleanTool>,
    pub kind: PrismBoolean,
    pub operation: &'a str,
    pub cached_before: Option<&'a crate::kernel::ReleaseProbeProperties>,
    pub cached_face_volumes: Option<&'a incremental_check::FaceVolumeCache>,
    pub allow_split: bool,
}

struct CheckedBooleanInput<'a> {
    target: &'a Shape,
    target_snapshot: &'a incremental_check::TargetTopologySnapshot,
    boolean: &'a BRepAlgoAPIBooleanOperation,
    resolution: Option<PrismResolution>,
    tools: &'a [BooleanTool],
    kind: PrismBoolean,
    operation: &'a str,
    cached_before: Option<&'a crate::kernel::ReleaseProbeProperties>,
    remapped_face_volumes: Option<&'a incremental_check::FaceVolumeCache>,
    allow_split: bool,
}

#[derive(Debug)]
struct CheckedBooleanOutput {
    shape: Shape,
    achieved_tolerance: PrismAchievedTolerance,
    after: crate::kernel::ReleaseProbeProperties,
    next_face_volumes: std::sync::Arc<incremental_check::FaceVolumeCache>,
}

pub(super) fn build_boolean_candidate(
    input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    tools: Vec<BooleanTool>,
    kind: PrismBoolean,
    operation: &str,
) -> Result<BlendCandidate, BooleanFailure> {
    build_boolean_candidate_with_properties(BooleanCandidateSpec {
        input,
        history,
        document,
        tools,
        kind,
        operation,
        cached_before: None,
        cached_face_volumes: None,
        allow_split: false,
    })
    .map(|(candidate, _)| candidate)
}

struct PreparedBooleanTarget {
    copied: Vec<(Vec<u8>, Shape)>,
    remapped: Option<incremental_check::FaceVolumeCache>,
    target: Shape,
    snapshot: incremental_check::TargetTopologySnapshot,
}

pub(super) fn build_boolean_candidate_with_properties(
    mut spec: BooleanCandidateSpec<'_>,
) -> Result<(BlendCandidate, crate::kernel::ReleaseProbeProperties), BooleanFailure> {
    let prep = prepare_boolean_target(&mut spec)?;
    let (boolean, checked) = run_checked_boolean(&spec, &prep)?;
    let records = collect_boolean_history(&boolean, prep.copied, spec.tools)?;
    let after = checked.after.clone();
    let scope = spec.history.evaluation_scope();
    let ctx = (spec.document, scope, spec.allow_split);
    let candidate = assemble_boolean_candidate(spec.input, ctx, (checked, records));
    Ok((candidate, after))
}

fn prepare_boolean_target(
    spec: &mut BooleanCandidateSpec<'_>,
) -> Result<PreparedBooleanTarget, BooleanFailure> {
    let label = format!("{} input", spec.operation);
    let mut copier = crate::kernel::checked_shape::copy_shape(spec.input.body, &label)
        .map_err(|e| e.to_string())?;
    let source = std::mem::take(&mut spec.input.source);
    let copied = copy_named_sources(&mut copier, source)?;
    let remapped = spec
        .cached_face_volumes
        .map(|c| c.remap_through_copy(&mut copier));
    let target = copier.shape().map_err(|e| e.to_string())?.clone();
    let snapshot = incremental_check::TargetTopologySnapshot::capture(&target, &label)?;
    Ok(PreparedBooleanTarget {
        copied,
        remapped,
        target,
        snapshot,
    })
}

fn run_checked_boolean(
    spec: &BooleanCandidateSpec<'_>,
    prep: &PreparedBooleanTarget,
) -> Result<(BRepAlgoAPIBooleanOperation, CheckedBooleanOutput), BooleanFailure> {
    let op = spec.operation;
    let boolean = performed_boolean(&prep.target, &spec.tools, spec.kind)
        .map_err(|e| format!("{op}: expected completed Boolean operation: {e}"))?;
    let checked = checked_boolean(CheckedBooleanInput {
        target: &prep.target,
        target_snapshot: &prep.snapshot,
        boolean: &boolean,
        resolution: spec.input.resolution,
        tools: &spec.tools,
        kind: spec.kind,
        operation: op,
        cached_before: spec.cached_before,
        remapped_face_volumes: prep.remapped.as_ref(),
        allow_split: spec.allow_split,
    })?;
    Ok((boolean, checked))
}

fn collect_boolean_history(
    boolean: &BRepAlgoAPIBooleanOperation,
    copied: Vec<(Vec<u8>, Shape)>,
    tools: Vec<BooleanTool>,
) -> Result<Vec<BlendHistoryRecord>, BooleanFailure> {
    let mut records = boolean_history(boolean, copied, false)?;
    for tool in tools {
        records.extend(boolean_history(boolean, tool.sources, true)?);
    }
    Ok(records)
}

fn assemble_boolean_candidate(
    input: BlendInputTopology<'_>,
    ctx: (DocumentGuid, crate::history::EvaluationScope, bool),
    (checked, history): (CheckedBooleanOutput, Vec<BlendHistoryRecord>),
) -> BlendCandidate {
    BlendCandidate {
        resolution: input.resolution,
        achieved_tolerance: Some(checked.achieved_tolerance),
        shape: checked.shape,
        history,
        source_bodies: input.source_bodies,
        body_parent: input.body_parent,
        primary_body: input.primary_body,
        inherited_deleted: input.inherited_deleted,
        inherited_splits: input.inherited_splits,
        document: ctx.0,
        scope: ctx.1,
        cached_properties: Some(cached_props(checked.after, checked.next_face_volumes)),
        allow_split: ctx.2,
    }
}

fn cached_props(
    properties: crate::kernel::ReleaseProbeProperties,
    face_volumes: std::sync::Arc<incremental_check::FaceVolumeCache>,
) -> incremental_check::CachedBooleanProperties {
    incremental_check::CachedBooleanProperties {
        properties,
        face_volumes: Some(face_volumes),
    }
}

fn performed_boolean(
    target: &Shape,
    tool_shapes: &[BooleanTool],
    kind: PrismBoolean,
) -> Result<BRepAlgoAPIBooleanOperation, martensite_tkernel::standard::Failure> {
    let mut boolean = BRepAlgoAPIBooleanOperation::new();
    let mut arguments = List::default();
    arguments.append(target.clone());
    let mut tools = List::default();
    for tool in tool_shapes {
        tools.append(tool.shape.clone());
    }
    boolean.set_arguments(&arguments);
    boolean.set_tools(&tools);
    boolean.set_run_parallel(crate::kernel::checked_shape::kernel_parallel_enabled());
    boolean.set_operation(match kind {
        PrismBoolean::Cut => Operation::Cut,
        PrismBoolean::Join => Operation::Fuse,
        PrismBoolean::Intersect => Operation::Common,
    });
    boolean.build()?;
    Ok(boolean)
}

fn checked_boolean(input: CheckedBooleanInput<'_>) -> Result<CheckedBooleanOutput, BooleanFailure> {
    let (shape, label, achieved_tolerance) = validate_boolean_solid(&input)?;
    let before = resolve_before_properties(input.target, input.cached_before, input.operation)?;
    let (after, next_face_volumes) = incremental_check::incremental_analytic_properties(
        &shape,
        input.remapped_face_volumes,
        &label,
    )?;
    let vols = (before.volume, after.volume);
    verify_boolean_volume_change(input.target, vols, input.kind, input.operation)?;
    Ok(CheckedBooleanOutput {
        shape,
        achieved_tolerance,
        after,
        next_face_volumes,
    })
}

fn validate_boolean_solid(
    input: &CheckedBooleanInput<'_>,
) -> Result<(Shape, String, PrismAchievedTolerance), BooleanFailure> {
    require_boolean_completed(input.boolean, input.operation)?;
    let shape = extract_boolean_solid(
        input.target,
        input.boolean.shape(),
        input.allow_split,
        input.operation,
    )?;
    let label = format!("{} result", input.operation);
    incremental_check::validate_boolean_geometry(input.target_snapshot, &shape, &label)?;
    validate_result_faces(input.target, &shape, input.operation)?;
    let achieved_tolerance = check_boolean_tolerances(input, &shape)?;
    Ok((shape, label, achieved_tolerance))
}

fn require_boolean_completed(
    boolean: &BRepAlgoAPIBooleanOperation,
    operation: &str,
) -> Result<(), BooleanFailure> {
    if boolean.is_done() && !boolean.has_errors() && !boolean.has_warnings() {
        return Ok(());
    }
    Err(format!(
        "{operation}: expected a completed Boolean without errors or warnings (done={}, errors={}, warnings={})",
        boolean.is_done(),
        boolean.has_errors(),
        boolean.has_warnings()
    )
    .into())
}

fn check_boolean_tolerances(
    input: &CheckedBooleanInput<'_>,
    result: &Shape,
) -> Result<PrismAchievedTolerance, String> {
    if !input.tools.iter().any(|tool| tool.resolution.is_some()) {
        return tolerances::check(input.target, result, input.resolution, input.operation);
    }
    let resolved_tools = input
        .tools
        .iter()
        .filter_map(|tool| Some((&tool.shape, tool.resolution?)));
    tolerances::check_boolean(
        input.target,
        input.target_snapshot,
        resolved_tools,
        result,
        input.resolution,
        input.operation,
    )
}

fn resolve_before_properties(
    target: &Shape,
    cached_before: Option<&crate::kernel::ReleaseProbeProperties>,
    operation: &str,
) -> Result<crate::kernel::ReleaseProbeProperties, BooleanFailure> {
    if let Some(properties) = cached_before {
        return Ok(properties.clone());
    }
    crate::kernel::checked_shape::analytic_properties(target, &format!("{operation} input"))
        .map_err(|error| error.to_string().into())
}

fn verify_boolean_volume_change(
    target: &Shape,
    (before, after): (f64, f64),
    kind: PrismBoolean,
    op: &str,
) -> Result<(), BooleanFailure> {
    if boolean_volume_changed(before, after, kind) {
        return Ok(());
    }
    let message =
        format!("{op} volume {after} from {before}: expected nonempty solid changed by {kind}");
    if !is_touching_unchanged_cut(before, after, kind) {
        return Err(message.into());
    }
    // Touching tool can imprint edges without removing material; retain target topology.
    let faces = entities(target, ShapeEnum::Face)?.len();
    Err(BooleanFailure::UnchangedCut { faces, message })
}

fn boolean_volume_changed(before: f64, after: f64, kind: PrismBoolean) -> bool {
    match kind {
        PrismBoolean::Cut => after > 0. && after < before,
        PrismBoolean::Join => after > before,
        PrismBoolean::Intersect => after > 0. && after <= before,
    }
}

fn is_touching_unchanged_cut(before: f64, after: f64, kind: PrismBoolean) -> bool {
    kind == PrismBoolean::Cut
        && after > 0.
        && (after - before).abs() <= crate::tolerances::DIRECTION_TOL * before.max(1.)
}

fn validate_result_faces(target: &Shape, result: &Shape, operation: &str) -> Result<(), String> {
    let faces = entities(result, ShapeEnum::Face)?;
    if faces.is_empty() {
        return Err(format!(
            "{operation} result faces []: expected nonempty solid boundaries"
        ));
    }
    let mut unchanged = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(target, ShapeEnum::Face, &mut unchanged)
        .map_err(|error| format!("map target faces: {error}"))?;
    for face in faces {
        if unchanged.find_index(&face) > 0 {
            continue;
        }
        let mut properties = GProps::new();
        BRepGProp::surface_properties(&face, &mut properties, false, false)
            .map_err(|error| format!("{operation} result face: expected analytic area: {error}"))?;
        let area = properties.mass();
        let loops = entities(&face, ShapeEnum::Wire)?.len();
        if !area.is_finite() || area <= 0. || loops == 0 {
            return Err(format!(
                "{operation} result face area {area}, loops {loops}: expected positive finite area and closed loops"
            ));
        }
    }
    Ok(())
}

fn extract_boolean_solid(
    target: &Shape,
    result: &Shape,
    allow_split: bool,
    operation: &str,
) -> Result<Shape, String> {
    let solids = entities(result, ShapeEnum::Solid)?;
    check_boolean_solid_count(target, solids.len(), allow_split, operation)?;
    verify_all_entities_in_solids(result, &solids, operation)?;
    if solids.len() > 1 {
        validate_split_lump_volumes(&solids, operation)?;
    }
    match <[Shape; 1]>::try_from(solids) {
        Ok([single]) => Ok(single),
        Err(_) => Ok(result.clone()),
    }
}

fn check_boolean_solid_count(
    target: &Shape,
    count: usize,
    allows_split: bool,
    operation: &str,
) -> Result<(), String> {
    if allows_split && count >= 1 {
        return Ok(());
    }
    let max_solids = entities(target, ShapeEnum::Solid)?.len().max(1);
    if !allows_split && count >= 1 && count <= max_solids {
        return Ok(());
    }
    let expected = if allows_split {
        "expected at least one solid".to_owned()
    } else if max_solids == 1 {
        "expected exactly one".to_owned()
    } else {
        format!("expected 1..={max_solids}")
    };
    Err(format!("{operation} result has {count} solids: {expected}"))
}

fn validate_split_lump_volumes(solids: &[Shape], operation: &str) -> Result<(), String> {
    for (index, solid) in solids.iter().enumerate() {
        let label = format!("{operation} split solid {}", index + 1);
        let props = crate::kernel::checked_shape::analytic_properties(solid, &label)
            .map_err(|error| error.to_string())?;
        if !props.volume.is_finite() || props.volume <= 0.0 {
            return Err(format!(
                "{label} volume {}: expected positive finite volume",
                props.volume
            ));
        }
    }
    Ok(())
}

fn verify_all_entities_in_solids(
    result: &Shape,
    solids: &[Shape],
    operation: &str,
) -> Result<(), String> {
    for kind in [ShapeEnum::Face, ShapeEnum::Edge, ShapeEnum::Vertex] {
        let mut all = IndexedMapOfShape::default();
        topexp::map_shapes_of_type(result, kind, &mut all).map_err(|error| error.to_string())?;
        let mut retained = IndexedMapOfShape::default();
        for solid in solids {
            topexp::map_shapes_of_type(solid, kind, &mut retained)
                .map_err(|error| error.to_string())?;
        }
        if !maps_match(&all, &retained) {
            return Err(format!(
                "{operation} result {kind:?}: expected all result entities in result solids"
            ));
        }
    }
    Ok(())
}

fn maps_match(all: &IndexedMapOfShape, retained: &IndexedMapOfShape) -> bool {
    all.extent() == retained.extent()
        && (1..=all.extent()).all(|index| {
            all.find_key(index)
                .map(|item| retained.find_index(item) > 0)
                .unwrap_or(false)
        })
}
pub(super) fn entities(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut map).map_err(|error| error.to_string())?;
    (1..=map.extent())
        .map(|index| {
            map.find_key(index)
                .cloned()
                .map_err(|error| error.to_string())
        })
        .collect()
}

fn boolean_history(
    boolean: &BRepAlgoAPIBooleanOperation,
    sources: Vec<(Vec<u8>, Shape)>,
    transient: bool,
) -> Result<Vec<BlendHistoryRecord>, String> {
    sources
        .into_iter()
        .map(|(name, source)| {
            Ok(BlendHistoryRecord {
                generated: boolean
                    .generated(&source)
                    .map_err(|error| error.to_string())?,
                modified: boolean
                    .modified(&source)
                    .map_err(|error| error.to_string())?,
                deleted: boolean
                    .is_deleted(&source)
                    .map_err(|error| error.to_string())?,
                source,
                name,
                transient,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "solid_boolean_tests.rs"]
mod tests;
