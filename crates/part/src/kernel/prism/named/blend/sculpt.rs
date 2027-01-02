// SPDX-License-Identifier: GPL-2.0-only
//! Detached B-rep Sculpt evaluation and intersection-curve preview (#3918).
use super::thicken_offset_chain::{collect_shapes, ensure_positive_solid};
use super::*;
use crate::feature::{
    FeatureId,
    sculpt::{ResolvedSculpt, SculptOperation, SculptSurfaceSide},
};
use martensite_tkbo::brep_algo_api::{BRepAlgoAPISection, BRepAlgoAPISplitter};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    topexp,
    topods::{Shape, edge, shell},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::{message::ProgressRange, ncollection::List};
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::ShapeEnum};
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeSolid, BRepBuilderAPISewing},
    brep_check::BRepCheckAnalyzer,
    brep_gprop::BRepGProp,
};

/// Exact B-rep intersection curves computed for Sculpt live preview.
#[derive(Clone, Debug, PartialEq)]
pub struct SculptPreviewReport {
    pub section_polylines: Vec<Vec<[f64; 3]>>,
    pub curve_count: usize,
}

/// Compute exact B-rep intersection curves between `surfaces` and `target` (or pairwise) for preview.
/// Example: `preview_sculpt_curves(Some(solid), &[surface], history, document)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn preview_sculpt_curves(
    target: Option<&NamedSolid>,
    surfaces: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<SculptPreviewReport, String> {
    if surfaces.is_empty() {
        return Err("sculpt preview surfaces []: expected at least one bounding surface".into());
    }
    let shapes = collect_native_shapes(surfaces, history, document)?;
    let polys = match target {
        Some(s) => collect_target_section_polylines(s.native_shape(history, document)?, &shapes)?,
        None => collect_pairwise_section_polylines(&shapes)?,
    };
    let curve_count = polys.len();
    Ok(SculptPreviewReport {
        section_polylines: polys,
        curve_count,
    })
}

fn collect_target_section_polylines(
    solid: &Shape,
    surfaces: &[Shape],
) -> Result<Vec<Vec<[f64; 3]>>, String> {
    let mut out = Vec::new();
    for surf in surfaces {
        append_section_polylines(solid, surf, &mut out)?;
    }
    Ok(out)
}

fn collect_pairwise_section_polylines(surfaces: &[Shape]) -> Result<Vec<Vec<[f64; 3]>>, String> {
    let mut out = Vec::new();
    for (i, first) in surfaces.iter().enumerate() {
        for second in surfaces.iter().skip(i + 1) {
            append_section_polylines(first, second, &mut out)?;
        }
    }
    Ok(out)
}

fn append_section_polylines(
    a: &Shape,
    b: &Shape,
    out: &mut Vec<Vec<[f64; 3]>>,
) -> Result<(), String> {
    for edge in &section_edges(a, b)? {
        if let Some(poly) = sample_edge_polyline(edge, 32) {
            out.push(poly);
        }
    }
    Ok(())
}

/// Evaluate Sculpt in Martensite, returning `Ok(None)` for a completed empty removal result.
pub(in crate::kernel::prism::named) fn evaluate_sculpt_result(
    target: Option<&NamedSolid>,
    surfaces: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    input: &ResolvedSculpt,
) -> Result<Option<NamedSolid>, String> {
    validate_sculpt_surfaces(surfaces, input)?;
    let shapes = collect_native_shapes(surfaces, history, document)?;
    let res = target
        .and_then(body_resolution)
        .or_else(|| surfaces.first().and_then(|s| body_resolution(s)));
    if input.operation == SculptOperation::NewSolid {
        let solid = build_new_solid_from_surfaces(&shapes)?;
        let topo = BlendNamedTopology::from_derived(history, document, feature, solid, res)?;
        return Ok(Some(NamedSolid::Derived(Box::new(topo))));
    }
    evaluate_sculpt_on_target((target, &shapes), (history, document, feature, res), input)
}

fn validate_sculpt_surfaces(
    surfaces: &[&NamedSolid],
    input: &ResolvedSculpt,
) -> Result<(), String> {
    if surfaces.is_empty() {
        return Err("sculpt surfaces []: expected at least one bounding surface".into());
    }
    if input.sides.len() != surfaces.len() {
        return Err(format!(
            "sculpt sides count {} vs surfaces {}: expected matching counts",
            input.sides.len(),
            surfaces.len()
        ));
    }
    Ok(())
}

type SculptCtx<'a> = (
    &'a DocumentEditHistory,
    DocumentGuid,
    FeatureId,
    Option<PrismResolution>,
);

