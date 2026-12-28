// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC and OS input helpers for 2D Sketch constraint & DOF steps.

use crate::{mm_point, world::BddWorld};
use oblikovati_api::{
    types::{
        GEO_CONSTRAINT_COINCIDENT, GEO_CONSTRAINT_COLLINEAR, GEO_CONSTRAINT_CONCENTRIC,
        GEO_CONSTRAINT_EQUAL_LENGTH, GEO_CONSTRAINT_EQUAL_RADIUS, GEO_CONSTRAINT_FIX,
        GEO_CONSTRAINT_GROUND, GEO_CONSTRAINT_HORIZONTAL, GEO_CONSTRAINT_PARALLEL,
        GEO_CONSTRAINT_PERPENDICULAR, GEO_CONSTRAINT_SMOOTH, GEO_CONSTRAINT_SYMMETRY,
        GEO_CONSTRAINT_TANGENT, GEO_CONSTRAINT_VERTICAL, SketchInferenceScope,
    },
    wire::{
        AddConstraintArgs, AddSketchEntityArgs, AllConstraintGlyphsVisibilityArgs,
        ConstraintGlyphsVisibilityArgs, InferenceOptionsView, SketchArgs, SketchEntityInfo,
        SketchInferenceScopeView,
    },
};

pub(super) use super::super::shared::*;

pub(super) fn apply_constraint(world: &mut BddWorld, kind: &str, arity: usize) {
    let sid = ensure_active_sketch(world);
    let (wire_kind, picked) = resolve_constraint_targets(world, sid, kind, arity);
    world
        .client()
        .expect("wire client")
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sid,
            kind: wire_kind,
            entities: Some(picked),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("constrain.add({kind}) failed: {e}"));
    set_all_glyphs(world, true);
}

fn resolve_constraint_targets(
    world: &mut BddWorld,
    sid: i64,
    kind: &str,
    arity: usize,
) -> (String, Vec<u64>) {
    match kind {
        "coincident" => (
            GEO_CONSTRAINT_COINCIDENT.0.into_owned(),
            ensure_kind_ids(world, sid, &["point"], arity.max(2), seed_point_at),
        ),
        "fix" => (
            GEO_CONSTRAINT_FIX.0.into_owned(),
            ensure_kind_ids(world, sid, &["point", "circle"], 1, seed_point_at),
        ),
        "ground" => (
            GEO_CONSTRAINT_GROUND.0.into_owned(),
            ensure_any_ids(world, sid, arity.max(1)),
        ),
        "concentric" => (
            GEO_CONSTRAINT_CONCENTRIC.0.into_owned(),
            ensure_kind_ids(world, sid, &["circle", "arc", "ellipse"], 2, seed_circle_at),
        ),
        "tangent" => (
            GEO_CONSTRAINT_TANGENT.0.into_owned(),
            resolve_tangent_pair(world, sid),
        ),
        "smooth" => (
            GEO_CONSTRAINT_SMOOTH.0.into_owned(),
            resolve_smooth_pair(world, sid),
        ),
        "symmetric" | "symmetry" => (
            GEO_CONSTRAINT_SYMMETRY.0.into_owned(),
            resolve_symmetry_triple(world, sid),
        ),
        "equal" => resolve_equal_pair(world, sid),
        "horizontal" => (
            GEO_CONSTRAINT_HORIZONTAL.0.into_owned(),
            ensure_kind_ids(world, sid, &["line", "ellipse"], 1, seed_line_at),
        ),
        "vertical" => (
            GEO_CONSTRAINT_VERTICAL.0.into_owned(),
            ensure_kind_ids(world, sid, &["line", "ellipse"], 1, seed_line_at),
        ),
        "parallel" => (
            GEO_CONSTRAINT_PARALLEL.0.into_owned(),
            ensure_kind_ids(world, sid, &["line"], 2, seed_line_at),
        ),
        "perpendicular" => (
            GEO_CONSTRAINT_PERPENDICULAR.0.into_owned(),
            ensure_kind_ids(world, sid, &["line"], 2, seed_line_at),
        ),
        "collinear" => (
            GEO_CONSTRAINT_COLLINEAR.0.into_owned(),
            ensure_kind_ids(world, sid, &["line"], 2, seed_line_at),
        ),
        other => (other.into(), ensure_any_ids(world, sid, arity.max(1))),
    }
}

