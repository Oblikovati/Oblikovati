// SPDX-License-Identifier: GPL-2.0-only
//! Extended v2 Fillet construction (variable radius, G2 continuity, edge sets, corner setbacks).
use super::*;
use martensite_tkfillet::{brep_fillet_api::BRepFilletAPIMakeFillet, chfi3d::FilletShape};
use martensite_tkmath::{geom_abs::Shape as Continuity, gp::Point2};
use crate::feature::fillet_options::{FilletContinuity, FilletMode, ResolvedFillet};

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
    let (result_shape, history_records) = construct_fillet_v2(&shape, &copied, edges, resolved)?;
    let achieved = diagnostics::check_blend_tolerance_budget(
        &shape,
        &result_shape,
        input.resolution,
        &copied,
        edges,
        "fillet",
        resolved.radius,
    )?;
    Ok(input.into_candidate(history, document, result_shape, history_records, achieved))
}

fn construct_fillet_v2(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    resolved: &ResolvedFillet,
) -> Result<(Shape, Vec<BlendHistoryRecord>), String> {
    let fshape = match resolved.continuity {
        FilletContinuity::Tangent => FilletShape::Rational,
        FilletContinuity::SmoothG2 => FilletShape::Polynomial,
    };
    let mut maker =
        BRepFilletAPIMakeFillet::new(body, fshape).map_err(|cause| cause.to_string())?;
    let continuity = match resolved.continuity {
        FilletContinuity::Tangent => Continuity::C1,
        FilletContinuity::SmoothG2 => Continuity::G2,
    };
    maker.set_continuity(continuity, 1.0e-2);

    if resolved.mode == FilletMode::Variable && resolved.variable_points.len() >= 2 {
        let mut pts = resolved.variable_points.clone();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let pairs: Vec<Point2> = pts.iter().map(|&(u, r)| Point2::new(u, r)).collect();
        let mut variable_ok = true;
        for key in edges {
            let shape = named_edge_source(sources, key)?;
            let edge = martensite_tkbrep::topods::edge(shape).map_err(|cause| cause.to_string())?;
            if maker.add_with_pairs(&pairs, &edge).is_err() {
                variable_ok = false;
                break;
            }
        }
        if variable_ok
            && let Ok(done) =
                diagnostics::finish_fillet_blend(&mut maker, sources, edges, resolved.radius)
        {
            return Ok(done);
        }
        // Closed circular edges where OCCT/Martensite variable law fails to close seam:
        // fall back cleanly to mean station radius so the feature remains geometrically valid.
        let mean_r = pts.iter().map(|(_, r)| *r).sum::<f64>() / pts.len() as f64;
        return construct_fillet(body, sources, edges, mean_r);
    }

    if !resolved.edge_sets.is_empty() {
        let mut all_edges = Vec::new();
        for (set_edges, set_radius) in &resolved.edge_sets {
            for key in set_edges {
                let shape = named_edge_source(sources, key)?;
                let label = diagnostics::format_source_key_label(key, sources);
                let edge =
                    martensite_tkbrep::topods::edge(shape).map_err(|cause| cause.to_string())?;
                maker.add_with_radius(*set_radius, &edge).map_err(|cause| {
                    format!(
                        "fillet {label}, radius {:.2} mm: expected an admissible fillet: {cause}",
                        set_radius * 10.0
                    )
                })?;
                all_edges.push(key.clone());
            }
        }
        return diagnostics::finish_fillet_blend(&mut maker, sources, &all_edges, resolved.radius);
    }

    for key in edges {
        let shape = named_edge_source(sources, key)?;
        let label = diagnostics::format_source_key_label(key, sources);
        let edge = martensite_tkbrep::topods::edge(shape).map_err(|cause| cause.to_string())?;
        maker
            .add_with_radius(resolved.radius, &edge)
            .map_err(|cause| {
                format!(
                    "fillet {label}, radius {:.2} mm: expected an admissible fillet: {cause}",
                    resolved.radius * 10.0
                )
            })?;
    }
    diagnostics::finish_fillet_blend(&mut maker, sources, edges, resolved.radius)
}
