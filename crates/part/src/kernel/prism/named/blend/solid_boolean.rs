// SPDX-License-Identifier: GPL-2.0-only
//! Validate detached solid Booleans and carry input lineage into the result.
use super::*;
use crate::feature::sketch_prism::PrismBoolean;
use martensite_tkbo::{bop_algo::Operation, brep_algo_api::BRepAlgoAPIBooleanOperation};
use martensite_tkbrep::{topexp, toptools::IndexedMapOfShape};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;

mod validate;
use validate::{extract_boolean_solid, validate_result_faces};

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

impl CheckedBooleanInput<'_> {
    /// Only the result of a checked Boolean has face volumes.
    fn is_target_checked(&self) -> bool {
        self.remapped_face_volumes.is_some()
    }
}

#[derive(Debug)]
struct CheckedBooleanOutput {
    shape: Shape,
    achieved_tolerance: PrismAchievedTolerance,
    after: crate::kernel::ReleaseProbeProperties,
    next_face_volumes: std::sync::Arc<incremental_check::FaceVolumeCache>,
}

impl<'a> BooleanCandidateSpec<'a> {
    fn basic(
        input: BlendInputTopology<'a>,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        tools: Vec<BooleanTool>,
        kind: PrismBoolean,
        operation: &'a str,
    ) -> Self {
        Self {
            input,
            history,
            document,
            tools,
            kind,
            operation,
            cached_before: None,
            cached_face_volumes: None,
            allow_split: false,
        }
    }
}

pub(super) fn build_boolean_candidate(
    input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    tools: Vec<BooleanTool>,
    kind: PrismBoolean,
    operation: &str,
) -> Result<BlendCandidate, BooleanFailure> {
    let spec = BooleanCandidateSpec::basic(input, history, document, tools, kind, operation);
    build_boolean_candidate_with_properties(spec).map(|(candidate, _)| candidate)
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
    let candidate = assemble_boolean_candidate(
        spec.input,
        (spec.history, spec.document, spec.allow_split),
        (checked, records),
    );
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
    let checked = checked_boolean(checked_boolean_input(spec, prep, &boolean))?;
    Ok((boolean, checked))
}

fn checked_boolean_input<'a>(
    spec: &'a BooleanCandidateSpec<'a>,
    prep: &'a PreparedBooleanTarget,
    boolean: &'a BRepAlgoAPIBooleanOperation,
) -> CheckedBooleanInput<'a> {
    CheckedBooleanInput {
        target: &prep.target,
        target_snapshot: &prep.snapshot,
        boolean,
        resolution: spec.input.resolution,
        tools: &spec.tools,
        kind: spec.kind,
        operation: spec.operation,
        cached_before: spec.cached_before,
        remapped_face_volumes: prep.remapped.as_ref(),
        allow_split: spec.allow_split,
    }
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
    (history, document, allow_split): (&DocumentEditHistory, DocumentGuid, bool),
    (checked, records): (CheckedBooleanOutput, Vec<BlendHistoryRecord>),
) -> BlendCandidate {
    let achieved = Some(checked.achieved_tolerance);
    let mut cand = input.into_candidate(history, document, checked.shape, records, achieved);
    cand.cached_properties = Some(cached_props(checked.after, checked.next_face_volumes));
    cand.allow_split = allow_split;
    cand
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
    let (mut arguments, mut tools) = (List::default(), List::default());
    arguments.append(target.clone());
    for t in tool_shapes {
        tools.append(t.shape.clone());
    }
    boolean.set_arguments(&arguments);
    boolean.set_tools(&tools);
    boolean.set_run_parallel(crate::kernel::checked_shape::kernel_parallel_enabled());
    boolean.set_operation(boolean_op(kind));
    boolean.build()?;
    Ok(boolean)
}

fn boolean_op(kind: PrismBoolean) -> Operation {
    match kind {
        PrismBoolean::Cut => Operation::Cut,
        PrismBoolean::Join => Operation::Fuse,
        PrismBoolean::Intersect => Operation::Common,
    }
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
    let (before, is_checked) = (input.target_snapshot, input.is_target_checked());
    incremental_check::validate_boolean_geometry(before, &shape, is_checked, &label)?;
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
    let tol = crate::tolerances::DIRECTION_TOL * before.max(1.);
    match kind {
        PrismBoolean::Cut => after > 0. && after < before - tol,
        PrismBoolean::Join => after > before,
        PrismBoolean::Intersect => after > 0. && after <= before,
    }
}

fn is_touching_unchanged_cut(before: f64, after: f64, kind: PrismBoolean) -> bool {
    kind == PrismBoolean::Cut
        && after > 0.
        && (after - before).abs() <= crate::tolerances::DIRECTION_TOL * before.max(1.)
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
        .map(|(name, source)| boolean_history_record(boolean, name, source, transient))
        .collect()
}

fn boolean_history_record(
    boolean: &BRepAlgoAPIBooleanOperation,
    name: Vec<u8>,
    source: Shape,
    transient: bool,
) -> Result<BlendHistoryRecord, String> {
    Ok(BlendHistoryRecord {
        generated: boolean.generated(&source).map_err(|e| e.to_string())?,
        modified: boolean.modified(&source).map_err(|e| e.to_string())?,
        deleted: boolean.is_deleted(&source).map_err(|e| e.to_string())?,
        source,
        name,
        transient,
    })
}

#[cfg(test)]
#[path = "solid_boolean_tests.rs"]
mod tests;