fn list_sketch_entities(world: &BddWorld, sid: i64) -> Vec<SketchEntityInfo> {
    world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default()
}

fn ensure_any_ids(world: &mut BddWorld, sid: i64, arity: usize) -> Vec<u64> {
    let mut ids: Vec<u64> = list_sketch_entities(world, sid)
        .into_iter()
        .map(|e| e.id)
        .collect();
    while ids.len() < arity {
        ids.push(seed_line_at(world, sid, ids.len()));
    }
    ids[ids.len() - arity..].to_vec()
}

fn ensure_kind_ids(
    world: &mut BddWorld,
    sid: i64,
    kinds: &[&str],
    count: usize,
    seeder: fn(&mut BddWorld, i64, usize) -> u64,
) -> Vec<u64> {
    let mut ids: Vec<u64> = list_sketch_entities(world, sid)
        .into_iter()
        .filter(|e| kinds.contains(&e.kind.as_str()))
        .map(|e| e.id)
        .collect();
    while ids.len() < count {
        ids.push(seeder(world, sid, ids.len()));
    }
    ids[ids.len() - count..].to_vec()
}

fn resolve_tangent_pair(world: &mut BddWorld, sid: i64) -> Vec<u64> {
    let entities = list_sketch_entities(world, sid);
    let curves: Vec<u64> = entities
        .iter()
        .filter(|e| matches!(e.kind.as_str(), "circle" | "arc" | "ellipse"))
        .map(|e| e.id)
        .collect();
    let lines: Vec<u64> = entities
        .iter()
        .filter(|e| e.kind == "line")
        .map(|e| e.id)
        .collect();
    if let (Some(&line), Some(&curve)) = (lines.last(), curves.last()) {
        return vec![line, curve];
    }
    if curves.len() >= 2 {
        return curves[curves.len() - 2..].to_vec();
    }
    let line = lines
        .last()
        .copied()
        .unwrap_or_else(|| seed_line_at(world, sid, 0));
    let curve = curves
        .last()
        .copied()
        .unwrap_or_else(|| seed_circle_at(world, sid, 1));
    vec![line, curve]
}

fn entity_endpoints(entity: &SketchEntityInfo) -> Vec<[f64; 2]> {
    let Some(pts) = entity.points.as_deref() else {
        return Vec::new();
    };
    let coords: Vec<[f64; 2]> = pts
        .iter()
        .flatten()
        .filter(|p| p.len() >= 2)
        .map(|p| [p[0], p[1]])
        .collect();
    match entity.kind.as_str() {
        "arc" if coords.len() >= 3 => vec![coords[1], coords[2]],
        "line" if coords.len() >= 2 => vec![coords[0], coords[1]],
        "spline" if coords.len() >= 2 => vec![coords[0], *coords.last().unwrap()],
        _ => Vec::new(),
    }
}

fn shares_endpoint(a: &SketchEntityInfo, b: &SketchEntityInfo) -> bool {
    let pa = entity_endpoints(a);
    let pb = entity_endpoints(b);
    pa.iter()
        .any(|u| pb.iter().any(|v| (u[0] - v[0]).hypot(u[1] - v[1]) < 1e-2))
}

