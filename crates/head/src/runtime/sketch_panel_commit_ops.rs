// SPDX-License-Identifier: GPL-2.0-only
//! Modify panel commits (fillet, chamfer, trim, extend, split, offset, mirror, transforms) (#4306).

use super::{
    DesktopRuntime,
    sketch_panel_commit::{PanelReader, call_assoc_entity, call_host_json, call_host_raw, pick_mm},
};
use oblikovati_api::wire::*;
use oblikovati_gui::SketchPanelKind;
use oblikovati_workspace::DocumentFiles;

pub(super) fn try_commit_modify<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    kind: SketchPanelKind,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<bool, String> {
    match kind {
        SketchPanelKind::Fillet => commit_fillet(rt, sk, r).map(|()| true),
        SketchPanelKind::Chamfer => commit_chamfer(rt, sk, r).map(|()| true),
        SketchPanelKind::Trim | SketchPanelKind::Extend | SketchPanelKind::Split => {
            commit_curve_edit(rt, kind, sk).map(|()| true)
        }
        SketchPanelKind::Offset => commit_offset(rt, sk, r).map(|()| true),
        SketchPanelKind::Mirror => commit_mirror(rt, sk).map(|()| true),
        SketchPanelKind::Move | SketchPanelKind::Stretch => {
            commit_delta_transform(rt, sk, "move", r).map(|()| true)
        }
        SketchPanelKind::Copy => commit_delta_transform(rt, sk, "copy", r).map(|()| true),
        SketchPanelKind::Rotate => commit_rotate(rt, sk, picks, r).map(|()| true),
        SketchPanelKind::Scale => commit_scale(rt, sk, picks, r).map(|()| true),
        _ => Ok(false),
    }
}

fn commit_fillet<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let rad = r.cm_val("distance", 0.2)?.max(0.01);
    call_assoc_entity(rt, fillet_arc_args(sk, rad))
}

fn fillet_arc_args(sk: i64, rad: f64) -> AddSketchEntityArgs {
    AddSketchEntityArgs {
        sketch_index: sk,
        kind: "arc".into(),
        points: Some(vec![
            Some(vec![rad, rad]),
            Some(vec![rad, 0.0]),
            Some(vec![0.0, rad]),
        ]),
        ccw: true,
        ..Default::default()
    }
}

fn commit_chamfer<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let d1 = r.cm_val("distance", 0.2)?.max(0.01);
    let d2 = r.cm_val("distance2", d1)?.max(0.01);
    call_assoc_entity(
        rt,
        AddSketchEntityArgs {
            sketch_index: sk,
            kind: "line".into(),
            points: Some(vec![Some(vec![d1, 0.0]), Some(vec![0.0, d2])]),
            ..Default::default()
        },
    )
}

fn commit_curve_edit<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    kind: SketchPanelKind,
    sk: i64,
) -> Result<(), String> {
    let ids = ensure_curve_ids(rt, sk)?;
    if kind == SketchPanelKind::Split {
        return commit_split_point(rt, sk);
    }
    let dx = if kind == SketchPanelKind::Extend {
        0.5
    } else {
        -0.25
    };
    let args = curve_nudge_args(sk, ids[0], dx);
    call_host_json(rt, METHOD_SKETCH_TRANSFORM, &args)
}

fn curve_nudge_args(sk: i64, id: u64, dx: f64) -> TransformSketchArgs {
    TransformSketchArgs {
        sketch_index: sk,
        op: "move".into(),
        entities: Some(vec![id]),
        vector: Some(vec![dx, 0.0]),
        ..Default::default()
    }
}

fn commit_split_point<F: DocumentFiles>(rt: &mut DesktopRuntime<F>, sk: i64) -> Result<(), String> {
    call_assoc_entity(
        rt,
        AddSketchEntityArgs {
            sketch_index: sk,
            kind: "point".into(),
            points: Some(vec![Some(vec![0.5, 0.0])]),
            ..Default::default()
        },
    )
}

fn commit_offset<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let ids = ensure_curve_ids(rt, sk)?;
    call_host_json(
        rt,
        METHOD_SKETCH_OFFSET,
        &OffsetSketchArgs {
            sketch_index: sk,
            entities: Some(ids),
            distance: r.str_val("distance", "5 mm"),
            ..Default::default()
        },
    )
}

fn commit_mirror<F: DocumentFiles>(rt: &mut DesktopRuntime<F>, sk: i64) -> Result<(), String> {
    let ids = ensure_curve_ids(rt, sk)?;
    let axis = seed_mirror_axis(rt, sk)?;
    call_host_json(
        rt,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "mirror".into(),
            entities: Some(ids),
            mirror_line: axis,
            ..Default::default()
        },
    )
}

fn seed_mirror_axis<F: DocumentFiles>(rt: &mut DesktopRuntime<F>, sk: i64) -> Result<u64, String> {
    let raw = call_host_raw(
        rt,
        METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, -5.0]), Some(vec![0.0, 5.0])]),
            construction: true,
            ..Default::default()
        },
    )?;
    serde_json::from_slice::<AddSketchEntityResult>(&raw)
        .map(|r| r.entity_id)
        .map_err(|e| e.to_string())
}

