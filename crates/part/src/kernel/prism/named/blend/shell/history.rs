// SPDX-License-Identifier: GPL-2.0-only
//! Composed two-step offset history tracking for Shell Both direction (#4106).
use super::super::BlendHistoryRecord;
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkoffset::brep_offset::BRepOffsetMakeOffset;

pub(super) fn composed_offset_history(
    first: &mut BRepOffsetMakeOffset,
    second: &mut BRepOffsetMakeOffset,
    sources: &[(Vec<u8>, Shape)],
) -> Result<Vec<BlendHistoryRecord>, String> {
    sources
        .iter()
        .map(|(name, source)| composed_record_for_source(first, second, name, source))
        .collect()
}

fn composed_record_for_source(
    first: &mut BRepOffsetMakeOffset,
    second: &mut BRepOffsetMakeOffset,
    name: &[u8],
    source: &Shape,
) -> Result<BlendHistoryRecord, String> {
    let (mid, del1) = first_step_intermediates(first, source)?;
    let (generated, modified, any_del) =
        collect_second_step_outputs(second, &mid, source.shape_type().ok(), del1)?;
    let deleted = any_del && generated.is_empty() && modified.is_empty();
    Ok(BlendHistoryRecord {
        name: name.to_vec(),
        source: source.clone(),
        generated,
        modified,
        deleted,
        transient: false,
    })
}

fn collect_second_step_outputs(
    second: &mut BRepOffsetMakeOffset,
    intermediates: &[Shape],
    source_type: Option<ShapeEnum>,
    first_deleted: bool,
) -> Result<(Vec<Shape>, Vec<Shape>, bool), String> {
    let (mut generated, mut modified, mut any_del) = (Vec::new(), Vec::new(), first_deleted);
    for item in intermediates {
        any_del |= apply_second_step(second, item, source_type, &mut generated, &mut modified)?;
    }
    Ok((generated, modified, any_del))
}

fn first_step_intermediates(
    first: &mut BRepOffsetMakeOffset,
    source: &Shape,
) -> Result<(Vec<Shape>, bool), String> {
    let mid_mod = super::shape_list_vec(first.modified(source))?;
    let mid_gen = super::shape_list_vec(first.generated(source))?;
    let first_deleted = first.is_deleted(source).map_err(|c| c.to_string())?;
    let mut intermediates = Vec::new();
    for shape in mid_mod.iter().chain(&mid_gen) {
        push_unique_shape(&mut intermediates, shape);
    }
    fallback_offset_images(first, source, first_deleted, &mut intermediates);
    Ok((intermediates, first_deleted))
}

fn fallback_offset_images(
    first: &BRepOffsetMakeOffset,
    source: &Shape,
    first_deleted: bool,
    out: &mut Vec<Shape>,
) {
    if out.is_empty() && first.offset_faces_from_shapes().has_image(source) {
        for shape in first.offset_faces_from_shapes().last_image(source) {
            push_unique_shape(out, &shape);
        }
    }
    if out.is_empty() && first.offset_edges_from_shapes().has_image(source) {
        for shape in first.offset_edges_from_shapes().last_image(source) {
            push_unique_shape(out, &shape);
        }
    }
    if out.is_empty() && !first_deleted {
        out.push(source.clone());
    }
}

fn apply_second_step(
    second: &mut BRepOffsetMakeOffset,
    item: &Shape,
    source_type: Option<ShapeEnum>,
    generated: &mut Vec<Shape>,
    modified: &mut Vec<Shape>,
) -> Result<bool, String> {
    let second_gen = super::shape_list_vec(second.generated(item))?;
    let second_mod = super::shape_list_vec(second.modified(item))?;
    let second_del = second.is_deleted(item).map_err(|c| c.to_string())?;
    for shape in &second_gen {
        push_unique_shape(generated, shape);
    }
    let same_kind = source_type.is_some() && item.shape_type().ok() == source_type;
    let target = if same_kind { modified } else { generated };
    append_step_outputs(target, &second_mod, item, second_del);
    Ok(second_del)
}

fn append_step_outputs(target: &mut Vec<Shape>, second_mod: &[Shape], item: &Shape, deleted: bool) {
    if !second_mod.is_empty() {
        for shape in second_mod {
            push_unique_shape(target, shape);
        }
    } else if !deleted {
        push_unique_shape(target, item);
    }
}

fn push_unique_shape(out: &mut Vec<Shape>, candidate: &Shape) {
    if !out.iter().any(|existing| existing.is_same(candidate)) {
        out.push(candidate.clone());
    }
}
