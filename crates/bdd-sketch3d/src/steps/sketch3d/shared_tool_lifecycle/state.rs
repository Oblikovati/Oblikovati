// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for `sketch3d/shared-tool-lifecycle` (#4303),
//! delegating core operations to [`crate::steps::sketch3d::shared_live`].

use crate::steps::shell::open_pinned_in_live_window;
use crate::steps::sketch3d::shared_live::{
    active_sketch3d_index, add_constraint_3d_live, add_entity_3d, add_line_3d,
    assert_accessible_contains, create_and_edit_sketch3d, ensure_active_sketch3d, list_sketches3d,
    right_click_viewport_offset as shared_rclick, sketch3d_entities,
};
use crate::world::BddWorld;
use oblikovati_api::types::{
    DIM3_D_LINE_LENGTH, GEO3_D_COINCIDENT, GEO3_D_PARALLEL_TO_X_AXIS, GEO3_D_PARALLEL_TO_Z_AXIS,
    SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE, SKETCH3_D_ENTITY_POINT,
};
use oblikovati_api::wire::{
    AddSketch3DDimensionArgs, AddSketchEntityArgs, CreateSketchArgs, Sketch3DArgs, SketchArgs,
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
    list_sketches3d(world).len()
}

pub(super) fn any_sketch3d_editing(world: &BddWorld) -> bool {
    list_sketches3d(world).iter().any(|s| s.editing)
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
    add_constraint_3d_live(world, sid, kind, entities);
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
    let pts = Some(vec![
        Some(vec![0.0, 2.0, 2.0]),
        Some(vec![2.0, 4.0, 2.0]),
        Some(vec![4.0, 2.0, 2.0]),
    ]);
    add_entity_3d(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref(), pts, false).entity_id
}

pub(super) fn add_point_3d(world: &BddWorld, sid: i64, pt: [f64; 3]) -> u64 {
    let pts = Some(vec![Some(pt.to_vec())]);
    add_entity_3d(world, sid, SKETCH3_D_ENTITY_POINT.0.as_ref(), pts, false).entity_id
}

pub(super) fn add_cv_spline_3d(world: &BddWorld, sid: i64) -> u64 {
    let pts = Some(vec![
        Some(vec![-2.0, 0.0, 1.0]),
        Some(vec![0.0, 2.0, 2.0]),
        Some(vec![2.0, 0.0, 2.0]),
        Some(vec![4.0, 2.0, 1.0]),
    ]);
    add_entity_3d(
        world,
        sid,
        SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref(),
        pts,
        false,
    )
    .entity_id
}

pub(super) fn create_planar_sketch_with_shape(world: &mut BddWorld, kind: &str) -> i64 {
    let client = world.client().expect("wire client");
    let args = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let created = client.sketch().create(&args).expect("sketch.create(xy)");
    let sid = created.sketch_index;
    for args in planar_shape(sid, kind) {
        let added = client.sketch().add_entity(&args);
        added.unwrap_or_else(|cause| panic!("sketch.addEntity({kind}): {cause}"));
    }
    // An open planar sketch keeps its marks and its commands in the window.
    let done = client.sketch().exit_edit(&SketchArgs { sketch_index: sid });
    done.expect("sketch.exitEdit");
    sid
}

fn planar_shape(sketch_index: i64, kind: &str) -> Vec<AddSketchEntityArgs> {
    match kind {
        "circle" => vec![planar_circle_args(sketch_index)],
        "ellipse" => vec![planar_ellipse_args(sketch_index)],
        "rectangle" => planar_rectangle(sketch_index),
        "crossed rectangle" => {
            let crossing = planar_line(sketch_index, [[-3.0, 0.0], [-1.0, 0.0]]);
            [planar_rectangle(sketch_index), vec![crossing]].concat()
        }
        other => panic!("planar shape {other:?}: expected a circle, an ellipse or a rectangle"),
    }
}

/// The four edges of a square of 40 mm; the lower edge is the first one.
fn planar_rectangle(sketch_index: i64) -> Vec<AddSketchEntityArgs> {
    let corners = [[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]];
    (0..4)
        .map(|side| planar_line(sketch_index, [corners[side], corners[(side + 1) % 4]]))
        .collect()
}

fn planar_line(sketch_index: i64, ends: [[f64; 2]; 2]) -> AddSketchEntityArgs {
    AddSketchEntityArgs {
        sketch_index,
        kind: "line".into(),
        points: Some(ends.map(|at| Some(at.to_vec())).to_vec()),
        ..Default::default()
    }
}

fn planar_circle_args(sketch_index: i64) -> AddSketchEntityArgs {
    AddSketchEntityArgs {
        sketch_index,
        kind: "circle".into(),
        points: Some(vec![Some(vec![0.0, 0.0])]),
        radius: "20 mm".into(),
        ..Default::default()
    }
}

fn planar_ellipse_args(sketch_index: i64) -> AddSketchEntityArgs {
    AddSketchEntityArgs {
        sketch_index,
        kind: "ellipse".into(),
        points: Some(vec![Some(vec![0.0, 0.0])]),
        axis: Some(vec![1.0, 0.0]),
        major_radius: "30 mm".into(),
        minor_radius: "15 mm".into(),
        ..Default::default()
    }
}

pub(super) fn toggle_constraints_key(world: &mut BddWorld, show: bool) {
    let key = if show { "F8" } else { "F9" };
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap {key}: {e}"));
}

pub(super) fn right_click_viewport_offset(world: &mut BddWorld, dx: i16, dy: i16) {
    shared_rclick(world, dx, dy);
}

pub(super) fn assert_menu_has(world: &BddWorld, item: &str) {
    assert_accessible_contains(world, item);
}

pub(super) fn assert_menu_absent(world: &BddWorld, item: &str) {
    let nodes = world.query_widgets().expect("query accessible widgets");
    let present = nodes.iter().any(|n| {
        matches!(n.role.as_str(), "list item" | "check box") && n.name.eq_ignore_ascii_case(item)
    });
    assert!(
        !present,
        "expected context menu item {item:?} to be absent, got {nodes:?}"
    );
}