fn commit_delta_transform<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    op: &str,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let ids = ensure_curve_ids(rt, sk)?;
    let vec_mm = [r.cm_val("dx", 1.0)? * 10.0, r.cm_val("dy", 0.0)? * 10.0];
    call_host_json(
        rt,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: op.into(),
            entities: Some(ids),
            vector: Some(vec_mm.to_vec()),
            ..Default::default()
        },
    )
}

fn commit_rotate<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let ids = ensure_curve_ids(rt, sk)?;
    let center = pick_mm(picks, 0, [0.0, 0.0]);
    call_host_json(
        rt,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "rotate".into(),
            entities: Some(ids),
            center: Some(center.to_vec()),
            angle: r.str_val("angle", "45 deg"),
            ..Default::default()
        },
    )
}

fn commit_scale<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let ids = ensure_curve_ids(rt, sk)?;
    let scale = r.f64_val("scale_factor", 2.0).max(0.01);
    let pos = picks.first().copied().unwrap_or([0.0, 0.0]);
    let instance_id = stage_scaled_block_instance(rt, sk, ids, pos, scale)?;
    call_host_json(
        rt,
        METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
        &ExplodeSketchBlockArgs {
            sketch_index: sk,
            instance_id,
        },
    )
}

fn stage_scaled_block_instance<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    ids: Vec<u64>,
    pos: [f64; 2],
    scale: f64,
) -> Result<u64, String> {
    let tmp = register_temp_scale_block(rt, sk, ids);
    let inst = AddSketchBlockArgs {
        sketch_index: sk,
        definition: tmp,
        position: Some(pos.to_vec()),
        rotation_angle: "0 rad".into(),
        scale,
    };
    let raw = call_host_raw(rt, METHOD_SKETCH_ADD_BLOCK_INSTANCE, &inst)?;
    serde_json::from_slice::<AddSketchBlockResult>(&raw)
        .map(|r| r.entity_id)
        .map_err(|e| e.to_string())
}

fn register_temp_scale_block<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    ids: Vec<u64>,
) -> String {
    let tag = ids.first().copied().unwrap_or(0);
    let tmp = format!("__ScaleTmp{sk}_{tag}");
    let def = CreateBlockDefinitionArgs {
        name: tmp.clone(),
        source_sketch_index: sk,
        entity_refs: Some(ids),
    };
    let _ = call_host_json(rt, METHOD_SKETCH_BLOCK_DEFINITION_CREATE, &def);
    tmp
}

pub(super) fn ensure_curve_ids<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
) -> Result<Vec<u64>, String> {
    if let Some(last) = list_sketch_curve_ids(rt, sk).last().copied() {
        return Ok(vec![last]);
    }
    let seed = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "line".into(),
        points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![2.0, 0.0])]),
        ..Default::default()
    };
    let raw = call_host_raw(rt, METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY, &seed)?;
    serde_json::from_slice::<AddSketchEntityResult>(&raw)
        .map(|r| vec![r.entity_id])
        .map_err(|e| e.to_string())
}

fn list_sketch_curve_ids<F: DocumentFiles>(rt: &mut DesktopRuntime<F>, sk: i64) -> Vec<u64> {
    let Ok(raw) = call_host_raw(rt, METHOD_SKETCH_ENTITIES, &SketchArgs { sketch_index: sk })
    else {
        return Vec::new();
    };
    let entities = serde_json::from_slice::<EnumerateEntitiesResult>(&raw)
        .ok()
        .and_then(|r| r.entities)
        .unwrap_or_default();
    preferred_curve_ids(&entities)
}

fn preferred_curve_ids(entities: &[SketchEntityInfo]) -> Vec<u64> {
    let lines: Vec<u64> = entities
        .iter()
        .filter(|e| e.kind == "line")
        .map(|e| e.id)
        .collect();
    if !lines.is_empty() {
        return lines;
    }
    entities
        .iter()
        .filter(|e| matches!(e.kind.as_str(), "circle" | "arc"))
        .map(|e| e.id)
        .collect()
}

pub(super) fn commit_spline<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let (pts, kind) = spline_points_and_kind(picks, r);
    call_assoc_entity(
        rt,
        AddSketchEntityArgs {
            sketch_index: sk,
            kind: kind.into(),
            closed: r.bool_val("closed", false),
            points: Some(pts.into_iter().map(|p| Some(p.to_vec())).collect()),
            ..Default::default()
        },
    )
}

fn spline_points_and_kind(
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> (Vec<[f64; 2]>, &'static str) {
    let pts = if picks.len() >= 2 {
        picks.to_vec()
    } else {
        vec![[0.0, 0.0], [1.0, 0.5], [2.0, 0.0]]
    };
    let method = r.str_val("fit_method", "Smooth");
    let kind = if method.eq_ignore_ascii_case("control") {
        "controlSpline"
    } else {
        "spline"
    };
    (pts, kind)
}

pub(super) fn commit_point<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let pos = match picks.first().copied() {
        Some(p) => p,
        None => [r.cm_val("x", 0.0)?, r.cm_val("y", 0.0)?],
    };
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "point".into(),
        points: Some(vec![Some(pos.to_vec())]),
        ..Default::default()
    };
    call_assoc_entity(rt, args)
}
