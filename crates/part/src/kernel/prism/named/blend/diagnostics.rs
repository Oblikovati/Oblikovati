// SPDX-License-Identifier: GPL-2.0-only
//! Human-readable topology labels and limiting-edge diagnostics for blend operations (#4234).
use super::*;
use martensite_tkbrep::{brep::BRepTool, topexp, topods};
use martensite_tkfillet::{
    brep_fillet_api::{
        BRepFilletAPILocalOperation, BRepFilletAPIMakeChamfer, BRepFilletAPIMakeFillet,
    },
    chfi_ds::ErrorStatus,
    chfi3d::ChFi3dBuilder,
};
use martensite_tkg3d::top_abs::ShapeEnum;

const CM_TO_MM: f64 = 10.0;

/// Format a reference key without dumping raw byte arrays.
pub(super) fn format_key_summary(key: &[u8]) -> String {
    if let Ok(env) = ReferenceEnvelope::decode(key) {
        let kind = match env.kind {
            1 => "face",
            2 => "edge",
            3 => "vertex",
            4 => "body",
            other => {
                return format!(
                    "entity(kind={other}, feature#{}, {} bytes)",
                    env.context,
                    key.len()
                );
            }
        };
        return format!("{kind} (feature#{}, {} bytes)", env.context, key.len());
    }
    format!("entity ({} bytes)", key.len())
}

/// Format an edge or entity label with mm coordinates from `sources`.
pub(super) fn format_source_key_label(key: &[u8], sources: &[(Vec<u8>, Shape)]) -> String {
    if let Some((idx, (_, shape))) = sources
        .iter()
        .enumerate()
        .find(|(_, (k, _))| k.as_slice() == key)
    {
        return format_shape_label(Some(idx), key, shape);
    }
    format_key_summary(key)
}

/// Format a shape label with mm endpoints/center, matching `sources` when possible.
pub(super) fn format_shape_from_sources(shape: &Shape, sources: &[(Vec<u8>, Shape)]) -> String {
    if let Some((idx, (key, _))) = sources
        .iter()
        .enumerate()
        .find(|(_, (_, s))| s.is_same(shape))
    {
        return format_shape_label(Some(idx), key, shape);
    }
    format_shape_label(None, &[], shape)
}

/// Format a single shape with optional source index and mm coordinates.
pub(super) fn format_shape_label(index: Option<usize>, key: &[u8], shape: &Shape) -> String {
    let suffix = index.map(|i| format!("#{i}")).unwrap_or_default();
    match shape.shape_type() {
        Ok(ShapeEnum::Edge) => format_edge_shape(&suffix, shape),
        Ok(ShapeEnum::Face) => format!("face{suffix} ({})", shape_center_mm(shape)),
        Ok(ShapeEnum::Vertex) => format!("vertex{suffix} ({})", vertex_point_mm(shape)),
        _ if !key.is_empty() => format!("{} ({})", format_key_summary(key), shape_center_mm(shape)),
        _ => format!("entity{suffix} ({})", shape_center_mm(shape)),
    }
}

fn format_edge_shape(suffix: &str, shape: &Shape) -> String {
    if let Ok(edge) = topods::edge(shape) {
        let (v1, v2) = topexp::vertices(&edge, false);
        if let (Ok(p1), Ok(p2)) = (BRepTool::pnt(&v1), BRepTool::pnt(&v2)) {
            let (x1, y1, z1) = (p1.x() * CM_TO_MM, p1.y() * CM_TO_MM, p1.z() * CM_TO_MM);
            let (x2, y2, z2) = (p2.x() * CM_TO_MM, p2.y() * CM_TO_MM, p2.z() * CM_TO_MM);
            let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2) + (z2 - z1).powi(2)).sqrt();
            return format!(
                "edge{suffix} ({x1:.2}, {y1:.2}, {z1:.2})->({x2:.2}, {y2:.2}, {z2:.2}) mm (len {len:.2} mm)"
            );
        }
    }
    format!("edge{suffix} (center {})", shape_center_mm(shape))
}

