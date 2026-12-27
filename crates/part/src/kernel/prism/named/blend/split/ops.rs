// SPDX-License-Identifier: GPL-2.0-only
//! Face/solid splitting execution and splitter history collection (#3918).
use super::super::{
    BlendCandidate, BlendHistoryRecord, DocumentEditHistory,
    split_tool::{BuiltSplitTool, build_section_edges},
};
use super::{
    BlendInputMeta, collect_all_subshapes, collect_entities, named_face_source,
    signed_center_distance, solid_from_shells, validate_solid,
};
use crate::{
    feature::split::{ResolvedSplitTarget, SplitKeepSide},
    identity::DerivedReferenceName,
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISplitter;
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

pub(super) fn build_face_split_candidate(
    copied_body: &Shape,
    sources: Vec<(Vec<u8>, Shape)>,
    input: BlendInputMeta,
    history: &DocumentEditHistory,
    built_tool: &BuiltSplitTool,
    target: &ResolvedSplitTarget,
) -> Result<BlendCandidate, String> {
    let shells = collect_entities(copied_body, ShapeEnum::Shell)?;
    if shells.is_empty() {
        return Err("split faces: expected at least one shell in target solid".into());
    }
    let tool_shapes = resolve_face_split_tools(&sources, built_tool, target)?;
    let splitter = run_splitter_op(&shells, &tool_shapes, "split faces")?;
    let solid = assemble_split_face_solid(&splitter, copied_body)?;
    let records = splitter_history(&splitter, &sources, &solid, None)?;
    Ok(input.to_candidate(solid, records, history))
}

fn resolve_face_split_tools(
    sources: &[(Vec<u8>, Shape)],
    built_tool: &BuiltSplitTool,
    target: &ResolvedSplitTarget,
) -> Result<Vec<Shape>, String> {
    match target {
        ResolvedSplitTarget::AllFaces => Ok(vec![built_tool.surface.clone()]),
        ResolvedSplitTarget::Faces(keys) => {
            let selected: Vec<Shape> = keys
                .iter()
                .map(|k| named_face_source(sources, k).cloned())
                .collect::<Result<_, _>>()?;
            build_section_edges(&selected, &built_tool.surface)
        }
        ResolvedSplitTarget::Solid => {
            Err("split faces: expected face targets, got solid target".into())
        }
    }
}

fn assemble_split_face_solid(
    splitter: &BRepAlgoAPISplitter,
    copied_body: &Shape,
) -> Result<Shape, String> {
    let split_shells = collect_entities(splitter.shape(), ShapeEnum::Shell)?;
    if split_shells.is_empty() {
        return Err("split faces: expected split shell output".into());
    }
    let solid = solid_from_shells(&split_shells)?;
    validate_solid(&solid, "split faces")?;
    verify_face_split_invariants(copied_body, &solid)?;
    Ok(solid)
}

fn verify_face_split_invariants(copied_body: &Shape, solid: &Shape) -> Result<(), String> {
    let before =
        crate::kernel::checked_shape::analytic_properties(copied_body, "split faces input")
            .map_err(|c| c.to_string())?;
    let after = crate::kernel::checked_shape::analytic_properties(solid, "split faces result")
        .map_err(|c| c.to_string())?;
    if (after.volume - before.volume).abs() > 1e-4 * before.volume.abs().max(1.0) {
        return Err(format!(
            "split faces volume {} from {}: expected unchanged solid volume",
            after.volume, before.volume
        ));
    }
    verify_face_split_added_topology(copied_body, solid)
}

fn verify_face_split_added_topology(copied_body: &Shape, solid: &Shape) -> Result<(), String> {
    let before_edges = collect_entities(copied_body, ShapeEnum::Edge)?.len();
    let after_edges = collect_entities(solid, ShapeEnum::Edge)?.len();
    let before_faces = collect_entities(copied_body, ShapeEnum::Face)?.len();
    let after_faces = collect_entities(solid, ShapeEnum::Face)?.len();
    if after_faces <= before_faces && after_edges <= before_edges {
        return Err(format!(
            "split faces: tool did not split any selected face (faces {before_faces}->{after_faces}, edges {before_edges}->{after_edges})"
        ));
    }
    Ok(())
}

pub(super) fn build_solid_split_candidates(
    body: &Shape,
    sources: Vec<(Vec<u8>, Shape)>,
    input: BlendInputMeta,
    history: &DocumentEditHistory,
    tool: &BuiltSplitTool,
    keep_side: SplitKeepSide,
) -> Result<Vec<BlendCandidate>, String> {
    let (args, tools) = (
        std::slice::from_ref(body),
        std::slice::from_ref(&tool.surface),
    );
    let splitter = run_splitter_op(args, tools, "split solid")?;
    let kept = extract_and_select_halves(&splitter, body, tool, keep_side)?;
    let cap_name = split_tool_cap_name(&input)?;
    let cap = Some((cap_name.as_slice(), &tool.surface));
    build_kept_candidates(&splitter, &sources, &input, history, cap, kept)
}

fn build_kept_candidates(
    splitter: &BRepAlgoAPISplitter,
    sources: &[(Vec<u8>, Shape)],
    input: &BlendInputMeta,
    history: &DocumentEditHistory,
    cap: Option<(&[u8], &Shape)>,
    kept: Vec<Shape>,
) -> Result<Vec<BlendCandidate>, String> {
    kept.into_iter()
        .map(|s| {
            let records = splitter_history(splitter, sources, &s, cap)?;
            Ok(input.to_candidate(s, records, history))
        })
        .collect()
}

fn split_tool_cap_name(input: &BlendInputMeta) -> Result<Vec<u8>, String> {
    DerivedReferenceName::new(
        input.document,
        input.feature.0,
        1,
        "split-tool",
        std::slice::from_ref(&input.body_parent),
    )?
    .encode()
}

fn extract_and_select_halves(
    splitter: &BRepAlgoAPISplitter,
    copied_body: &Shape,
    built_tool: &BuiltSplitTool,
    keep_side: SplitKeepSide,
) -> Result<Vec<Shape>, String> {
    let solids = collect_entities(splitter.shape(), ShapeEnum::Solid)?;
    if solids.len() != 2 {
        return Err(format!(
            "split solid produced {} solids: expected splitting plane to divide target into 2 solids",
            solids.len()
        ));
    }
    let (classified, total_vol) = classify_split_halves(solids, built_tool)?;
    check_split_volume_conservation(copied_body, total_vol)?;
    select_kept_halves(classified, keep_side)
}

fn select_kept_halves(
    mut classified: Vec<(f64, Shape)>,
    keep_side: SplitKeepSide,
) -> Result<Vec<Shape>, String> {
    classified.sort_by(|a, b| b.0.total_cmp(&a.0));
    let [(_, side_a), (_, side_b)] = <[_; 2]>::try_from(classified)
        .map_err(|_| "split solid: expected 2 classified halves".to_string())?;
    Ok(match keep_side {
        SplitKeepSide::Both => vec![side_a, side_b],
        SplitKeepSide::SideA => vec![side_a],
        SplitKeepSide::SideB => vec![side_b],
    })
}

fn classify_split_halves(
    solids: Vec<Shape>,
    built_tool: &BuiltSplitTool,
) -> Result<(Vec<(f64, Shape)>, f64), String> {
    let (mut classified, mut total_vol) = (Vec::with_capacity(2), 0.0);
    for solid in solids {
        total_vol += validated_half_volume(&solid)?;
        let d = signed_center_distance(&solid, built_tool.plane_origin, built_tool.plane_normal)?;
        classified.push((d, solid));
    }
    Ok((classified, total_vol))
}

fn validated_half_volume(solid: &Shape) -> Result<f64, String> {
    validate_solid(solid, "split solid")?;
    let props = crate::kernel::checked_shape::analytic_properties(solid, "split solid half")
        .map_err(|c| c.to_string())?;
    if !props.volume.is_finite() || props.volume <= 0.0 {
        return Err(format!(
            "split solid half volume {}: expected positive volume",
            props.volume
        ));
    }
    Ok(props.volume)
}

fn check_split_volume_conservation(copied_body: &Shape, total_vol: f64) -> Result<(), String> {
    let before =
        crate::kernel::checked_shape::analytic_properties(copied_body, "split solid input")
            .map_err(|c| c.to_string())?;
    if (total_vol - before.volume).abs() > 1e-4 * before.volume.abs().max(1.0) {
        return Err(format!(
            "split solid combined volume {total_vol} from {}: expected volume conservation",
            before.volume
        ));
    }
    Ok(())
}

fn run_splitter_op(
    arg_shapes: &[Shape],
    tool_shapes: &[Shape],
    label: &str,
) -> Result<BRepAlgoAPISplitter, String> {
    let mut splitter = BRepAlgoAPISplitter::new();
    splitter.set_arguments(&shape_list(arg_shapes));
    splitter.set_tools(&shape_list(tool_shapes));
    splitter
        .build()
        .map_err(|c| format!("{label} build: {c}"))?;
    if !splitter.is_done() || splitter.has_errors() {
        return Err(format!(
            "{label}: BRepAlgoAPISplitter did not complete without errors"
        ));
    }
    Ok(splitter)
}

fn shape_list(shapes: &[Shape]) -> List<Shape> {
    let mut list = List::default();
    for s in shapes {
        list.append(s.clone());
    }
    list
}

fn splitter_history(
    splitter: &BRepAlgoAPISplitter,
    sources: &[(Vec<u8>, Shape)],
    solid: &Shape,
    tool_cap: Option<(&[u8], &Shape)>,
) -> Result<Vec<BlendHistoryRecord>, String> {
    let live = collect_all_subshapes(solid)?;
    let (mut records, mut claimed) = (Vec::with_capacity(sources.len() + 1), Vec::new());
    for (name, src) in sources {
        let rec = source_split_record(splitter, (name, src), &live, &mut claimed)?;
        records.push(rec);
    }
    if let Some((name, shape)) = tool_cap {
        records.push(tool_cap_record(solid, name, shape, &claimed)?);
    }
    Ok(records)
}

fn source_split_record(
    splitter: &BRepAlgoAPISplitter,
    (name, source): (&[u8], &Shape),
    live: &[Shape],
    claimed: &mut Vec<Shape>,
) -> Result<BlendHistoryRecord, String> {
    let modified = filter_live(splitter.modified(source), live)?;
    let generated = filter_live(splitter.generated(source), live)?;
    let src_live = live.iter().any(|s| s.is_same(source));
    let present = src_live || !modified.is_empty() || !generated.is_empty();
    if present {
        claim_source_faces(source, src_live, &modified, &generated, claimed);
    }
    let deleted = !present || splitter.is_deleted(source).map_err(|c| c.to_string())?;
    Ok(new_history_record(
        name, source, generated, modified, deleted,
    ))
}

fn new_history_record(
    name: &[u8],
    source: &Shape,
    generated: Vec<Shape>,
    modified: Vec<Shape>,
    deleted: bool,
) -> BlendHistoryRecord {
    BlendHistoryRecord {
        name: name.to_vec(),
        source: source.clone(),
        generated,
        modified,
        deleted,
        transient: false,
    }
}

fn filter_live(
    shapes: Result<Vec<Shape>, martensite_tkernel::standard::Failure>,
    live: &[Shape],
) -> Result<Vec<Shape>, String> {
    Ok(shapes
        .map_err(|c| c.to_string())?
        .into_iter()
        .filter(|c| live.iter().any(|s| s.is_same(c)))
        .collect())
}

fn claim_source_faces(
    source: &Shape,
    source_live: bool,
    modified: &[Shape],
    generated: &[Shape],
    claimed: &mut Vec<Shape>,
) {
    if source_live && matches!(source.shape_type(), Ok(ShapeEnum::Face)) {
        claimed.push(source.clone());
    }
    for s in modified.iter().chain(generated) {
        if matches!(s.shape_type(), Ok(ShapeEnum::Face)) {
            claimed.push(s.clone());
        }
    }
}

fn tool_cap_record(
    result_solid: &Shape,
    tool_name: &[u8],
    tool_shape: &Shape,
    claimed_faces: &[Shape],
) -> Result<BlendHistoryRecord, String> {
    let all_faces = collect_entities(result_solid, ShapeEnum::Face)?;
    let cap_faces: Vec<Shape> = all_faces
        .into_iter()
        .filter(|face| !claimed_faces.iter().any(|c| c.is_same(face)))
        .collect();
    Ok(BlendHistoryRecord {
        name: tool_name.to_vec(),
        source: tool_shape.clone(),
        generated: cap_faces,
        modified: Vec::new(),
        deleted: false,
        transient: true,
    })
}
