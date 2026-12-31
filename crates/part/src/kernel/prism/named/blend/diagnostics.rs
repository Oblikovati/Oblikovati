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
    for i in 1..=builder.nb_faulty_contours().max(0) {
        let ic = builder.faulty_contour(i);
        details.push(format_faulty_contour(
            builder, local, sources, operation, value_mm, ic,
        ));
    }
    append_faulty_vertices(builder, &mut details);
    details
}

fn format_faulty_contour(
    builder: &ChFi3dBuilder,
    local: &impl BRepFilletAPILocalOperation,
    sources: &[(Vec<u8>, Shape)],
    operation: &str,
    value_mm: f64,
    ic: i32,
) -> String {
    let reason = describe_error_status(builder.stripe_status(ic).ok(), operation, value_mm);
    let edge_text = format_contour_edges(local, sources, ic);
    format!("limiting [{edge_text}]: {reason}")
}

fn format_contour_edges(
    local: &impl BRepFilletAPILocalOperation,
    sources: &[(Vec<u8>, Shape)],
    ic: i32,
) -> String {
    let nb_edges = local.nb_edges(ic).unwrap_or(0).max(0);
    let mut edges: Vec<String> = (1..=nb_edges.min(4))
        .filter_map(|j| local.edge(ic, j).ok())
        .map(|e| format_shape_from_sources(&e.to_shape(), sources))
        .collect();
    if nb_edges > 4 {
        edges.push(format!("... +{} more", nb_edges - 4));
    }
    if edges.is_empty() {
        format!("contour#{ic}")
    } else {
        edges.join(", ")
    }
}

/// The names of the edges in the contours that failed, or all selected edges when the kernel names
/// no contour.
fn limiting_edges(
    builder: &ChFi3dBuilder,
    local: &impl BRepFilletAPILocalOperation,
    sources: &[(Vec<u8>, Shape)],
    selected: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    let contours = (1..=builder.nb_faulty_contours().max(0)).map(|i| builder.faulty_contour(i));
    let edges = contours.flat_map(|ic| {
        let count = local.nb_edges(ic).unwrap_or(0).max(0);
        (1..=count).filter_map(move |j| local.edge(ic, j).ok())
    });
    let names = edges.filter_map(|edge| name_of(&edge.to_shape(), sources));
    let mut names: Vec<Vec<u8>> = names.collect();
    names.sort();
    names.dedup();
    match names.is_empty() {
        true => selected.to_vec(),
        false => names,
    }
}

fn name_of(shape: &Shape, sources: &[(Vec<u8>, Shape)]) -> Option<Vec<u8>> {
    let mut named = sources.iter().filter(|(_, source)| source.is_same(shape));
    named.next().map(|(key, _)| key.clone())
}

fn append_faulty_vertices(builder: &ChFi3dBuilder, details: &mut Vec<String>) {
    for iv in 1..=builder.nb_faulty_vertices().clamp(0, 4) {
        if let Ok(v) = builder.faulty_vertex(iv) {
            details.push(format!(
                "limiting vertex ({})",
                vertex_point_mm(&v.to_shape())
            ));
        }
    }
}

fn finish_with_diagnostics<M: BRepBuilderAPIMakeShape + BRepFilletAPILocalOperation>(
    maker: &mut M,
    builder_fn: impl Fn(&M) -> &ChFi3dBuilder,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    (operation, distance_cm): (&str, f64),
) -> Result<(Shape, Vec<BlendHistoryRecord>), BlendRefusal> {
    let meta = (
        operation,
        blend_param_label(operation),
        distance_cm * CM_TO_MM,
    );
    let shape = extract_blend_shape(maker, builder_fn, (sources, edges), meta)?;
    require_blend_geometry(&shape, sources, edges, meta)?;
    let history = sources
        .iter()
        .map(|(n, s)| history_record(maker, n, s))
        .collect::<Result<_, _>>()?;
    Ok((shape, history))
}

fn blend_param_label(operation: &str) -> &'static str {
    if operation == "fillet" {
        "radius"
    } else {
        "distance"
    }
}

type SourcesAndEdges<'a> = (&'a [(Vec<u8>, Shape)], &'a [Vec<u8>]);

fn extract_blend_shape<M: BRepBuilderAPIMakeShape + BRepFilletAPILocalOperation>(
    maker: &mut M,
    builder_fn: impl Fn(&M) -> &ChFi3dBuilder,
    (sources, edges): SourcesAndEdges<'_>,
    meta: (&str, &str, f64),
) -> Result<Shape, BlendRefusal> {
    if maker.nb_contours() == 0 {
        let text = no_contours_error(meta.0, meta.1, meta.2, edges, sources);
        return Err(BlendRefusal::on_edges(text, edges));
    }
    maker.shape().cloned().map_err(|c| {
        let builder = builder_fn(maker);
        let cause = c.to_string();
        let text = format_shape_failure(builder, maker, sources, edges, meta, &cause);
        BlendRefusal::on_edges(text, &limiting_edges(builder, maker, sources, edges))
    })
}