fn vertex_point_mm(shape: &Shape) -> String {
    topods::vertex(shape)
        .ok()
        .and_then(|v| BRepTool::pnt(&v).ok())
        .map(|p| {
            format!(
                "{:.2}, {:.2}, {:.2} mm",
                p.x() * CM_TO_MM,
                p.y() * CM_TO_MM,
                p.z() * CM_TO_MM
            )
        })
        .unwrap_or_else(|| "unknown".into())
}

fn shape_center_mm(shape: &Shape) -> String {
    super::super::bounds::shape_bounds_center(shape)
        .map(|c| {
            format!(
                "{:.2}, {:.2}, {:.2} mm",
                c[0] * CM_TO_MM,
                c[1] * CM_TO_MM,
                c[2] * CM_TO_MM
            )
        })
        .unwrap_or_else(|_| "unknown".into())
}

fn describe_error_status(status: Option<ErrorStatus>, operation: &str, value_mm: f64) -> String {
    match status {
        Some(ErrorStatus::StartsolFailure) => format!(
            "{operation} size {value_mm:.2} mm too large or incompatible with adjacent faces (StartsolFailure)"
        ),
        Some(ErrorStatus::WalkingFailure) => format!(
            "{operation} surface at {value_mm:.2} mm could not march along adjacent faces (WalkingFailure)"
        ),
        Some(ErrorStatus::TwistedSurface) => format!(
            "{operation} surface at {value_mm:.2} mm self-intersected or twisted (TwistedSurface)"
        ),
        Some(ErrorStatus::Error) => {
            format!("{operation} contour failed at {value_mm:.2} mm (Error)")
        }
        Some(ErrorStatus::Ok) | None => {
            format!("{operation} build did not complete at {value_mm:.2} mm")
        }
    }
}

fn format_selected_edge_list(edges: &[Vec<u8>], sources: &[(Vec<u8>, Shape)]) -> String {
    const LIMIT: usize = 4;
    let mut labels: Vec<String> = edges
        .iter()
        .take(LIMIT)
        .map(|k| format_source_key_label(k, sources))
        .collect();
    if edges.len() > LIMIT {
        labels.push(format!("... +{} more", edges.len() - LIMIT));
    }
    labels.join(", ")
}

fn collect_faulty_details(
    builder: &ChFi3dBuilder,
    local: &impl BRepFilletAPILocalOperation,
    sources: &[(Vec<u8>, Shape)],
    operation: &str,
    value_mm: f64,
) -> Vec<String> {
    let mut details = Vec::new();
    let nb_faulty = builder.nb_faulty_contours().max(0);
    for i in 1..=nb_faulty {
        let ic = builder.faulty_contour(i);
        let reason = describe_error_status(builder.stripe_status(ic).ok(), operation, value_mm);
        let nb_edges = local.nb_edges(ic).unwrap_or(0).max(0);
        let mut contour_edges = Vec::new();
        for j in 1..=nb_edges.min(4) {
            if let Ok(edge) = local.edge(ic, j) {
                contour_edges.push(format_shape_from_sources(&edge.to_shape(), sources));
            }
        }
        if nb_edges > 4 {
            contour_edges.push(format!("... +{} more", nb_edges - 4));
        }
        let edge_text = if contour_edges.is_empty() {
            format!("contour#{ic}")
        } else {
            contour_edges.join(", ")
        };
        details.push(format!("limiting [{edge_text}]: {reason}"));
    }
    let nb_verts = builder.nb_faulty_vertices().max(0);
    for iv in 1..=nb_verts.min(4) {
        if let Ok(v) = builder.faulty_vertex(iv) {
            details.push(format!(
                "limiting vertex ({})",
                vertex_point_mm(&v.to_shape())
            ));
        }
    }
    details
}

