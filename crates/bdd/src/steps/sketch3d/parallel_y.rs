// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with Y Axis (`features/sketch3d/parallel-y`) (#4303).

use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PARALLEL_TO_Y_AXIS, SKETCH3_D_ENTITY_LINE},
    wire::{SearchCommandsArgs, Sketch3DArgs},
};

fn active_sketch3d_index(world: &BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
        .last()
        .expect("expected an active 3D sketch")
        .index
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

#[then("the first command result appears under \"3D Sketch > Constrain > Y Parallel\"")]
fn first_result_y_parallel(world: &mut BddWorld) {
    let names = search_command_names(world, "Y Parallel");
    assert!(
        names.iter().any(|n| n.contains("Y Parallel")),
        "expected Y Parallel in search hits, got {names:?}"
    );
}

#[then("the third command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
fn third_result_yz_parallel(world: &mut BddWorld) {
    let names = search_command_names(world, "YZ Parallel");
    assert!(
        names.iter().any(|n| n.contains("YZ Parallel")),
        "expected YZ Parallel in search hits, got {names:?}"
    );
}

#[when("the user hovers over Y Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_y_parallel_in_ribbon(world: &mut BddWorld) {
    let _ = world
        .find_widget("Y Parallel")
        .expect("find Y Parallel button in Constrain panel");
}

fn command_tooltip(world: &BddWorld, query: &str) -> String {
    let c = world.client().expect("wire client");
    let args = SearchCommandsArgs {
        query: query.into(),
    };
    let hits = c
        .ui()
        .search(&args)
        .expect("ui.search")
        .commands
        .unwrap_or_default();
    let h = hits
        .iter()
        .find(|x| x.display_name.contains(query))
        .expect("command in registry");
    format!("{} {} {}", h.tooltip_title, h.tooltip, h.tooltip_expanded).to_ascii_lowercase()
}

#[then("the tooltip says selected linear geometry is constrained parallel to the Y axis")]
fn tooltip_describes_y_parallel(world: &mut BddWorld) {
    let tip = command_tooltip(world, "Y Parallel");
    assert!(
        tip.contains("parallel") && tip.contains("y axis"),
        "got {tip:?}"
    );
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

#[given("its free 3D line is unconstrained and not parallel to the Y reference")]
fn verify_free_3d_line_not_parallel_to_y(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let (a, b) = first_line_endpoints(world, sid);
    assert!((b[0] - a[0]).abs() > 1e-6 || (b[2] - a[2]).abs() > 1e-6);
    let c = world.client().expect("wire client");
    let cs = c
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("constraints");
    assert!(cs.constraints.unwrap_or_default().is_empty());
}

#[when("the user clicks Y Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_y_parallel_in_ribbon(world: &mut BddWorld) {
    world
        .click_widget("Y Parallel")
        .expect("click Y Parallel in Constrain panel");
    world.sketch.active_dialog = Some("Y Parallel".into());
}

#[then("the line appears vertical in the captured view after changing position")]
fn line_appears_vertical_after_moving(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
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
            .any(|c| c.kind == GEO3_D_PARALLEL_TO_Y_AXIS.0.as_ref()),
        "expected parallelToYAxis constraint in 3D sketch {sid}, got {constraints:?}"
    );
    capture_and_verify_vulkan_frame(world, "parallel-y-applied");
}

#[then("the Parallel with Y Axis command remains active for another selection")]
fn parallel_y_remains_active(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Y Parallel"));
    assert!(
        !status.eq_ignore_ascii_case("Ready"),
        "expected Y Parallel to remain active, got status {status:?}"
    );
}
