// SPDX-License-Identifier: GPL-2.0-only
//! Extended v2 Chamfer construction (distance-and-angle, two-distances, partial-edge cut wedges, #4046).
mod partial;

use super::*;
use crate::feature::chamfer_options::{ChamferMode, ResolvedChamfer};
use martensite_tkg3d::top_abs::ShapeEnum;

impl NamedPrismSnapshot {
    pub(in crate::kernel::prism::named) fn chamfer_v2_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        edges: &[Vec<u8>],
        resolved: &ResolvedChamfer,
    ) -> Result<BlendCandidate, BlendRefusal> {
        build_chamfer_v2_candidate(
            self.blend_input_topology(history, document)?,
            history,
            document,
            feature,
            edges,
            resolved,
        )
    }
}

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn chamfer_v2_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        edges: &[Vec<u8>],
        resolved: &ResolvedChamfer,
    ) -> Result<BlendCandidate, BlendRefusal> {
        self.with_active_blend_input(history, document, |input| {
            build_chamfer_v2_candidate(input, history, document, feature, edges, resolved)
        })
    }
}

impl NamedSolid {
    /// Measure a current named edge's endpoints and length in centimeters.
    pub fn edge_span(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_key: &[u8],
    ) -> Result<([f64; 3], [f64; 3], f64), String> {
        let segs = self.edge_display_segments(history, document, edge_key, 0.02)?;
        let start = segs
            .first()
            .ok_or("chamfer edge span: expected at least one edge segment")?[0];
        let end = segs
            .last()
            .ok_or("chamfer edge span: expected at least one edge segment")?[1];
        let mut length = 0.0;
        for [a, b] in &segs {
            length += dist3(*a, *b);
        }
        Ok((start, end, length))
    }
}

fn build_chamfer_v2_candidate(
    input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    edges: &[Vec<u8>],
    resolved: &ResolvedChamfer,
) -> Result<BlendCandidate, BlendRefusal> {
    validate_inputs(edges, resolved.distance)?;
    validate_selected_edges(&input.source, edges)?;
    if let Some(partial) = resolved.partial {
        return partial::build_partial_chamfer_candidate(
            input,
            (history, document, feature),
            (edges, resolved, partial),
        );
    }
    build_full_chamfer_v2_candidate(input, history, document, edges, resolved)
}

fn build_full_chamfer_v2_candidate(
    mut input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    edges: &[Vec<u8>],
    resolved: &ResolvedChamfer,
) -> Result<BlendCandidate, BlendRefusal> {
    let (shape, copied) = input.copy_body_and_sources("chamfer v2 input")?;
    let (result_shape, records) = construct_chamfer_v2(&shape, &copied, edges, resolved)?;
    let achieved = check_chamfer_v2_tolerance(
        (&shape, &result_shape),
        input.resolution,
        (&copied, edges),
        resolved.distance,
    )?;
    Ok(input.into_candidate(history, document, result_shape, records, achieved))
}

type SourcesAndEdges<'a> = (&'a [(Vec<u8>, Shape)], &'a [Vec<u8>]);

fn check_chamfer_v2_tolerance(
    (shape, result_shape): (&Shape, &Shape),
    resolution: Option<PrismResolution>,
    (copied, edges): SourcesAndEdges<'_>,
    distance: f64,
) -> Result<Option<PrismAchievedTolerance>, BlendRefusal> {
    diagnostics::check_blend_tolerance_budget(
        shape,
        result_shape,
        resolution,
        copied,
        edges,
        "chamfer",
        distance,
    )
}

fn construct_chamfer_v2(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    resolved: &ResolvedChamfer,
) -> Result<(Shape, Vec<BlendHistoryRecord>), BlendRefusal> {
    let mut maker = BRepFilletAPIMakeChamfer::new(body).map_err(|cause| cause.to_string())?;
    let explicit = resolve_explicit_reference_face(sources, resolved.reference_face.as_deref())?;
    for key in edges {
        add_chamfer_v2_edge(
            &mut maker,
            (body, sources),
            key,
            (resolved, explicit.as_ref()),
        )
        .map_err(BlendRefusal::at_edge(key))?;
    }
    diagnostics::finish_chamfer_blend(&mut maker, sources, edges, resolved.distance)
}

fn resolve_explicit_reference_face(
    sources: &[(Vec<u8>, Shape)],
    reference_face: Option<&[u8]>,
) -> Result<Option<martensite_tkbrep::topods::Face>, String> {
    let Some(key) = reference_face else {
        return Ok(None);
    };
    let shape = named_edge_source(sources, key)?;
    let face = martensite_tkbrep::topods::face(shape)
        .map_err(|cause| format!("chamfer referenceFace: expected a face: {cause}"))?;
    Ok(Some(face))
}