pub(super) fn resolve_smooth_pair(world: &mut BddWorld, sid: i64) -> Vec<u64> {
    let entities = list_sketch_entities(world, sid);
    let splines: Vec<&SketchEntityInfo> =
        entities.iter().filter(|e| e.kind == "spline").collect();
    for (idx, a) in splines.iter().enumerate() {
        if let Some(b) = splines[idx + 1..].iter().find(|b| shares_endpoint(a, b)) {
            return vec![a.id, b.id];
        }
    }
    for kind in ["arc", "line"] {
        for spline in &splines {
            if let Some(other) = entities
                .iter()
                .find(|e| e.kind == kind && shares_endpoint(spline, e))
            {
                return vec![spline.id, other.id];
            }
        }
    }
    if splines.len() >= 2 {
        return vec![splines[splines.len() - 2].id, splines[splines.len() - 1].id];
    }
    let spline = splines
        .last()
        .map(|e| e.id)
        .unwrap_or_else(|| seed_spline_at(world, sid, 0));
    let other = entities
        .iter()
        .rev()
        .find(|e| e.id != spline && matches!(e.kind.as_str(), "spline" | "arc" | "line"))
        .map(|e| e.id)
        .unwrap_or_else(|| seed_line_at(world, sid, 1));
    vec![spline, other]
}

fn resolve_symmetry_triple(world: &mut BddWorld, sid: i64) -> Vec<u64> {
    let entities = list_sketch_entities(world, sid);
    let lines: Vec<u64> = entities
        .iter()
        .filter(|e| e.kind == "line")
        .map(|e| e.id)
        .collect();
    let circles: Vec<u64> = entities
        .iter()
        .filter(|e| matches!(e.kind.as_str(), "circle" | "arc"))
        .map(|e| e.id)
        .collect();
    if circles.len() >= 2 {
        let axis = lines
            .last()
            .copied()
            .unwrap_or_else(|| seed_line_at(world, sid, 2));
        return vec![circles[circles.len() - 2], circles[circles.len() - 1], axis];
    }
    ensure_kind_ids(world, sid, &["line"], 3, seed_line_at)
}

fn resolve_equal_pair(world: &mut BddWorld, sid: i64) -> (String, Vec<u64>) {
    let entities = list_sketch_entities(world, sid);
    let circular: Vec<u64> = entities
        .iter()
        .filter(|e| matches!(e.kind.as_str(), "circle" | "arc"))
        .map(|e| e.id)
        .collect();
    if circular.len() >= 2 {
        return (
            GEO_CONSTRAINT_EQUAL_RADIUS.0.into_owned(),
            circular[circular.len() - 2..].to_vec(),
        );
    }
    (
        GEO_CONSTRAINT_EQUAL_LENGTH.0.into_owned(),
        ensure_kind_ids(world, sid, &["line"], 2, seed_line_at),
    )
}

fn seed_line_at(world: &mut BddWorld, _sid: i64, idx: usize) -> u64 {
    let offset = idx as f64 * 5.0;
    seed_line(world, [offset, 0.0], [offset + 4.0, 2.0])
}

