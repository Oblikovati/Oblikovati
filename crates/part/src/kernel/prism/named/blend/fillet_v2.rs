// SPDX-License-Identifier: GPL-2.0-only
//! Extended v2 Fillet construction (variable radius and edge sets).
use super::*;
use crate::feature::fillet_options::{FilletContinuity, FilletMode, ResolvedFillet};
use martensite_tkfillet::{
    blend_func::{ConicRho, SectionLaw},
    brep_fillet_api::{BRepFilletAPILocalOperation, BRepFilletAPIMakeFillet},
    chfi3d::FilletShape,
};
use martensite_tkmath::{geom_abs::Shape as Continuity, gp::Point2};

impl NamedPrismSnapshot {
    pub(in crate::kernel::prism::named) fn fillet_v2_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: &[Vec<u8>],
        resolved: &ResolvedFillet,
    ) -> Result<BlendCandidate, String> {
        build_fillet_v2_candidate(
            self.blend_input_topology(history, document)?,
            history,
            document,
            edges,
            resolved,
        )
    }
}

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn fillet_v2_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: &[Vec<u8>],
        resolved: &ResolvedFillet,
    ) -> Result<BlendCandidate, String> {
        self.with_active_blend_input(history, document, |input| {
            build_fillet_v2_candidate(input, history, document, edges, resolved)
        })
    }
}

fn build_fillet_v2_candidate(
    mut input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    edges: &[Vec<u8>],
    resolved: &ResolvedFillet,
) -> Result<BlendCandidate, String> {
    validate_inputs(edges, resolved.radius)?;
    validate_selected_edges(&input.source, edges)?;
    let (shape, copied) = input.copy_body_and_sources("fillet v2 input")?;
    let (result_shape, records) = construct_fillet_v2(&shape, &copied, edges, resolved)?;
    let achieved = check_fillet_v2_tolerance(
        (&shape, &result_shape),
        input.resolution,
        (&copied, edges),
        resolved.radius,
    )?;
    Ok(input.into_candidate(history, document, result_shape, records, achieved))
}

type SourcesAndEdges<'a> = (&'a [(Vec<u8>, Shape)], &'a [Vec<u8>]);

fn check_fillet_v2_tolerance(
    (shape, result_shape): (&Shape, &Shape),
    resolution: Option<PrismResolution>,
    (copied, edges): SourcesAndEdges<'_>,
    radius: f64,
) -> Result<Option<PrismAchievedTolerance>, String> {
    diagnostics::check_blend_tolerance_budget(
        shape,
        result_shape,
        resolution,
        copied,
        edges,
        "fillet",
        radius,
    )
}

fn section_law(resolved: &ResolvedFillet) -> Result<SectionLaw, String> {
    if resolved.continuity == FilletContinuity::SmoothG2 {
        return Ok(SectionLaw::CurvatureContinuous);
    }
    match resolved.conic_rho {
        Some(rho) => ConicRho::new(rho)
            .map(SectionLaw::Conic)
            .map_err(|cause| cause.to_string()),
        None => Ok(SectionLaw::Circular),
    }
}

fn apply_section_law(
    maker: &mut BRepFilletAPIMakeFillet,
    resolved: &ResolvedFillet,
) -> Result<(), String> {
    let law = section_law(resolved)?;
    if law.is_circular() {
        return Ok(());
    }
    for ic in 1..=maker.nb_contours() {
        maker
            .set_section_law(law.clone(), ic)
            .map_err(|cause| cause.to_string())?;
    }
    Ok(())
}

fn apply_corner_setback(
    maker: &mut BRepFilletAPIMakeFillet,
    sources: &[(Vec<u8>, Shape)],
    resolved: &ResolvedFillet,
) -> Result<(), String> {
    let Some((vertex_key, minimal, distances)) = &resolved.corner_setback else {
        return match resolved.mode == FilletMode::CornerSetback {
            true => Err("fillet corner setback: expected vertex and setback distances".into()),
            false => Ok(()),
        };
    };
    let shape = named_edge_source(sources, vertex_key)?;
    let vertex = martensite_tkbrep::topods::vertex(shape).map_err(|cause| cause.to_string())?;
    set_vertex_setbacks(maker, &vertex, *minimal, distances, resolved.radius)
}

fn set_vertex_setbacks(
    maker: &mut BRepFilletAPIMakeFillet,
    vertex: &martensite_tkbrep::topods::Vertex,
    minimal: bool,
    distances: &[f64],
    radius: f64,
) -> Result<(), String> {
    let touching: Vec<i32> = (1..=maker.nb_contours())
        .filter(|&ic| contour_touches(maker, ic, vertex))
        .collect();
    if touching.is_empty() {
        return Err("fillet corner setback: expected a vertex ending a filleted edge".into());
    }
    if !minimal {
        apply_explicit_setbacks(maker, vertex, &touching, distances, radius)?;
    }
    Ok(())
}