fn finish_with_diagnostics<M>(
    maker: &mut M,
    builder_fn: impl Fn(&M) -> &ChFi3dBuilder,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    operation: &str,
    distance_cm: f64,
) -> Result<(Shape, Vec<BlendHistoryRecord>), String>
where
    M: BRepBuilderAPIMakeShape + BRepFilletAPILocalOperation,
{
    let value_mm = distance_cm * CM_TO_MM;
    let param = if operation == "fillet" {
        "radius"
    } else {
        "distance"
    };
    if maker.nb_contours() == 0 {
        let edge_list = format_selected_edge_list(edges, sources);
        return Err(format!(
            "{operation} {param} {value_mm:.2} mm failed: no suitable sharp edges (edges may be smooth/tangent or non-manifold) on [{edge_list}]"
        ));
    }
    let shape = match maker.shape() {
        Ok(s) => s.clone(),
        Err(cause) => {
            let details =
                collect_faulty_details(builder_fn(maker), maker, sources, operation, value_mm);
            let summary = if details.is_empty() {
                format!(
                    "limiting [{}]: {operation} {param} {value_mm:.2} mm exceeds local geometry or adjacent face clearance",
                    format_selected_edge_list(edges, sources)
                )
            } else {
                details.join("; ")
            };
            return Err(format!(
                "{operation} {param} {value_mm:.2} mm failed: {summary} ({cause})"
            ));
        }
    };
    if let Err(cause) = crate::kernel::checked_shape::require_geometry(&shape, operation) {
        let edge_list = format_selected_edge_list(edges, sources);
        return Err(format!(
            "{operation} {param} {value_mm:.2} mm failed on [{edge_list}]: {cause}"
        ));
    }
    let history = sources
        .iter()
        .map(|(name, source)| history_record(maker, name, source))
        .collect::<Result<_, _>>()?;
    Ok((shape, history))
}

/// Complete a fillet build and attach limiting-edge diagnostics on failure.
pub(super) fn finish_fillet_blend(
    maker: &mut BRepFilletAPIMakeFillet,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    radius_cm: f64,
) -> Result<(Shape, Vec<BlendHistoryRecord>), String> {
    finish_with_diagnostics(
        maker,
        |m| m.builder_of_fillets().builder_base(),
        sources,
        edges,
        "fillet",
        radius_cm,
    )
}

/// Complete a chamfer build and attach limiting-edge diagnostics on failure.
pub(super) fn finish_chamfer_blend(
    maker: &mut BRepFilletAPIMakeChamfer,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    distance_cm: f64,
) -> Result<(Shape, Vec<BlendHistoryRecord>), String> {
    finish_with_diagnostics(
        maker,
        |m| m.builder_of_chamfers().builder_base(),
        sources,
        edges,
        "chamfer",
        distance_cm,
    )
}

/// Enforce the certified tolerance budget on a fillet or chamfer result (#4234).
pub(super) fn check_blend_tolerance_budget(
    source: &Shape,
    result: &Shape,
    resolution: Option<PrismResolution>,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    operation: &str,
    distance_cm: f64,
) -> Result<Option<PrismAchievedTolerance>, String> {
    let Some(res) = resolution else {
        return Ok(None);
    };
    let validated = res.validate()?;
    match tolerances::check_budget(source, result, Some(validated), operation) {
        Ok(achieved) => Ok(Some(achieved)),
        Err(cause) => {
            let value_mm = distance_cm * CM_TO_MM;
            let param = if operation == "fillet" {
                "radius"
            } else {
                "distance"
            };
            let edge_list = format_selected_edge_list(edges, sources);
            let max_mm = validated.maximum_tolerance * CM_TO_MM;
            let detail = match tolerances::measure(result, operation) {
                Ok(m) => format!(
                    "result tolerance (vertex {:.4} mm, edge {:.4} mm, face {:.4} mm) exceeds maximum {max_mm:.4} mm",
                    m.vertex * CM_TO_MM,
                    m.edge * CM_TO_MM,
                    m.face * CM_TO_MM,
                ),
                Err(_) => format!("result exceeds maximum tolerance {max_mm:.4} mm"),
            };
            Err(format!(
                "{operation} {param} {value_mm:.2} mm failed on [{edge_list}]: {detail} ({cause})"
            ))
        }
    }
}