fn evaluate_sculpt_on_target(
    (target, surfaces): (Option<&NamedSolid>, &[Shape]),
    ctx: SculptCtx<'_>,
    input: &ResolvedSculpt,
) -> Result<Option<NamedSolid>, String> {
    let body = require_sculpt_solid_target(target, input.operation)?;
    let target_shape = body.native_shape(ctx.0, ctx.1)?;
    require_sculpt_intersections(target_shape, surfaces)?;
    let split = split_target_solid(target_shape, surfaces)?;
    let Some(shape) =
        select_sculpt_result_shape(target_shape, &split, input.operation, input.sides[0])?
    else {
        return Ok(None);
    };
    wrap_sculpt_result(body, ctx, shape).map(Some)
}

fn wrap_sculpt_result(
    body: &NamedSolid,
    (history, document, feature, resolution): SculptCtx<'_>,
    shape: Shape,
) -> Result<NamedSolid, String> {
    let primary_body = body.body_reference_key(history, document)?.to_vec();
    let deleted = body.prior_non_body_keys(history, document, &primary_body)?;
    let p = PreservedDerivedBody {
        history,
        document,
        feature,
        primary_body,
        deleted,
        shape,
        resolution,
    };
    let topo =
        BlendNamedTopology::from_tagged_preserving_body("sculpt", p)?.inherit_splits_from(body);
    Ok(NamedSolid::Derived(Box::new(topo)))
}

fn require_sculpt_solid_target(
    target: Option<&NamedSolid>,
    op: SculptOperation,
) -> Result<&NamedSolid, String> {
    let body = target
        .ok_or_else(|| format!("sculpt {op} target None: expected an existing solid body"))?;
    if body.is_surface() {
        return Err("sculpt target: expected a solid body, got an open surface body".into());
    }
    Ok(body)
}

fn require_sculpt_intersections(target: &Shape, surfaces: &[Shape]) -> Result<(), String> {
    let mut total = 0usize;
    for surf in surfaces {
        total += section_edges(target, surf)?.len();
    }
    if total == 0 {
        return Err("sculpt: selected surfaces do not intersect the target solid".into());
    }
    Ok(())
}

fn select_sculpt_result_shape(
    target: &Shape,
    split_solids: &[Shape],
    op: SculptOperation,
    side: SculptSurfaceSide,
) -> Result<Option<Shape>, String> {
    if split_solids.len() >= 2 {
        return select_from_split_solids(split_solids, op, side);
    }
    match (op, side) {
        (SculptOperation::Remove, SculptSurfaceSide::Direction1 | SculptSurfaceSide::Both) => {
            Ok(None)
        }
        (SculptOperation::Remove, SculptSurfaceSide::Direction2) | (SculptOperation::Fill, _) => {
            copy_sculpt_target(target).map(Some)
        }
        (SculptOperation::NewSolid, _) => unreachable!(),
    }
}

fn copy_sculpt_target(target: &Shape) -> Result<Shape, String> {
    let mut c = crate::kernel::checked_shape::copy_shape(target, "sculpt target")
        .map_err(|e| e.to_string())?;
    Ok(c.shape().map_err(|e| e.to_string())?.clone())
}

fn select_from_split_solids(
    solids: &[Shape],
    op: SculptOperation,
    side: SculptSurfaceSide,
) -> Result<Option<Shape>, String> {
    let ranked = rank_split_solids(solids)?;
    match (op, side) {
        (SculptOperation::Remove, SculptSurfaceSide::Both) => Ok(None),
        (SculptOperation::Remove, SculptSurfaceSide::Direction1) => {
            Ok(ranked.first().map(|(_, s)| s.clone()))
        }
        (SculptOperation::Remove, SculptSurfaceSide::Direction2) | (SculptOperation::Fill, _) => {
            Ok(ranked.last().map(|(_, s)| s.clone()))
        }
        (SculptOperation::NewSolid, _) => unreachable!(),
    }
}

fn rank_split_solids(solids: &[Shape]) -> Result<Vec<(f64, Shape)>, String> {
    let mut ranked: Vec<_> = solids
        .iter()
        .map(|s| {
            ensure_positive_solid(s.clone(), "sculpt sub-solid")
                .and_then(|v| Ok((solid_volume(&v)?, v)))
        })
        .collect::<Result<_, _>>()?;
    ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(ranked)
}

fn split_target_solid(target_shape: &Shape, surfaces: &[Shape]) -> Result<Vec<Shape>, String> {
    let mut splitter = BRepAlgoAPISplitter::new();
    let mut arguments = List::default();
    arguments.append(target_shape.clone());
    let mut tools = List::default();
    surfaces.iter().for_each(|s| {
        tools.append(s.clone());
    });
    splitter.set_arguments(&arguments);
    splitter.set_tools(&tools);
    if splitter.build().is_err() || !splitter.is_done() || splitter.has_errors() {
        return Ok(Vec::new());
    }
    collect_valid_split_solids(splitter.shape())
}