/// Relative clearance past the fillet radius so a 90-degree corner setback equal to the radius
/// does not fail ChFi3d's floating-point neighbour-meeting check.
const SETBACK_RADIUS_CLEARANCE: f64 = 1.0e-6; // tol:fillet_setback
/// Relative tolerance for treating an explicit setback as equal to the fillet radius.
const SETBACK_RADIUS_EQUAL_TOL: f64 = 1.0e-9; // tol:fillet_setback

fn clear_radius_setback(raw: f64, radius: f64) -> f64 {
    let min_clear = radius * (1.0 + SETBACK_RADIUS_CLEARANCE);
    if raw >= radius * (1.0 - SETBACK_RADIUS_EQUAL_TOL) && raw < min_clear {
        min_clear
    } else {
        raw
    }
}

fn apply_explicit_setbacks(
    maker: &mut BRepFilletAPIMakeFillet,
    vertex: &martensite_tkbrep::topods::Vertex,
    touching: &[i32],
    distances: &[f64],
    radius: f64,
) -> Result<(), String> {
    for (applied, &ic) in touching.iter().enumerate() {
        let raw = *distances
            .get(applied)
            .or_else(|| distances.first())
            .ok_or("fillet corner setback: expected a setback distance")?;
        let dist = clear_radius_setback(raw, radius);
        maker
            .set_setback(ic, vertex, dist)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn contour_touches(
    maker: &BRepFilletAPIMakeFillet,
    ic: i32,
    vertex: &martensite_tkbrep::topods::Vertex,
) -> bool {
    maker.first_vertex(ic).is_ok_and(|v| v.is_same(vertex))
        || maker.last_vertex(ic).is_ok_and(|v| v.is_same(vertex))
}

fn finalize_fillet_v2(
    maker: &mut BRepFilletAPIMakeFillet,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    resolved: &ResolvedFillet,
) -> Result<(Shape, Vec<BlendHistoryRecord>), String> {
    apply_section_law(maker, resolved)?;
    apply_corner_setback(maker, sources, resolved)?;
    diagnostics::finish_fillet_blend(maker, sources, edges, resolved.radius)
}

fn construct_fillet_v2(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    resolved: &ResolvedFillet,
) -> Result<(Shape, Vec<BlendHistoryRecord>), String> {
    let mut maker = BRepFilletAPIMakeFillet::new(body, FilletShape::Rational)
        .map_err(|cause| cause.to_string())?;
    maker.set_continuity(Continuity::C1, 1.0e-2);
    if resolved.mode == FilletMode::Variable && resolved.variable_points.len() >= 2 {
        add_variable_fillet_edges(&mut maker, sources, edges, &resolved.variable_points)?;
        return finalize_fillet_v2(&mut maker, sources, edges, resolved);
    }
    if !resolved.edge_sets.is_empty() {
        let all_edges = add_edge_set_fillets(&mut maker, sources, &resolved.edge_sets)?;
        return finalize_fillet_v2(&mut maker, sources, &all_edges, resolved);
    }
    add_constant_fillet_edges(&mut maker, sources, edges, resolved.radius)?;
    finalize_fillet_v2(&mut maker, sources, edges, resolved)
}

fn add_variable_fillet_edges(
    maker: &mut BRepFilletAPIMakeFillet,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    variable_points: &[(f64, f64)],
) -> Result<(), String> {
    let mut pts = variable_points.to_vec();
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let pairs: Vec<Point2> = pts.iter().map(|&(u, r)| Point2::new(u, r)).collect();
    for key in edges {
        let shape = named_edge_source(sources, key)?;
        let label = diagnostics::format_source_key_label(key, sources);
        let edge = martensite_tkbrep::topods::edge(shape).map_err(|cause| cause.to_string())?;
        // One mean radius here would make a different part without a message (#4308).
        maker.add_with_pairs(&pairs, &edge).map_err(|cause| {
            format!("fillet {label}, radii {pairs:?}: expected a variable radius that fits the edge: {cause}")
        })?;
    }
    Ok(())
}

fn add_edge_set_fillets(
    maker: &mut BRepFilletAPIMakeFillet,
    sources: &[(Vec<u8>, Shape)],
    edge_sets: &[(Vec<Vec<u8>>, f64)],
) -> Result<Vec<Vec<u8>>, String> {
    let mut all_edges = Vec::new();
    for (set_edges, set_radius) in edge_sets {
        add_constant_fillet_edges(maker, sources, set_edges, *set_radius)?;
        all_edges.extend(set_edges.iter().cloned());
    }
    Ok(all_edges)
}

fn add_constant_fillet_edges(
    maker: &mut BRepFilletAPIMakeFillet,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    radius: f64,
) -> Result<(), String> {
    for key in edges {
        let shape = named_edge_source(sources, key)?;
        let label = diagnostics::format_source_key_label(key, sources);
        let edge = martensite_tkbrep::topods::edge(shape).map_err(|cause| cause.to_string())?;
        maker.add_with_radius(radius, &edge).map_err(|cause| {
            format!(
                "fillet {label}, radius {:.2} mm: expected an admissible fillet: {cause}",
                radius * 10.0
            )
        })?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "fillet_refusal_tests.rs"]
mod tests;