fn require_blend_geometry(
    shape: &Shape,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    (operation, param, value_mm): (&str, &str, f64),
) -> Result<(), BlendRefusal> {
    crate::kernel::checked_shape::require_geometry(shape, operation).map_err(|cause| {
        let edge_list = format_selected_edge_list(edges, sources);
        let text = format!("{operation} {param} {value_mm:.2} mm failed on [{edge_list}]: {cause}");
        BlendRefusal::on_edges(text, edges)
    })
}

fn no_contours_error(
    operation: &str,
    param: &str,
    value_mm: f64,
    edges: &[Vec<u8>],
    sources: &[(Vec<u8>, Shape)],
) -> String {
    let edge_list = format_selected_edge_list(edges, sources);
    format!(
        "{operation} {param} {value_mm:.2} mm failed: no suitable sharp edges (edges may be smooth/tangent or non-manifold) on [{edge_list}]"
    )
}

fn format_shape_failure(
    builder: &ChFi3dBuilder,
    local: &impl BRepFilletAPILocalOperation,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    (operation, param, value_mm): (&str, &str, f64),
    cause: &str,
) -> String {
    let details = collect_faulty_details(builder, local, sources, operation, value_mm);
    let summary = if details.is_empty() {
        format!(
            "limiting [{}]: {operation} {param} {value_mm:.2} mm exceeds local geometry or adjacent face clearance",
            format_selected_edge_list(edges, sources)
        )
    } else {
        details.join("; ")
    };
    format!("{operation} {param} {value_mm:.2} mm failed: {summary} ({cause})")
}

/// Complete a fillet build and attach limiting-edge diagnostics on failure.
pub(super) fn finish_fillet_blend(
    maker: &mut BRepFilletAPIMakeFillet,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    radius_cm: f64,
) -> Result<(Shape, Vec<BlendHistoryRecord>), BlendRefusal> {
    finish_with_diagnostics(
        maker,
        |m| m.builder_of_fillets().builder_base(),
        sources,
        edges,
        ("fillet", radius_cm),
    )
}

/// Complete a chamfer build and attach limiting-edge diagnostics on failure.
pub(super) fn finish_chamfer_blend(
    maker: &mut BRepFilletAPIMakeChamfer,
    sources: &[(Vec<u8>, Shape)],
    edges: &[Vec<u8>],
    distance_cm: f64,
) -> Result<(Shape, Vec<BlendHistoryRecord>), BlendRefusal> {
    finish_with_diagnostics(
        maker,
        |m| m.builder_of_chamfers().builder_base(),
        sources,
        edges,
        ("chamfer", distance_cm),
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
) -> Result<Option<PrismAchievedTolerance>, BlendRefusal> {
    let Some(res) = resolution else {
        return Ok(None);
    };
    let args = (
        (source, result),
        res,
        (sources, edges),
        (operation, distance_cm),
    );
    check_validated_budget(args).map(Some)
}

type ValidatedBudgetArgs<'a> = (
    (&'a Shape, &'a Shape),
    PrismResolution,
    (&'a [(Vec<u8>, Shape)], &'a [Vec<u8>]),
    (&'a str, f64),
);

fn check_validated_budget(
    args: ValidatedBudgetArgs<'_>,
) -> Result<PrismAchievedTolerance, BlendRefusal> {
    let ((source, result), res, inputs, op) = args;
    let val = res.validate()?;
    let max_mm = val.maximum_tolerance * CM_TO_MM;
    tolerances::check_budget(source, result, Some(val), op.0)
        .map_err(|c| format_tolerance_failure(result, max_mm, op, inputs, &c))
        .map_err(|text| BlendRefusal::on_edges(text, inputs.1))
}

fn format_tolerance_failure(
    result: &Shape,
    max_mm: f64,
    (operation, distance_cm): (&str, f64),
    (sources, edges): SourcesAndEdges<'_>,
    cause: &str,
) -> String {
    let (value_mm, param) = (distance_cm * CM_TO_MM, blend_param_label(operation));
    let edge_list = format_selected_edge_list(edges, sources);
    let detail = tolerance_measure_detail(result, operation, max_mm);
    format!("{operation} {param} {value_mm:.2} mm failed on [{edge_list}]: {detail} ({cause})")
}

fn tolerance_measure_detail(result: &Shape, operation: &str, max_mm: f64) -> String {
    match tolerances::measure(result, operation) {
        Ok(m) => format!(
            "result tolerance (vertex {:.4} mm, edge {:.4} mm, face {:.4} mm) exceeds maximum {max_mm:.4} mm",
            m.vertex * CM_TO_MM,
            m.edge * CM_TO_MM,
            m.face * CM_TO_MM,
        ),
        Err(_) => format!("result exceeds maximum tolerance {max_mm:.4} mm"),
    }
}
