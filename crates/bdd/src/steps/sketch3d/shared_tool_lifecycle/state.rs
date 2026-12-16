// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for `sketch3d/shared-tool-lifecycle` (#4303).

use crate::{
    steps::{
        shell::open_pinned_in_live_window,
        sketch3d::shared_live::{
            accessible_text, active_sketch3d_index, add_line_3d, assert_accessible_contains,
            create_and_edit_sketch3d, ensure_active_sketch3d, sketch3d_entities,
        },
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::{
        DIM3_D_LINE_LENGTH, GEO3_D_COINCIDENT, GEO3_D_PARALLEL_TO_X_AXIS,
        GEO3_D_PARALLEL_TO_Z_AXIS, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE,
        SKETCH3_D_ENTITY_POINT,
    },
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DDimensionArgs, AddSketch3DEntityArgs,
        AddSketchEntityArgs, CreateSketchArgs, Sketch3DArgs,
    },
};

pub(super) const BLANK_PART_FIXTURE: &str = "fixtures/cad/blank-metric-part.opd";

pub(super) fn open_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
}

pub(super) fn start_3d_sketch(world: &mut BddWorld, name: &str) -> i64 {
    create_and_edit_sketch3d(world, name)
}

pub(super) fn finish_3d_sketch(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .exit_edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.exitEdit");
    world.sketch.active_sketch3d_id = None;
}

pub(super) fn edit_3d_sketch(world: &mut BddWorld, name: &str) -> i64 {
    ensure_active_sketch3d(world, Some(name))
}

pub(super) fn sketch3d_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
        .len()
}

pub(super) fn any_sketch3d_editing(world: &BddWorld) -> bool {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
        .iter()
        .any(|s| s.editing)
}

pub(super) fn setup_two_segments(world: &mut BddWorld, has_axis1: bool, has_axis2: bool) {
    let sid = ensure_active_sketch3d(world, None);
    let l1 = add_line_3d(world, sid, [0.0, 0.0, 0.0], [3.0, 0.0, 0.0], false);
    let l2 = add_line_3d(world, sid, [3.0, 0.0, 0.0], [3.0, 0.0, 3.0], false);
    if has_axis1 {
        add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_X_AXIS.0, vec![l1]);
    }
    if has_axis2 {
        add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_Z_AXIS.0, vec![l2]);
    }
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

pub(super) fn add_constraint_3d(world: &BddWorld, sid: i64, kind: &str, entities: Vec<u64>) {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: sid,
            kind: kind.into(),
            entities: Some(entities),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("sketch3d.addConstraint({kind}): {e}"));
}

pub(super) fn add_coincident_3d(world: &BddWorld, sid: i64, e1: u64, e2: u64) {
    add_constraint_3d(world, sid, &GEO3_D_COINCIDENT.0, vec![e1, e2]);
}

pub(super) fn add_length_dim(world: &BddWorld) {
    let sid = active_sketch3d_index(world);
    let entities = sketch3d_entities(world, sid);
    let line = entities
        .iter()
        .find(|e| e.kind == "line")
        .expect("expected line entity for length dimension");
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_dimension(&AddSketch3DDimensionArgs {
            sketch_index: sid,
            kind: DIM3_D_LINE_LENGTH.0.into_owned(),
            entities: Some(vec![line.id]),
            expression: "30 mm".into(),
            ..Default::default()
        })
        .expect("sketch3d.addDimension(lineLength)");
}

pub(super) fn add_arc_3d(world: &BddWorld, sid: i64) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_ARC.0.into_owned(),
            points: Some(vec![
                Some(vec![0.0, 2.0, 2.0]),
                Some(vec![2.0, 4.0, 2.0]),
                Some(vec![4.0, 2.0, 2.0]),
            ]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(arc)")
        .entity_id
}

pub(super) fn add_point_3d(world: &BddWorld, sid: i64, pt: [f64; 3]) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_POINT.0.into_owned(),
            points: Some(vec![Some(pt.to_vec())]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(point)")
        .entity_id
}

pub(super) fn add_cv_spline_3d(world: &BddWorld, sid: i64) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.into_owned(),
            points: Some(vec![
                Some(vec![-2.0, 0.0, 1.0]),
                Some(vec![0.0, 2.0, 2.0]),
                Some(vec![2.0, 0.0, 2.0]),
                Some(vec![4.0, 2.0, 1.0]),
            ]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(controlPointSpline)")
        .entity_id
}

pub(super) fn create_planar_sketch_with_shape(world: &mut BddWorld, kind: &str) -> i64 {
    let client = world.client().expect("wire client");
    let sid = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    let pts = match kind {
        "circle" => vec![Some(vec![0.0, 0.0]), Some(vec![2.0, 0.0])],
        "ellipse" => vec![
            Some(vec![0.0, 0.0]),
            Some(vec![3.0, 0.0]),
            Some(vec![0.0, 1.5]),
        ],
        _ => vec![Some(vec![-2.0, -2.0]), Some(vec![2.0, 2.0])],
    };
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: kind.into(),
            points: Some(pts),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("sketch.addEntity({kind}): {e}"));
    sid
}

pub(super) fn toggle_constraints_key(world: &mut BddWorld, show: bool) {
    let key = if show { "F8" } else { "F9" };
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap {key}: {e}"));
}

pub(super) fn right_click_viewport_offset(world: &mut BddWorld, dx: i16, dy: i16) {
    let win = world.shell.os_window.clone().expect("live OS window");
    let [cx, cy] = win.center();
    world
        .right_click_at([cx + dx, cy + dy])
        .expect("viewport X11 right-click");
}

pub(super) fn assert_menu_has(world: &BddWorld, item: &str) {
    assert_accessible_contains(world, item);
}

pub(super) fn assert_menu_absent(world: &BddWorld, item: &str) {
    let text = accessible_text(world);
    assert!(
        !text.to_lowercase().contains(&item.to_lowercase()),
        "expected {item:?} absent from AccessKit UI text"
    );
}