fn add_chamfer_v2_edge(
    maker: &mut BRepFilletAPIMakeChamfer,
    (body, sources): (&Shape, &[(Vec<u8>, Shape)]),
    key: &[u8],
    (resolved, explicit_face): (&ResolvedChamfer, Option<&martensite_tkbrep::topods::Face>),
) -> Result<(), String> {
    let shape = named_edge_source(sources, key)?;
    let label = diagnostics::format_source_key_label(key, sources);
    let edge = martensite_tkbrep::topods::edge(shape).map_err(|cause| cause.to_string())?;
    match resolved.mode {
        ChamferMode::EqualDistance => add_equal_chamfer(maker, &edge, &label, resolved.distance),
        ChamferMode::DistanceAndAngle => {
            add_dist_angle_chamfer(maker, body, &edge, &label, resolved, explicit_face)
        }
        ChamferMode::TwoDistances => {
            add_two_dist_chamfer(maker, body, &edge, &label, resolved, explicit_face)
        }
    }
}

fn add_equal_chamfer(
    maker: &mut BRepFilletAPIMakeChamfer,
    edge: &martensite_tkbrep::topods::Edge,
    label: &str,
    distance: f64,
) -> Result<(), String> {
    maker.add_with_dist(distance, edge).map_err(|cause| {
        format!(
            "chamfer {label}, distance {:.2} mm: {cause}",
            distance * 10.0
        )
    })
}

fn add_dist_angle_chamfer(
    maker: &mut BRepFilletAPIMakeChamfer,
    body: &Shape,
    edge: &martensite_tkbrep::topods::Edge,
    label: &str,
    resolved: &ResolvedChamfer,
    explicit_face: Option<&martensite_tkbrep::topods::Face>,
) -> Result<(), String> {
    let face = resolve_incident_face(body, edge, explicit_face, resolved.reversed)?;
    let d2 = resolved.distance * resolved.angle_rad.tan();
    if maker
        .add_dist_angle(resolved.distance, resolved.angle_rad, edge, &face)
        .is_err()
    {
        maker
            .add_with_dists(resolved.distance, d2, edge, &face)
            .map_err(|cause| format!("chamfer distance-angle {label}: {cause}"))?;
    }
    Ok(())
}

fn add_two_dist_chamfer(
    maker: &mut BRepFilletAPIMakeChamfer,
    body: &Shape,
    edge: &martensite_tkbrep::topods::Edge,
    label: &str,
    resolved: &ResolvedChamfer,
    explicit_face: Option<&martensite_tkbrep::topods::Face>,
) -> Result<(), String> {
    let d2 = resolved
        .distance2
        .ok_or("chamfer two-distance: expected Distance2")?;
    let face = resolve_incident_face(body, edge, explicit_face, resolved.reversed)?;
    maker
        .add_with_dists(resolved.distance, d2, edge, &face)
        .map_err(|cause| format!("chamfer two-distances {label}: {cause}"))
}

fn incident_faces(
    body: &Shape,
    edge: &martensite_tkbrep::topods::Edge,
) -> Result<Vec<martensite_tkbrep::topods::Face>, String> {
    let edge_shape = edge.to_shape();
    let mut result = Vec::new();
    for fshape in super::solid_boolean::entities(body, ShapeEnum::Face)? {
        let contains = super::solid_boolean::entities(&fshape, ShapeEnum::Edge)?
            .iter()
            .any(|e| e.is_same(&edge_shape));
        if contains && let Ok(face) = martensite_tkbrep::topods::face(&fshape) {
            result.push(face);
        }
    }
    Ok(result)
}

fn resolve_incident_face(
    body: &Shape,
    edge: &martensite_tkbrep::topods::Edge,
    explicit: Option<&martensite_tkbrep::topods::Face>,
    reversed: bool,
) -> Result<martensite_tkbrep::topods::Face, String> {
    let faces = incident_faces(body, edge)?;
    if let Some(exp) = explicit {
        return pick_explicit_incident_face(&faces, exp, reversed);
    }
    let idx = usize::from(reversed && faces.len() > 1);
    faces
        .into_iter()
        .nth(idx)
        .ok_or_else(|| "chamfer: expected an incident face for selected edge".to_string())
}

fn pick_explicit_incident_face(
    faces: &[martensite_tkbrep::topods::Face],
    exp: &martensite_tkbrep::topods::Face,
    reversed: bool,
) -> Result<martensite_tkbrep::topods::Face, String> {
    let exp_shape = exp.to_shape();
    if !faces.iter().any(|f| f.to_shape().is_same(&exp_shape)) {
        return Err("chamfer referenceFace: expected a face incident to the selected edge".into());
    }
    if reversed && let Some(other) = faces.iter().find(|f| !f.to_shape().is_same(&exp_shape)) {
        return Ok(other.clone());
    }
    Ok(exp.clone())
}

use crate::vec3::dist as dist3;
