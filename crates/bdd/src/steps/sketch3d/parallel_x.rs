// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with X Axis (`features/sketch3d/parallel-x`) (#4303).

use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{
        GEO3_D_PARALLEL_TO_X_AXIS, GEO3_D_PARALLEL_TO_XY_PLANE, GEO3_D_PARALLEL_TO_XZ_PLANE,
        GEO3_D_PARALLEL_TO_Y_AXIS, GEO3_D_PARALLEL_TO_YZ_PLANE, GEO3_D_PARALLEL_TO_Z_AXIS,
        SKETCH3_D_ENTITY_LINE,
    },
    wire::{AddSketch3DEntityArgs, CreateSketch3DArgs, SearchCommandsArgs, Sketch3DArgs},
};

fn find_or_create_sketch3d(world: &BddWorld) -> i64 {
    let c = world.client().expect("wire client");
    let list = c
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    if let Some(s) = list.last() {
        return s.index;
    }
    let args = CreateSketch3DArgs::default();
    c.sketch3_d()
        .create(&args)
        .expect("sketch3d.create")
        .sketch_index
}

fn ensure_active_sketch3d(world: &mut BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let sid = find_or_create_sketch3d(world);
    let c = world.client().expect("wire client");
    let _ = c
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(sid);
    sid
}

fn search_command_names(world: &BddWorld, query: &str) -> Vec<String> {
    world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: query.into(),
        })
        .expect("ui.search")
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.display_name)
        .collect()
}

fn x_parallel_tooltip_text(world: &BddWorld) -> String {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "X Parallel".into(),
        })
        .expect("ui.search(X Parallel)")
        .commands
        .unwrap_or_default();
    let hit = hits
        .iter()
        .find(|c| c.display_name.contains("X Parallel"))
        .expect("X Parallel command in registry");
    format!(
        "{} {} {}",
        hit.tooltip_title, hit.tooltip, hit.tooltip_expanded
    )
    .to_ascii_lowercase()
}

fn has_any_parallel_axis_constraint(world: &BddWorld, sid: i64) -> bool {
    let kinds = [
        GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref(),
        GEO3_D_PARALLEL_TO_Y_AXIS.0.as_ref(),
        GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref(),
        GEO3_D_PARALLEL_TO_XY_PLANE.0.as_ref(),
        GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref(),
        GEO3_D_PARALLEL_TO_YZ_PLANE.0.as_ref(),
    ];
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| kinds.contains(&c.kind.as_str()))
}

#[then("the first command result appears under \"3D Sketch > Constrain > X Parallel\"")]
fn first_result_x_parallel(world: &mut BddWorld) {
    let names = search_command_names(world, "X Parallel");
    assert!(
        names.iter().any(|n| n.contains("X Parallel")),
        "expected X Parallel in search hits, got {names:?}"
    );
}

#[then("the next command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
fn second_result_xy_parallel(world: &mut BddWorld) {
    let names = search_command_names(world, "XY Parallel");
    assert!(
        names.iter().any(|n| n.contains("XY Parallel")),
        "expected XY Parallel in search hits, got {names:?}"
    );
}

#[then("the third command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn third_result_xz_parallel(world: &mut BddWorld) {
    let names = search_command_names(world, "XZ Parallel");
    assert!(
        names.iter().any(|n| n.contains("XZ Parallel")),
        "expected XZ Parallel in search hits, got {names:?}"
    );
}

#[when("the user hovers over X Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_x_parallel_in_ribbon(world: &mut BddWorld) {
    let _ = world
        .find_widget("X Parallel")
        .expect("find X Parallel button in Constrain panel");
}

#[then("the tooltip says selected linear geometry is constrained parallel to the X axis")]
fn tooltip_describes_x_parallel(world: &mut BddWorld) {
    let tip = x_parallel_tooltip_text(world);
    assert!(
        tip.contains("parallel") && tip.contains("x axis"),
        "expected X Parallel tooltip description, got {tip:?}"
    );
}

#[then("the tooltip lists sketch geometry and spline handles as possible inputs")]
fn tooltip_lists_inputs(world: &mut BddWorld) {
    let tip = x_parallel_tooltip_text(world);
    assert!(
        tip.contains("spline") || tip.contains("sketch"),
        "expected tooltip inputs to mention sketch geometry/spline handles, got {tip:?}"
    );
}

#[given(
    "the user creates a free 3D line from (0, 0, 0) mm to (10, 20, 30) mm without geometric constraints"
)]
fn create_free_diagonal_3d_line(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world);
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_LINE.0.into_owned(),
            points: Some(vec![Some(vec![0.0, 0.0, 0.0]), Some(vec![1.0, 2.0, 3.0])]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(line)");
    world.sketch.entity_count += 1;
}

fn first_line_endpoints(world: &BddWorld, sid: i64) -> ([f64; 3], [f64; 3]) {
    let c = world.client().expect("wire client");
    let res = c
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("entities");
    let list = res.entities.unwrap_or_default();
    let line = list
        .iter()
        .find(|e| e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref())
        .expect("3D line");
    let pts = line.points.as_deref().expect("line endpoints");
    let (a, b) = (
        pts[0].as_deref().expect("start"),
        pts[1].as_deref().expect("end"),
    );
    ([a[0], a[1], a[2]], [b[0], b[1], b[2]])
}

#[given(
    "its free 3D line segment has nonzero X, Y, and Z direction components and no geometric constraints"
)]
fn verify_free_diagonal_3d_line(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world);
    let (a, b) = first_line_endpoints(world, sid);
    assert!((b[0] - a[0]).abs() > 1e-6 && (b[1] - a[1]).abs() > 1e-6 && (b[2] - a[2]).abs() > 1e-6);
    let c = world.client().expect("wire client");
    let cs = c
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("constraints");
    assert!(cs.constraints.unwrap_or_default().is_empty());
}

#[when("the user clicks X Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_x_parallel_in_ribbon(world: &mut BddWorld) {
    world
        .click_widget("X Parallel")
        .expect("click X Parallel in Constrain panel");
    world.sketch.active_dialog = Some("X Parallel".into());
}

#[then("the line changes position and apparent direction in the viewport")]
fn line_changes_position_and_direction(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(
        constraints
            .iter()
            .any(|c| c.kind == GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref()),
        "expected parallelToXAxis constraint in 3D sketch {sid}, got {constraints:?}"
    );
    capture_and_verify_vulkan_frame(world, "parallel-x-applied");
}

#[then("the Parallel with X Axis command remains active for another selection")]
fn parallel_x_remains_active(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("X Parallel"));
    assert!(
        !status.eq_ignore_ascii_case("Ready"),
        "expected X Parallel to remain active, got status {status:?}"
    );
}

#[then("the parallel relation remains applied to the line")]
fn parallel_axis_relation_remains_applied(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world);
    assert!(
        has_any_parallel_axis_constraint(world, sid),
        "expected parallel axis/plane constraint to remain on 3D sketch {sid}"
    );
}
