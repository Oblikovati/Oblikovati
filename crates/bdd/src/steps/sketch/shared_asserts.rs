// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated black-box wire and AccessKit assertions shared across all
//! 9 2D Sketch BDD step groups (#4306).

use super::shared::{active_sketch_index, ensure_active_sketch};
use crate::{a11y::find_widget_by_name, world::BddWorld};
use oblikovati_api::wire::{ConstraintGlyphsVisibilityArgs, SketchArgs, SketchEntityInfo};

// tol:spatial wire coordinates are cm; 1e-6 cm absorbs solver round-off on fixture points.
const POINT_TOL_CM: f64 = 1e-6;

pub(super) fn assert_widget_closed(world: &BddWorld, label: &str) {
    let closed = crate::wait::wait_for(std::time::Duration::from_secs(2), || {
        let nodes = world.query_widgets().ok()?;
        find_widget_by_name(&nodes, label).is_none().then_some(())
    });
    assert!(closed.is_some(), "expected widget {label:?} to be closed");
}

pub(super) fn assert_entities_present(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    let count = listed.entities.as_deref().map_or(0, <[_]>::len);
    assert!(count > 0, "expected sketch entities to be present");
}

pub(super) fn assert_sketch_healthy(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let info = client
        .sketch()
        .get(&SketchArgs { sketch_index: idx })
        .expect("sketch.get");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: idx })
        .expect("sketch.constraintStatus");
    assert!(info.healthy && status.dof >= 0, "expected healthy sketch");
}

pub(super) fn assert_status_ready(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let inter = client.interaction().state().expect("interaction.state");
    let status = client.status().text().expect("status.text");
    assert!(
        !inter.busy && !status.text.is_empty(),
        "expected an idle host with a status text, got busy={} and text {:?}",
        inter.busy,
        status.text
    );
}

pub(super) fn verify_entities_min(world: &mut BddWorld, min: usize) {
    let sid = ensure_active_sketch(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities");
    let count = entities.entities.as_ref().map_or(0, Vec::len);
    world.sketch.entity_count = count;
    assert!(
        count >= min,
        "expected at least {min} sketch entities, found {count}"
    );
}

pub(super) fn verify_sketch_status_ready(world: &mut BddWorld) {
    let _ = ensure_active_sketch(world);
    assert_status_ready(world);
}

pub(super) fn verify_dof_queried(world: &mut BddWorld, expected: Option<i64>) {
    let sid = ensure_active_sketch(world);
    let status = world
        .client()
        .expect("wire client")
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraintStatus");
    world.sketch.last_dof = Some(status.dof);
    if let Some(exp) = expected {
        assert_eq!(status.dof, exp, "expected DOF {exp}, got {}", status.dof);
    }
    assert!(
        status.dof >= 0,
        "expected non-negative DOF, got {}",
        status.dof
    );
}

pub(super) fn verify_undo_state(world: &mut BddWorld) {
    let _ = ensure_active_sketch(world);
    let state = world
        .client()
        .expect("wire client")
        .transactions()
        .state()
        .expect("transactions.state");
    assert!(
        state.can_undo || state.can_redo,
        "expected active undo or redo history after transaction step"
    );
}

pub(super) fn verify_dof_within_bound(world: &mut BddWorld, max_dof: usize) {
    let sid = ensure_active_sketch(world);
    let status = world
        .client()
        .expect("wire client")
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraintStatus");
    world.sketch.last_dof = Some(status.dof);
    assert!(
        status.dof >= 0 && (status.dof as usize) <= max_dof,
        "expected 0 <= DOF <= {max_dof}, got {}",
        status.dof
    );
}

pub(super) fn verify_sketch_glyphs_visible(world: &BddWorld, expected: bool) {
    let sid = active_sketch_index(world);
    let vis = world
        .client()
        .expect("wire client")
        .constrain()
        .glyph_visibility(&ConstraintGlyphsVisibilityArgs { sketch_index: sid })
        .expect("constrain.glyphVisibility");
    assert_eq!(
        vis.shown, expected,
        "expected sketch constraint glyph visibility {expected}, got {}",
        vis.shown
    );
}

/// Every entity `sketch.entities` reports for the active sketch.
pub(super) fn active_sketch_entities(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let idx = active_sketch_index(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default()
}

/// Assert the active sketch holds exactly `expected` entities of wire kind `kind`.
pub(super) fn assert_entity_kind_count(world: &BddWorld, kind: &str, expected: usize) {
    let entities = active_sketch_entities(world);
    let count = entities.iter().filter(|e| e.kind == kind).count();
    assert_eq!(
        count,
        expected,
        "expected {expected} {kind:?} entities, found {count} in {:?}",
        entities.iter().map(|e| e.kind.as_str()).collect::<Vec<_>>()
    );
}

/// Assert some entity point of the active sketch lies at `mm` (sketch coordinates, mm).
pub(super) fn assert_point_at_mm(world: &BddWorld, mm: [f64; 2]) {
    let target = [mm[0] / 10.0, mm[1] / 10.0];
    let points: Vec<[f64; 2]> = active_sketch_entities(world)
        .iter()
        .flat_map(entity_points_cm)
        .collect();
    assert!(
        points.iter().any(|p| distance(*p, target) <= POINT_TOL_CM),
        "expected a sketch point at {mm:?} mm, found {points:?} cm"
    );
}

/// `[x, y]` points (cm) an entity reports, skipping malformed rows.
pub(super) fn entity_points_cm(entity: &SketchEntityInfo) -> Vec<[f64; 2]> {
    entity
        .points
        .iter()
        .flatten()
        .flatten()
        .filter(|p| p.len() >= 2)
        .map(|p| [p[0], p[1]])
        .collect()
}

pub(super) fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Assert a spline exists whose first and last reported points are distinct.
pub(super) fn assert_open_spline_present(world: &BddWorld) {
    let splines: Vec<Vec<[f64; 2]>> = active_sketch_entities(world)
        .iter()
        .filter(|e| e.kind.to_ascii_lowercase().contains("spline"))
        .map(entity_points_cm)
        .collect();
    let open = splines.iter().any(|pts| match (pts.first(), pts.last()) {
        (Some(a), Some(b)) => pts.len() > 1 && distance(*a, *b) > POINT_TOL_CM,
        _ => false,
    });
    assert!(
        open,
        "expected a spline with separated endpoints, found {splines:?}"
    );
}

/// Assert the AccessKit widget `label` exists with the given checked state.
pub(super) fn assert_widget_checked(world: &BddWorld, label: &str, checked: bool) {
    let nodes = world.query_widgets().expect("query_widgets");
    let node = find_widget_by_name(&nodes, label)
        .unwrap_or_else(|| panic!("expected widget {label:?} to be present"));
    assert_eq!(node.checked, checked, "widget {label:?} checked state");
}

/// Assert the AccessKit widget `label` exists with the given enabled state.
pub(super) fn assert_widget_enabled(world: &BddWorld, label: &str, enabled: bool) {
    let nodes = world.query_widgets().expect("query_widgets");
    let node = find_widget_by_name(&nodes, label)
        .unwrap_or_else(|| panic!("expected widget {label:?} to be present"));
    assert_eq!(node.enabled, enabled, "widget {label:?} enabled state");
}
