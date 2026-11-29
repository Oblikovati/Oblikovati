// SPDX-License-Identifier: GPL-2.0-only
//! Detached B-rep Sculpt evaluation and intersection-curve preview (#3918).
use super::thicken_offset_chain::{collect_shapes, ensure_positive_solid};
use super::*;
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
use oblikovati_model::feature::{
    FeatureId,
    sculpt::{ResolvedSculpt, SculptOperation, SculptSurfaceSide},
};

/// Exact B-rep intersection curves computed for Sculpt live preview.
#[derive(Clone, Debug, PartialEq)]
pub struct SculptPreviewReport {
    pub section_polylines: Vec<Vec<[f64; 3]>>,
    pub curve_count: usize,
}

/// Compute exact B-rep intersection curves between `surfaces` and `target` (or pairwise) for preview.
/// Example: `preview_sculpt_curves(Some(solid), &[surface], history, document)?`.
pub fn preview_sculpt_curves(
    target: Option<&NamedSolid>,
    surfaces: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<SculptPreviewReport, String> {
    if surfaces.is_empty() {
        return Err("sculpt preview surfaces []: expected at least one bounding surface".into());
    }
    let surface_shapes = collect_native_shapes(surfaces, history, document)?;
    let mut section_polylines = Vec::new();
    if let Some(solid) = target {
        let solid_shape = solid.native_shape(history, document)?;
        for surf in &surface_shapes {
            let edges = section_edges(solid_shape, surf)?;
            for e in &edges {
                if let Some(poly) = sample_edge_polyline(e, 32) {
                    section_polylines.push(poly);
                }
            }
        }
    } else {
        for (i, first) in surface_shapes.iter().enumerate() {
            for second in surface_shapes.iter().skip(i + 1) {
                let edges = section_edges(first, second)?;
                for e in &edges {
                    if let Some(poly) = sample_edge_polyline(e, 32) {
                        section_polylines.push(poly);
                    }
                }
            }
        }
    }
    let curve_count = section_polylines.len();
    Ok(SculptPreviewReport {
        section_polylines,
        curve_count,
    })
}

/// Evaluate Sculpt in Martensite, returning `Ok(None)` for a completed empty removal result.
pub(in crate::prism::named) fn evaluate_sculpt_result(
    target: Option<&NamedSolid>,
    surfaces: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    input: &ResolvedSculpt,
) -> Result<Option<NamedSolid>, String> {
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
    let surface_shapes = collect_native_shapes(surfaces, history, document)?;
    let resolution = target
        .and_then(body_resolution)
        .or_else(|| surfaces.first().and_then(|s| body_resolution(s)));

    if input.operation == SculptOperation::NewSolid {
        let solid = build_new_solid_from_surfaces(&surface_shapes)?;
        let topology =
            BlendNamedTopology::from_derived(history, document, feature, solid, resolution)?;
        return Ok(Some(NamedSolid::Derived(Box::new(topology))));
    }

    let target_body = target.ok_or_else(|| {
        format!(
            "sculpt {} target None: expected an existing solid body",
            input.operation
        )
    })?;
    if target_body.is_surface() {
        return Err("sculpt target: expected a solid body, got an open surface body".into());
    }
    let target_shape = target_body.native_shape(history, document)?;

    let mut total_section_edges = 0usize;
    for surf in &surface_shapes {
        total_section_edges += section_edges(target_shape, surf)?.len();
    }
    if total_section_edges == 0 {
        return Err("sculpt: selected surfaces do not intersect the target solid".into());
    }

    let split_solids = split_target_solid(target_shape, &surface_shapes)?;
    let primary_side = input.sides[0];
    let kept_shape =
        select_sculpt_result_shape(target_shape, &split_solids, input.operation, primary_side)?;

    let Some(shape) = kept_shape else {
        return Ok(None);
    };
    let primary_body = target_body.body_reference_key(history, document)?.to_vec();
    let deleted = prior_subentity_keys(target_body, history, document, &primary_body)?;
    let topology = BlendNamedTopology::from_tagged_preserving_body(
        history,
        document,
        feature,
        "sculpt",
        primary_body,
        deleted,
        shape,
        resolution,
    )?;
    Ok(Some(NamedSolid::Derived(Box::new(topology))))
}

fn select_sculpt_result_shape(
    target_shape: &Shape,
    split_solids: &[Shape],
    operation: SculptOperation,
    side: SculptSurfaceSide,
) -> Result<Option<Shape>, String> {
    if split_solids.len() >= 2 {
        let mut ranked: Vec<(f64, Shape)> = Vec::with_capacity(split_solids.len());
        for solid in split_solids {
            let valid = ensure_positive_solid(solid.clone(), "sculpt sub-solid")?;
            let vol = solid_volume(&valid)?;
            ranked.push((vol, valid));
        }
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
        return match (operation, side) {
            (SculptOperation::Remove, SculptSurfaceSide::Both) => Ok(None),
            (SculptOperation::Remove, SculptSurfaceSide::Direction1) => {
                Ok(ranked.first().map(|(_, s)| s.clone()))
            }
            (SculptOperation::Remove, SculptSurfaceSide::Direction2) => {
                Ok(ranked.last().map(|(_, s)| s.clone()))
            }
            (SculptOperation::Fill, _) => Ok(ranked.last().map(|(_, s)| s.clone())),
            (SculptOperation::NewSolid, _) => unreachable!(),
        };
    }

    // Open surface intersects the solid without partitioning it into separate closed regions.
    match (operation, side) {
        (SculptOperation::Remove, SculptSurfaceSide::Direction1 | SculptSurfaceSide::Both) => {
            Ok(None)
        }
        (SculptOperation::Remove, SculptSurfaceSide::Direction2) | (SculptOperation::Fill, _) => {
            let mut copier = crate::checked_shape::copy_shape(target_shape, "sculpt target")
                .map_err(|cause| cause.to_string())?;
            let copied = copier.shape().map_err(|cause| cause.to_string())?.clone();
            Ok(Some(copied))
        }
        (SculptOperation::NewSolid, _) => unreachable!(),
    }
}

fn split_target_solid(target_shape: &Shape, surfaces: &[Shape]) -> Result<Vec<Shape>, String> {
    let mut splitter = BRepAlgoAPISplitter::new();
    let mut arguments = List::default();
    arguments.append(target_shape.clone());
    let mut tools = List::default();
    for surf in surfaces {
        tools.append(surf.clone());
    }
    splitter.set_arguments(&arguments);
    splitter.set_tools(&tools);
    if splitter.build().is_err() || !splitter.is_done() || splitter.has_errors() {
        return Ok(Vec::new());
    }
    let mut solids = Vec::new();
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(splitter.shape(), ShapeEnum::Solid, &mut map)
        .map_err(|cause| cause.to_string())?;
    for index in 1..=map.extent() {
        let s = map
            .find_key(index)
            .cloned()
            .map_err(|cause| cause.to_string())?;
        let analyzer = BRepCheckAnalyzer::new(&s, true, false, false)
            .map_err(|cause| format!("sculpt split check: {cause}"))?;
        if analyzer
            .is_valid()
            .map_err(|cause| format!("sculpt split validity: {cause}"))?
        {
            solids.push(s);
        }
    }
    Ok(solids)
}

fn build_new_solid_from_surfaces(surfaces: &[Shape]) -> Result<Shape, String> {
    let mut sewing = BRepBuilderAPISewing::new(1.0e-3, true, true, true, false);
    for shape in surfaces {
        for face in collect_shapes(shape, ShapeEnum::Face)? {
            sewing
                .add(&face)
                .map_err(|cause| format!("sculpt new solid sewing add: {cause}"))?;
        }
    }
    sewing
        .perform(&ProgressRange::default())
        .map_err(|cause| format!("sculpt new solid sewing: {cause}"))?;
    let sewed = sewing.sewed_shape().to_owned();
    if matches!(sewed.shape_type(), Ok(ShapeEnum::Solid)) {
        return ensure_positive_solid(sewed, "sculpt new solid");
    }
    let sh = shell(&sewed).map_err(|_| {
        "sculpt new solid: selected surfaces do not enclose a closed solid volume".to_string()
    })?;
    let maker = BRepBuilderAPIMakeSolid::from_shell(&sh).map_err(|cause| {
        format!("sculpt new solid: selected surfaces do not enclose a closed volume: {cause}")
    })?;
    let solid = maker
        .solid()
        .map_err(|cause| format!("sculpt new solid: {cause}"))?
        .into_shape();
    let analyzer = BRepCheckAnalyzer::new(&solid, true, false, false)
        .map_err(|cause| format!("sculpt new solid check: {cause}"))?;
    if !analyzer
        .is_valid()
        .map_err(|cause| format!("sculpt new solid validity: {cause}"))?
    {
        return Err("sculpt new solid: selected surfaces do not enclose a valid solid".into());
    }
    ensure_positive_solid(solid, "sculpt new solid")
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

fn sample_edge_polyline(shape: &Shape, segments: usize) -> Option<Vec<[f64; 3]>> {
    let e = edge(shape).ok()?;
    let adaptor = BRepAdaptorCurve::with_edge(&e).ok()?;
    let first = adaptor.first_parameter().ok()?;
    let last = adaptor.last_parameter().ok()?;
    if !(first.is_finite() && last.is_finite() && (last - first).abs() > 1.0e-9) {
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

fn prior_subentity_keys(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    primary_body: &[u8],
) -> Result<Vec<Vec<u8>>, String> {
    let mut keys = body.reference_keys(history, document)?;
    keys.extend(body.subentity_reference_keys(history, document)?);
    if let NamedSolid::Derived(derived) = body {
        keys.extend(derived.live_keys().iter().cloned());
        keys.extend(derived.deleted_keys().iter().cloned());
    }
    keys.retain(|key| key.as_slice() != primary_body);
    keys.sort();
    keys.dedup();
    Ok(keys)
}
