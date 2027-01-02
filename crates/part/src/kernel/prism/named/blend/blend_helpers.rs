// SPDX-License-Identifier: GPL-2.0-only
//! Core blend candidate construction, validation, and kernel history helpers (#4045, #4046).
use super::*;
use martensite_tkfillet::{
    brep_fillet_api::{BRepFilletAPIMakeChamfer, BRepFilletAPIMakeFillet},
    chfi3d::FilletShape,
};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPICopy, BRepBuilderAPIMakeShape};

pub(super) fn build_standalone_candidate(
    resolution: Option<PrismResolution>,
    shape: Shape,
    named_faces: &[(Vec<u8>, Shape)],
    body_key: Vec<u8>,
    document: DocumentGuid,
    scope: EvaluationScope,
) -> BlendCandidate {
    let history = standalone_history(named_faces);
    assemble_standalone((resolution, shape, history, body_key, document, scope))
}

type StandaloneData = (
    Option<PrismResolution>,
    Shape,
    Vec<BlendHistoryRecord>,
    Vec<u8>,
    DocumentGuid,
    EvaluationScope,
);

fn assemble_standalone(data: StandaloneData) -> BlendCandidate {
    let (resolution, shape, history, body_key, document, scope) = data;
    BlendCandidate {
        resolution,
        achieved_tolerance: None,
        shape,
        history,
        source_bodies: vec![body_key.clone()],
        body_parent: body_key.clone(),
        primary_body: body_key,
        inherited_deleted: Vec::new(),
        inherited_splits: Default::default(),
        document,
        scope,
        cached_properties: None,
        allow_split: false,
    }
}

fn standalone_history(named_faces: &[(Vec<u8>, Shape)]) -> Vec<BlendHistoryRecord> {
    named_faces
        .iter()
        .map(|(name, face)| BlendHistoryRecord {
            name: name.clone(),
            source: face.clone(),
            generated: Vec::new(),
            modified: Vec::new(),
            deleted: false,
            transient: false,
        })
        .collect()
}

pub(super) fn build_candidate(
    mut input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    edges: &[Vec<u8>],
    operation: BlendOperation,
) -> Result<BlendCandidate, BlendRefusal> {
    validate_inputs(edges, operation.distance())?;
    validate_selected_edges(&input.source, edges)?;
    let (source_shape, copied) = input.copy_body_and_sources("blend input")?;
    let (shape, records) = construct_candidate(&source_shape, &copied, edges, operation)?;
    let achieved = check_op_tolerance(
        (&source_shape, &shape),
        input.resolution,
        (&copied, edges),
        operation,
    )?;
    Ok(input.into_candidate(history, document, shape, records, achieved))
}

type CopiedSourcesAndEdges<'a> = (&'a [(Vec<u8>, Shape)], &'a [Vec<u8>]);

fn check_op_tolerance(
    (source_shape, shape): (&Shape, &Shape),
    resolution: Option<PrismResolution>,
    (copied, edges): CopiedSourcesAndEdges<'_>,
    operation: BlendOperation,
) -> Result<Option<PrismAchievedTolerance>, BlendRefusal> {
    let op_name = match operation {
        BlendOperation::Fillet(_) => "fillet",
        BlendOperation::Chamfer(_) => "chamfer",
    };
    diagnostics::check_blend_tolerance_budget(
        source_shape,
        shape,
        resolution,
        copied,
        edges,
        op_name,
        operation.distance(),
    )
}

pub(super) fn validate_inputs(edges: &[Vec<u8>], radius: f64) -> Result<(), String> {
    let unique: std::collections::BTreeSet<_> = edges.iter().collect();
    if edges.is_empty() || unique.len() != edges.len() || !radius.is_finite() || radius <= 0. {
        return Err(format!(
            "blend edges {}, unique {}, distance {radius}: expected unique nonempty edges and finite positive distance",
            edges.len(),
            unique.len()
        ));
    }
    Ok(())
}

pub(super) fn validate_selected_edges(
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
) -> Result<(), String> {
    for key in edges {
        let shape = named_edge_source(sources, key)?;
        let label = diagnostics::format_source_key_label(key, sources);
        martensite_tkbrep::topods::edge(shape)
            .map_err(|cause| format!("blend {label}: expected an edge: {cause}"))?;
    }
    Ok(())
}

pub(super) fn named_edge_source<'a>(
    sources: &'a [(Vec<u8>, Shape)],
    key: &[u8],
) -> Result<&'a Shape, String> {
    sources
        .iter()
        .find(|(candidate, _)| candidate == key)
        .map(|(_, shape)| shape)
        .ok_or_else(|| {
            format!(
                "blend {}: expected a named edge in the source body",
                diagnostics::format_key_summary(key)
            )
        })
}

