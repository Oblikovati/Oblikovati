// SPDX-License-Identifier: GPL-2.0-only
//! Validate detached solid Booleans and carry input lineage into the result.
use super::*;
use martensite_tkbo::{bop_algo::Operation, brep_algo_api::BRepAlgoAPIBooleanOperation};
use martensite_tkbrep::{topexp, toptools::IndexedMapOfShape};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;
use crate::feature::sketch_prism::PrismBoolean;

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
    let mut copier = crate::kernel::checked_shape::copy_shape(input.body, &format!("{operation} input"))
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
    if !boolean.is_done() || boolean.has_errors() || boolean.has_warnings() {
        return Err(format!(
            "{operation}: expected a completed Boolean without errors or warnings (done={}, errors={}, warnings={})",
            boolean.is_done(),
            boolean.has_errors(),
            boolean.has_warnings()
        ).into());
    }
    let result = single_solid(boolean.shape(), operation)?;
    incremental_check::validate_boolean_geometry(
        target_snapshot,
        &result,
        &format!("{operation} result"),
    )?;
    validate_result_faces(target, &result, operation)?;
    let resolved_tools = tools
        .iter()
        .filter_map(|tool| Some((&tool.shape, tool.resolution?)));
    let achieved = if tools.iter().any(|tool| tool.resolution.is_some()) {
        tolerances::check_boolean(target, resolved_tools, &result, resolution, operation)?
    } else {
        tolerances::check(target, &result, resolution, operation)?
    };
    let before = match cached_before {
        Some(properties) => properties.clone(),
        None => crate::kernel::checked_shape::analytic_properties(target, &format!("{operation} input"))
            .map_err(|error| error.to_string())?,
    };
    let (after, next_face_volumes) = incremental_check::incremental_analytic_properties(
        &result,
        remapped_face_volumes,
        &format!("{operation} result"),
    )?;
    let changed = match kind {
        PrismBoolean::Cut => after.volume > 0. && after.volume < before.volume,
        PrismBoolean::Join => after.volume > before.volume,
        PrismBoolean::Intersect => after.volume > 0. && after.volume <= before.volume,
    };
    if !changed {
        let message = format!(
            "{operation} volume {} from {}: expected a nonempty solid with material changed by {kind}",
            after.volume, before.volume
        );
        if kind == PrismBoolean::Cut
            && after.volume > 0.
            && (after.volume - before.volume).abs() <= 1e-9 * before.volume.max(1.)
        {
            // A touching tool can imprint edges without removing material. The accepted
            // target retains its original topology when the candidate is discarded.
            let faces = entities(target, ShapeEnum::Face)?.len();
            return Err(BooleanFailure::UnchangedCut { faces, message });
        }
        return Err(message.into());
    }
    Ok((result, achieved, after, next_face_volumes))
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
mod tests {
    use super::*;
    use martensite_tkmath::gp::Point3;
    use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;

    #[test]
    fn square_prism_cut_proves_geometry_and_reports_tolerance_growth() {
        let target = BRepPrimAPIMakeBox::from_sizes(2., 2., 2.)
            .unwrap()
            .shape()
            .unwrap()
            .clone();
        let tool =
            BRepPrimAPIMakeBox::from_points(Point3::new(0.5, 0.5, -1.), Point3::new(1.5, 1.5, 3.))
                .unwrap()
                .shape()
                .unwrap()
                .clone();
        let resolution = PrismResolution {
            version: 1,
            weld: 1e-6,
            sew: 1e-7,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-5,
        };
        let mut tools = [BooleanTool {
            shape: tool.to_shape(),
            sources: Vec::new(),
            resolution: None,
        }];
        let target_snapshot =
            incremental_check::TargetTopologySnapshot::capture(&target, "square prism").unwrap();
        let boolean = performed_boolean(&target, &tools, PrismBoolean::Cut).unwrap();
        let result = single_solid(boolean.shape(), "square prism").unwrap();
        crate::kernel::checked_shape::require_geometry(&result, "cut result").unwrap();
        let decline = checked_boolean(
            &target,
            &target_snapshot,
            &boolean,
            Some(resolution),
            &tools,
            PrismBoolean::Cut,
            "square prism",
            None,
            None,
        )
        .unwrap_err();
        assert!(
            decline
                .to_string()
                .contains("square prism vertex tolerance"),
            "{decline}"
        );
        tools[0].resolution = Some(resolution);
        let (_, tolerance, _, _) = checked_boolean(
            &target,
            &target_snapshot,
            &boolean,
            Some(resolution),
            &tools,
            PrismBoolean::Cut,
            "square prism",
            None,
            None,
        )
        .unwrap();
        assert!(tolerance.vertex <= resolution.maximum_tolerance);
        tools[0].resolution = Some(PrismResolution {
            maximum_tolerance: 1e-7,
            ..resolution
        });
        assert!(
            checked_boolean(
                &target,
                &target_snapshot,
                &boolean,
                Some(resolution),
                &tools,
                PrismBoolean::Cut,
                "square prism",
                None,
                None,
            )
            .is_err()
        );
        let properties = crate::kernel::checked_shape::analytic_properties(&result, "cut result").unwrap();
        assert!((properties.volume - 6.).abs() < 1e-10);
        assert_eq!(
            entities(&result, ShapeEnum::Face)
                .unwrap()
                .iter()
                .filter(|face| entities(face, ShapeEnum::Wire).unwrap().len() == 2)
                .count(),
            2
        );
        let original = crate::kernel::checked_shape::analytic_properties(&target, "target").unwrap();
        assert!((original.volume - 8.).abs() < 1e-10);
    }
}
