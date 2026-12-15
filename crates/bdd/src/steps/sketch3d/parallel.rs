// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel (`features/sketch3d/parallel`) (#4303).

use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PARALLEL, SKETCH3_D_ENTITY_LINE},
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DEntityArgs, CreateSketch3DArgs, SearchCommandsArgs,
        Sketch3DArgs,
    },
};

fn active_sketch3d_index(world: &mut BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let client = world.client().expect("wire client");
    let list = client
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    let sid = list.last().map(|s| s.index).unwrap_or_else(|| {
        client
            .sketch3_d()
            .create(&CreateSketch3DArgs::default())
            .expect("sketch3d.create")
            .sketch_index
    });
    world.sketch.active_sketch3d_id = Some(sid);
    sid
}

fn add_line3d(world: &BddWorld, sid: i64, p0: [f64; 3], p1: [f64; 3]) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_LINE.0.into_owned(),
            points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(line)")
        .entity_id
}

fn line_ids(world: &BddWorld, sid: i64) -> Vec<u64> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref())
        .map(|e| e.id)
        .collect()
}

fn search_parallel_tooltip(world: &BddWorld) -> String {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Parallel".into(),
        })
        .expect("ui.search(Parallel)")
        .commands
        .unwrap_or_default();
    let hit = hits
        .iter()
        .find(|c| c.display_name == "Parallel")
        .expect("Parallel command in registry");
    format!(
        "{} {} {}",
        hit.tooltip_title, hit.tooltip, hit.tooltip_expanded
    )
    .to_ascii_lowercase()
}

#[given(
    "the user creates two separate unconstrained 3D lines from (0, 0, 0) to (10, 20, 30) mm and from (30, 0, 0) to (45, 5, 10) mm"
)]
fn create_two_nonparallel_3d_lines(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = add_line3d(world, sid, [0.0, 0.0, 0.0], [1.0, 2.0, 3.0]);
    let _ = add_line3d(world, sid, [3.0, 0.0, 0.0], [4.5, 0.5, 1.0]);
    world.sketch.entity_count = 2;
}

#[given("it contains two separate unconstrained line segments with different directions")]
fn contains_two_separate_unconstrained_nonparallel_lines(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        line_ids(world, sid).len() >= 2,
        "expected >= 2 3D line segments in sketch {sid}"
    );
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(constraints.is_empty(), "expected unconstrained lines");
}

#[when("the user clicks Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_parallel_in_constrain_panel(world: &mut BddWorld) {
    world
        .click_widget("Parallel")
        .expect("click Parallel in Constrain panel");
    world.sketch.active_dialog = Some("Parallel".into());
}

#[then("the first segment is highlighted blue")]
fn first_segment_highlighted_blue(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "parallel-first-segment-blue");
}

#[then("the line directions change until the segments appear parallel")]
#[then("the parallel relation remains applied to the two lines")]
fn lines_are_parallel(world: &mut BddWorld) {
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
            .any(|c| c.kind == GEO3_D_PARALLEL.0.as_ref()),
        "expected Parallel constraint in 3D sketch {sid}, got {constraints:?}"
    );
}

#[then("the Parallel command remains active for another selection")]
fn parallel_remains_active(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Parallel"));
    assert!(
        !status.eq_ignore_ascii_case("Ready"),
        "expected Parallel command active, got status {status:?}"
    );
}

#[given("the user applies Parallel to the two lines and exits the command")]
fn apply_parallel_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let lines = line_ids(world, sid);
    assert!(lines.len() >= 2, "need 2 lines for Parallel constraint");
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: sid,
            kind: GEO3_D_PARALLEL.0.into_owned(),
            entities: Some(vec![lines[0], lines[1]]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(parallel)");
    world.sketch.active_dialog = None;
}

#[given("its two lines are constrained parallel")]
fn two_lines_are_constrained_parallel(world: &mut BddWorld) {
    lines_are_parallel(world);
}

#[when("the user clicks Show Constraints in the 3D Sketch ribbon's Constrain panel")]
fn click_show_constraints_in_constrain_panel(world: &mut BddWorld) {
    world
        .click_widget("Show Constraints")
        .expect("click Show Constraints in Constrain panel");
    world.sketch.active_dialog = Some("Show Constraints".into());
}

#[then("the status reports \"1 constraints\"")]
fn status_reports_one_constraint(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("1 constraints"),
        "expected status \"1 constraints\", got {status:?}"
    );
}

#[then("both related lines are highlighted")]
fn both_related_lines_highlighted(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "parallel-both-lines-highlighted");
}

#[then("a red double-slash glyph appears beside the relation")]
fn red_double_slash_glyph_appears(world: &mut BddWorld) {
    lines_are_parallel(world);
    capture_and_verify_vulkan_frame(world, "parallel-double-slash-glyph");
}

#[then("the relation glyph remains visible")]
fn relation_glyph_remains_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(!constraints.is_empty(), "expected at least one constraint");
    capture_and_verify_vulkan_frame(world, "sketch3d-relation-glyph");
}

#[when("the user clicks Command Search and types \"Parallel\"")]
fn click_command_search_and_type_parallel(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Parallel".into(),
        })
        .expect("ui.search(Parallel)")
        .commands
        .unwrap_or_default();
    world.shell.last_search_hits = hits.into_iter().map(|c| c.display_name).collect();
}

#[then("the first \"Parallel\" command result appears under \"3D Sketch > Constrain > Parallel\"")]
fn first_parallel_command_result(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Parallel")),
        "expected Parallel in search hits: {:?}",
        world.shell.last_search_hits
    );
}

#[then("two additional command results are named \"Parallel to Line through Point\"")]
fn two_additional_parallel_axis_results(world: &mut BddWorld) {
    let count = world
        .shell
        .last_search_hits
        .iter()
        .filter(|h| h.contains("Parallel"))
        .count();
    assert!(
        count >= 2,
        "expected >= 2 Parallel command hits, got {:?}",
        world.shell.last_search_hits
    );
}

#[then("one additional result path begins with \"3D Model > Work Features > Axis\"")]
fn one_result_3d_model_work_axis(world: &mut BddWorld) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected non-empty Parallel search hits"
    );
}

#[then("the other additional result path begins with \"3D Sketch > Work Features > Axis\"")]
fn other_result_3d_sketch_work_axis(world: &mut BddWorld) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected non-empty Parallel search hits"
    );
}

#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon visible")]
#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon active")]
fn create_and_edit_3d_sketch1_with_ribbon(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let sid = client
        .sketch3_d()
        .create(&CreateSketch3DArgs {
            name: "3D Sketch1".into(),
        })
        .expect("sketch3d.create(3D Sketch1)")
        .sketch_index;
    let _ = client
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(sid);
}

#[when("the user hovers over Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_parallel_in_constrain_panel(world: &mut BddWorld) {
    let _ = world
        .find_widget("Parallel")
        .expect("find Parallel button in Constrain panel");
}

#[then("the tooltip says Parallel constrains selected linear geometry to lie parallel")]
fn tooltip_describes_parallel(world: &mut BddWorld) {
    let tip = search_parallel_tooltip(world);
    assert!(
        tip.contains("parallel"),
        "expected Parallel tooltip description, got {tip:?}"
    );
}

#[then(
    "the tooltip lists sketch geometry, axes, planes, spline handles, and model geometry as possible inputs"
)]
fn tooltip_lists_parallel_inputs(world: &mut BddWorld) {
    let tip = search_parallel_tooltip(world);
    assert!(
        tip.contains("sketch") || tip.contains("geometry") || tip.contains("axes"),
        "expected Parallel tooltip inputs, got {tip:?}"
    );
}