pub(super) fn copy_named_sources(
    copier: &mut BRepBuilderAPICopy,
    sources: Vec<(Vec<u8>, Shape)>,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    sources
        .into_iter()
        .enumerate()
        .map(|(idx, (key, shape))| copy_single_source(copier, idx, key, shape))
        .collect()
}

fn copy_single_source(
    copier: &mut BRepBuilderAPICopy,
    idx: usize,
    key: Vec<u8>,
    shape: Shape,
) -> Result<(Vec<u8>, Shape), String> {
    let copies = copier.modified(&shape).map_err(|cause| cause.to_string())?;
    if copies.len() != 1 {
        let label = diagnostics::format_shape_label(Some(idx), &key, &shape);
        return Err(format!(
            "blend input {label}, copies {}: expected one detached entity",
            copies.len()
        ));
    }
    let copied = copies.first().cloned().ok_or_else(|| {
        let label = diagnostics::format_shape_label(Some(idx), &key, &shape);
        format!("blend input {label}: expected one detached entity")
    })?;
    Ok((key, copied))
}

fn construct_candidate(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    operation: BlendOperation,
) -> Result<(Shape, Vec<BlendHistoryRecord>), BlendRefusal> {
    match operation {
        BlendOperation::Fillet(radius) => construct_fillet(body, sources, edges, radius),
        BlendOperation::Chamfer(distance) => construct_chamfer(body, sources, edges, distance),
    }
}

fn construct_fillet(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    radius: f64,
) -> Result<(Shape, Vec<BlendHistoryRecord>), BlendRefusal> {
    let mut maker = BRepFilletAPIMakeFillet::new(body, FilletShape::Rational)
        .map_err(|cause| cause.to_string())?;
    for key in edges {
        add_fillet_edge(&mut maker, sources, key, radius).map_err(BlendRefusal::at_edge(key))?;
    }
    diagnostics::finish_fillet_blend(&mut maker, sources, edges, radius)
}

pub(super) fn add_fillet_edge(
    maker: &mut BRepFilletAPIMakeFillet,
    sources: &[(Vec<u8>, Shape)],
    key: &[u8],
    radius: f64,
) -> Result<(), String> {
    let shape = named_edge_source(sources, key)?;
    let label = diagnostics::format_source_key_label(key, sources);
    let edge = martensite_tkbrep::topods::edge(shape).map_err(|cause| cause.to_string())?;
    maker.add_with_radius(radius, &edge).map_err(|cause| {
        format!(
            "fillet {label}, radius {:.2} mm: expected an admissible fillet: {cause}",
            radius * 10.0
        )
    })
}

fn construct_chamfer(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    distance: f64,
) -> Result<(Shape, Vec<BlendHistoryRecord>), BlendRefusal> {
    let mut maker = BRepFilletAPIMakeChamfer::new(body).map_err(|cause| cause.to_string())?;
    for key in edges {
        add_chamfer_edge(&mut maker, sources, key, distance).map_err(BlendRefusal::at_edge(key))?;
    }
    diagnostics::finish_chamfer_blend(&mut maker, sources, edges, distance)
}

fn add_chamfer_edge(
    maker: &mut BRepFilletAPIMakeChamfer,
    sources: &[(Vec<u8>, Shape)],
    key: &[u8],
    distance: f64,
) -> Result<(), String> {
    let shape = named_edge_source(sources, key)?;
    let label = diagnostics::format_source_key_label(key, sources);
    let edge = martensite_tkbrep::topods::edge(shape).map_err(|cause| cause.to_string())?;
    maker.add_with_dist(distance, &edge).map_err(|cause| {
        format!(
            "chamfer {label}, distance {:.2} mm: expected an admissible chamfer: {cause}",
            distance * 10.0
        )
    })
}

pub(super) fn history_record(
    maker: &mut impl BRepBuilderAPIMakeShape,
    name: &[u8],
    source: &Shape,
) -> Result<BlendHistoryRecord, String> {
    let generated = shape_list_vec(maker.generated(source))?;
    let modified = shape_list_vec(maker.modified(source))?;
    let deleted = maker
        .is_deleted(source)
        .map_err(|cause| cause.to_string())?;
    Ok(BlendHistoryRecord {
        name: name.to_vec(),
        source: source.clone(),
        generated,
        modified,
        deleted,
        transient: false,
    })
}

fn shape_list_vec<E: std::fmt::Display>(
    list: Result<&martensite_tkernel::ncollection::List<Shape>, E>,
) -> Result<Vec<Shape>, String> {
    Ok(list
        .map_err(|cause| cause.to_string())?
        .iter()
        .cloned()
        .collect())
}