fn collect_valid_split_solids(shape: &Shape) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, ShapeEnum::Solid, &mut map).map_err(|c| c.to_string())?;
    let mut solids = Vec::new();
    for index in 1..=map.extent() {
        let s = map.find_key(index).cloned().map_err(|c| c.to_string())?;
        let valid = BRepCheckAnalyzer::new(&s, true, false, false)
            .and_then(|a| a.is_valid())
            .map_err(|c| format!("sculpt split validity: {c}"))?;
        if valid {
            solids.push(s);
        }
    }
    Ok(solids)
}

fn build_new_solid_from_surfaces(surfaces: &[Shape]) -> Result<Shape, String> {
    let sewed = sew_sculpt_surfaces(surfaces)?;
    if matches!(sewed.shape_type(), Ok(ShapeEnum::Solid)) {
        return ensure_positive_solid(sewed, "sculpt new solid");
    }
    let sh = shell(&sewed).map_err(|_| {
        "sculpt new solid: selected surfaces do not enclose a closed solid volume".to_string()
    })?;
    let solid = BRepBuilderAPIMakeSolid::from_shell(&sh)
        .map_err(|c| {
            format!("sculpt new solid: selected surfaces do not enclose a closed volume: {c}")
        })?
        .solid()
        .map_err(|c| format!("sculpt new solid: {c}"))?
        .into_shape();
    require_valid_sculpt_solid(&solid)?;
    ensure_positive_solid(solid, "sculpt new solid")
}

fn require_valid_sculpt_solid(solid: &Shape) -> Result<(), String> {
    let valid = BRepCheckAnalyzer::new(solid, true, false, false)
        .and_then(|a| a.is_valid())
        .map_err(|c| format!("sculpt new solid validity: {c}"))?;
    if !valid {
        return Err("sculpt new solid: selected surfaces do not enclose a valid solid".into());
    }
    Ok(())
}

fn sew_sculpt_surfaces(surfaces: &[Shape]) -> Result<Shape, String> {
    let mut sewing = BRepBuilderAPISewing::new(1.0e-3, true, true, true, false);
    for shape in surfaces {
        for face in collect_shapes(shape, ShapeEnum::Face)? {
            sewing
                .add(&face)
                .map_err(|c| format!("sculpt new solid sewing add: {c}"))?;
        }
    }
    sewing
        .perform(&ProgressRange::default())
        .map_err(|c| format!("sculpt new solid sewing: {c}"))?;
    Ok(sewing.sewed_shape().to_owned())
}

fn section_edges(first: &Shape, second: &Shape) -> Result<Vec<Shape>, String> {
    let section = BRepAlgoAPISection::from_shapes(first, second, None, true)
        .map_err(|cause| format!("sculpt section: {cause}"))?;
    if !section.is_done() || section.has_errors() {
        return Ok(Vec::new());
    }
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(section.shape(), ShapeEnum::Edge, &mut map)
        .map_err(|cause| cause.to_string())?;
    let mut edges = Vec::with_capacity(map.extent());
    for index in 1..=map.extent() {
        edges.push(
            map.find_key(index)
                .cloned()
                .map_err(|cause| cause.to_string())?,
        );
    }
    Ok(edges)
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn sample_edge_polyline(shape: &Shape, segments: usize) -> Option<Vec<[f64; 3]>> {
    let e = edge(shape).ok()?;
    let adaptor = BRepAdaptorCurve::with_edge(&e).ok()?;
    let first = adaptor.first_parameter().ok()?;
    let last = adaptor.last_parameter().ok()?;
    if !(first.is_finite()
        && last.is_finite()
        && (last - first).abs() > crate::tolerances::DIRECTION_TOL)
    {
        return None;
    }
    let steps = segments.max(2);
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = first + (last - first) * (i as f64 / steps as f64);
        let p = adaptor.value(t).ok()?;
        pts.push([p.x(), p.y(), p.z()]);
    }
    Some(pts)
}

fn solid_volume(shape: &Shape) -> Result<f64, String> {
    let mut props = GProps::default();
    BRepGProp::volume_properties(shape, &mut props, false, false, false)
        .map_err(|cause| format!("sculpt volume properties: {cause}"))?;
    let mass = props.mass();
    if !(mass.is_finite() && mass > 0.0) {
        return Err(format!(
            "sculpt solid volume {mass}: expected positive finite volume"
        ));
    }
    Ok(mass)
}

fn collect_native_shapes(
    surfaces: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<Vec<Shape>, String> {
    let mut shapes = Vec::with_capacity(surfaces.len());
    for surface in surfaces {
        shapes.push(surface.native_shape(history, document)?.clone());
    }
    Ok(shapes)
}

fn body_resolution(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(prism) => prism.certification.as_ref().map(|c| c.resolution),
        NamedSolid::Derived(derived) => derived.resolution(),
    }
}
