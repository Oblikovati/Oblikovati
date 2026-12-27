// SPDX-License-Identifier: GPL-2.0-only
//! Extended v2 Fillet construction (variable radius and edge sets).
use super::*;
use crate::feature::fillet_options::{FilletContinuity, FilletMode, ResolvedFillet};
use martensite_tkfillet::{brep_fillet_api::BRepFilletAPIMakeFillet, chfi3d::FilletShape};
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
    refuse_other_sections(resolved)?;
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

/// The kernel makes circular arcs and its own corner patch, and it ignores other requests
/// (Oblikovati/Oblikovati#4425). A different part without a message is not permitted.
fn refuse_other_sections(resolved: &ResolvedFillet) -> Result<(), String> {
    if resolved.continuity == FilletContinuity::SmoothG2 {
        return Err("fillet continuity SmoothG2: expected Tangent".into());
    }
    if resolved.corner_setback.is_some() || resolved.mode == FilletMode::CornerSetback {
        return Err("fillet with a corner setback: expected no setback".into());
    }
    Ok(())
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
        let mut pts = resolved.variable_points.clone();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let pairs: Vec<Point2> = pts.iter().map(|&(u, r)| Point2::new(u, r)).collect();
        for key in edges {
            let shape = named_edge_source(sources, key)?;
            let label = diagnostics::format_source_key_label(key, sources);
            let edge = martensite_tkbrep::topods::edge(shape).map_err(|cause| cause.to_string())?;
            let added = maker.add_with_pairs(&pairs, &edge);
            // One mean radius here would make a different part without a message (#4308).
            added.map_err(|cause| {
                format!("fillet {label}, radii {pairs:?}: expected a variable radius that fits the edge: {cause}")
            })?;
        }
        return diagnostics::finish_fillet_blend(&mut maker, sources, edges, resolved.radius);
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

#[cfg(test)]
#[path = "fillet_refusal_tests.rs"]
mod tests;
