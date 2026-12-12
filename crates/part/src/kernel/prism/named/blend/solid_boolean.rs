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

pub(super) fn build_boolean_candidate(
    input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    tools: Vec<BooleanTool>,
    kind: PrismBoolean,
    operation: &str,
) -> Result<BlendCandidate, BooleanFailure> {
    build_boolean_candidate_with_properties(
        input, history, document, tools, kind, operation, None, None,
    )
    .map(|(candidate, _)| candidate)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_boolean_candidate_with_properties(
    input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    tools: Vec<BooleanTool>,
    kind: PrismBoolean,
    operation: &str,
    cached_before: Option<&crate::kernel::ReleaseProbeProperties>,
    cached_face_volumes: Option<&incremental_check::FaceVolumeCache>,
) -> Result<(BlendCandidate, crate::kernel::ReleaseProbeProperties), BooleanFailure> {
    let mut copier =
        crate::kernel::checked_shape::copy_shape(input.body, &format!("{operation} input"))
            .map_err(|error| error.to_string())?;
    let copied = copy_named_sources(&mut copier, input.source)?;
    let remapped_face_volumes =
        cached_face_volumes.map(|cache| cache.remap_through_copy(&mut copier));
    let target = copier.shape().map_err(|error| error.to_string())?;
    let target_snapshot =
        incremental_check::TargetTopologySnapshot::capture(target, &format!("{operation} input"))?;
    let boolean = performed_boolean(target, &tools, kind)
        .map_err(|error| format!("{operation}: expected completed Boolean operation: {error}"))?;
    let (shape, achieved_tolerance, after, next_face_volumes) = checked_boolean(
        target,
        &target_snapshot,
        &boolean,
        input.resolution,
        &tools,
        kind,
        operation,
        cached_before,
        remapped_face_volumes.as_ref(),
    )?;
    let mut records = boolean_history(&boolean, copied, false)?;
    for tool in tools {
        records.extend(boolean_history(&boolean, tool.sources, true)?);
    }
    Ok((
        BlendCandidate {
            resolution: input.resolution,
            achieved_tolerance: Some(achieved_tolerance),
            shape,
            history: records,
            source_bodies: input.source_bodies,
            body_parent: input.body_parent,
            primary_body: input.primary_body,
            inherited_deleted: input.inherited_deleted,
            inherited_splits: input.inherited_splits,
            document,
            scope: history.evaluation_scope(),
            cached_properties: Some(incremental_check::CachedBooleanProperties {
                properties: after.clone(),
                face_volumes: Some(next_face_volumes),
            }),
        },
        after,
    ))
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

#[allow(clippy::too_many_arguments)]
fn checked_boolean(
    target: &Shape,
    target_snapshot: &incremental_check::TargetTopologySnapshot,
    boolean: &BRepAlgoAPIBooleanOperation,
    resolution: Option<PrismResolution>,
    tools: &[BooleanTool],
    kind: PrismBoolean,
    operation: &str,
    cached_before: Option<&crate::kernel::ReleaseProbeProperties>,
    remapped_face_volumes: Option<&incremental_check::FaceVolumeCache>,
) -> Result<
    (
        Shape,
        PrismAchievedTolerance,
        crate::kernel::ReleaseProbeProperties,
        std::sync::Arc<incremental_check::FaceVolumeCache>,
    ),
    BooleanFailure,
> {
    require_boolean_completed(boolean, operation)?;
    let result = single_solid(boolean.shape(), operation)?;
    incremental_check::validate_boolean_geometry(
        target_snapshot,
        &result,
        &format!("{operation} result"),
    )?;
    validate_result_faces(target, &result, operation)?;
    let achieved = check_boolean_tolerances(
        target,
        target_snapshot,
        tools,
        &result,
        resolution,
        operation,
    )?;
    let before = resolve_before_properties(target, cached_before, operation)?;
    let (after, next_face_volumes) = incremental_check::incremental_analytic_properties(
        &result,
        remapped_face_volumes,
        &format!("{operation} result"),
    )?;
    verify_boolean_volume_change(target, &before, &after, kind, operation)?;
    Ok((result, achieved, after, next_face_volumes))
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
    target: &Shape,
    target_snapshot: &incremental_check::TargetTopologySnapshot,
    tools: &[BooleanTool],
    result: &Shape,
    resolution: Option<PrismResolution>,
    operation: &str,
) -> Result<PrismAchievedTolerance, String> {
    if !tools.iter().any(|tool| tool.resolution.is_some()) {
        return tolerances::check(target, result, resolution, operation);
    }
    let resolved_tools = tools
        .iter()
        .filter_map(|tool| Some((&tool.shape, tool.resolution?)));
    tolerances::check_boolean(
        target,
        target_snapshot,
        resolved_tools,
        result,
        resolution,
        operation,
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
    before: &crate::kernel::ReleaseProbeProperties,
    after: &crate::kernel::ReleaseProbeProperties,
    kind: PrismBoolean,
    operation: &str,
) -> Result<(), BooleanFailure> {
    let changed = match kind {
        PrismBoolean::Cut => after.volume > 0. && after.volume < before.volume,
        PrismBoolean::Join => after.volume > before.volume,
        PrismBoolean::Intersect => after.volume > 0. && after.volume <= before.volume,
    };
    if changed {
        return Ok(());
    }
    let message = format!(
        "{operation} volume {} from {}: expected a nonempty solid with material changed by {kind}",
        after.volume, before.volume
    );
    if kind == PrismBoolean::Cut
        && after.volume > 0.
        && (after.volume - before.volume).abs()
            <= crate::tolerances::DIRECTION_TOL * before.volume.max(1.)
    {
        // A touching tool can imprint edges without removing material. The accepted
        // target retains its original topology when the candidate is discarded.
        let faces = entities(target, ShapeEnum::Face)?.len();
        return Err(BooleanFailure::UnchangedCut { faces, message });
    }
    Err(message.into())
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

fn single_solid(result: &Shape, operation: &str) -> Result<Shape, String> {
    let solids = entities(result, ShapeEnum::Solid)?;
    if solids.len() != 1 {
        return Err(format!(
            "{operation} result has {} solids: expected exactly one",
            solids.len()
        ));
    }
    let solid = solids[0].clone();
    for kind in [ShapeEnum::Face, ShapeEnum::Edge, ShapeEnum::Vertex] {
        let mut all = IndexedMapOfShape::default();
        topexp::map_shapes_of_type(result, kind, &mut all).map_err(|error| error.to_string())?;
        let mut retained = IndexedMapOfShape::default();
        topexp::map_shapes_of_type(&solid, kind, &mut retained)
            .map_err(|error| error.to_string())?;
        if all.extent() != retained.extent()
            || (1..=all.extent()).any(|index| {
                all.find_key(index)
                    .map(|item| retained.find_index(item) == 0)
                    .unwrap_or(true)
            })
        {
            return Err(format!(
                "{operation} result {kind:?}: expected all result entities in the single solid"
            ));
        }
    }
    Ok(solid)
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