fn seed_point_at(world: &mut BddWorld, sid: i64, idx: usize) -> u64 {
    let offset = idx as f64 * 5.0;
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "point".into(),
            points: Some(vec![mm_point([offset, 2.0])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(point)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

fn seed_circle_at(world: &mut BddWorld, sid: i64, idx: usize) -> u64 {
    let offset = idx as f64 * 12.0;
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![mm_point([offset, 5.0])]),
            radius: "5 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(circle)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

fn seed_spline_at(world: &mut BddWorld, sid: i64, idx: usize) -> u64 {
    let offset = idx as f64 * 10.0;
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "spline".into(),
            points: Some(vec![
                mm_point([offset, 0.0]),
                mm_point([offset + 5.0, 4.0]),
                mm_point([offset + 10.0, 0.0]),
            ]),
            ..Default::default()
        })
        .expect("sketch.addEntity(spline)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

pub(super) fn set_all_glyphs(world: &mut BddWorld, visible: bool) {
    let sid = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .constrain()
        .set_all_glyphs_visible(&AllConstraintGlyphsVisibilityArgs {
            sketch_index: sid,
            visible,
        })
        .expect("constrain.setAllGlyphsVisible");
}

pub(super) fn set_inference_options(world: &mut BddWorld, infer: bool, constrain: bool) {
    ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .set_inference_options(&InferenceOptionsView {
            infer_enabled: infer,
            constrain_enabled: constrain,
            priority: String::new(),
        })
        .expect("sketch.setInferenceOptions");
}

pub(super) fn set_inference_scope(world: &mut BddWorld, scope: SketchInferenceScope) {
    let sid = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .set_inference_scope(&SketchInferenceScopeView {
            sketch_index: sid,
            scope,
            entities: Some(Vec::new()),
        })
        .expect("sketch.setInferenceScope");
}

pub(super) fn verify_glyphs_visible(world: &BddWorld, expected: bool) {
    let sid = active_sketch_index(world);
    let vis = world
        .client()
        .expect("wire client")
        .constrain()
        .glyph_visibility(&ConstraintGlyphsVisibilityArgs { sketch_index: sid })
        .expect("constrain.glyphVisibility");
    assert_eq!(
        vis.shown, expected,
        "expected constraint glyph visibility {expected}, got {}",
        vis.shown
    );
}

pub(super) fn ensure_fix_on_lines(world: &mut BddWorld) {
    let sid = ensure_active_sketch(world);
    let has_fix = world
        .client()
        .expect("wire client")
        .sketch()
        .constraints(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| {
            let lower = c.kind.to_ascii_lowercase();
            lower.contains("fix") || lower.contains("ground")
        });
    if !has_fix {
        let line_ids: Vec<u64> = list_sketch_entities(world, sid)
            .into_iter()
            .filter(|e| e.kind == "line")
            .map(|e| e.id)
            .collect();
        for id in line_ids {
            let _ = world
                .client()
                .expect("wire client")
                .constrain()
                .add(&AddConstraintArgs {
                    sketch_index: sid,
                    kind: GEO_CONSTRAINT_GROUND.0.into_owned(),
                    entities: Some(vec![id]),
                    ..Default::default()
                });
        }
    }
    set_all_glyphs(world, true);
}

pub(super) fn delete_last_constraint_kind(world: &mut BddWorld, kind_needles: &[&str]) {
    let sid = ensure_active_sketch(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch()
        .constraints(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraints")
        .constraints
        .unwrap_or_default();
    if let Some((idx, _)) = constraints.iter().enumerate().rev().find(|(_, c)| {
        let lower = c.kind.to_ascii_lowercase();
        kind_needles
            .iter()
            .any(|needle| lower.contains(&needle.to_ascii_lowercase()))
    }) {
        let _ = world.client().expect("wire client").constrain().delete(
            &oblikovati_api::wire::DeleteConstraintArgs {
                sketch_index: sid,
                constraint_index: idx as i64,
            },
        );
    }
    set_all_glyphs(world, false);
}

pub(super) fn free_point_pair(world: &BddWorld) -> [super::super::pick::Target; 2] {
    let points = super::super::dimensions_group::line_tool::free_points(world);
    assert!(
        points.len() >= 2,
        "expected at least 2 free points in sketch, got {}",
        points.len()
    );
    [points[0], points[1]]
}

pub(super) fn circle_pair(world: &BddWorld) -> [super::super::pick::Target; 2] {
    let sid = active_sketch_index(world);
    let targets: Vec<super::super::pick::Target> = list_sketch_entities(world, sid)
        .into_iter()
        .filter(|e| e.kind == "circle")
        .filter_map(circle_perimeter_target)
        .collect();
    assert!(
        targets.len() >= 2,
        "expected at least 2 circles in sketch, got {}",
        targets.len()
    );
    [targets[0], targets[1]]
}

pub(super) fn arc_and_circle(world: &BddWorld) -> [super::super::pick::Target; 2] {
    let sid = active_sketch_index(world);
    let entities = list_sketch_entities(world, sid);
    let circle = entities
        .iter()
        .find(|e| e.kind == "circle")
        .cloned()
        .and_then(circle_perimeter_target)
        .expect("expected a circle in sketch");
    [super::super::pick::Target::Arc, circle]
}

fn circle_perimeter_target(entity: SketchEntityInfo) -> Option<super::super::pick::Target> {
    let center = entity.points?.into_iter().flatten().next()?;
    if center.len() < 2 {
        return None;
    }
    let radius = entity.radius;
    Some(super::super::pick::Target::At([
        center[0] + radius,
        center[1],
    ]))
}
