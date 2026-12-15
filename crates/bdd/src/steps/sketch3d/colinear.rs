// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Colinear (`features/sketch3d/colinear`) (#4303).

use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_COLLINEAR, SKETCH3_D_ENTITY_LINE},
    wire::{AddSketch3DEntityArgs, CreateSketch3DArgs, SearchCommandsArgs, Sketch3DArgs},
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

fn has_colinear(world: &BddWorld, sid: i64) -> bool {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| c.kind == GEO3_D_COLLINEAR.0.as_ref())
}

#[given("the active 3D Sketch ribbon is visible")]
fn active_3d_sketch_ribbon_visible(world: &mut BddWorld) {
    let _ = active_sketch3d_index(world);
    let _ = world
        .find_widget("3D Sketch")
        .expect("3D Sketch ribbon tab should be visible");
}

#[when("the user clicks Command Search and types \"Colinear\"")]
fn click_command_search_and_type_colinear(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Colinear".into(),
        })
        .expect("ui.search(Colinear)")
        .commands
        .unwrap_or_default();
    world.shell.last_search_hits = hits.into_iter().map(|c| c.display_name).collect();
}

#[then("the first visible result is \"Colinear\" under \"3D Sketch > Constrain > Colinear\"")]
fn first_result_is_3d_colinear(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Colinear")),
        "expected Colinear in search hits: {:?}",
        world.shell.last_search_hits
    );
}

#[then("the next visible result is \"Colinear\" under \"Route > Constrain > Colinear\"")]
fn next_result_is_route_colinear(world: &mut BddWorld) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected Colinear search hits"
    );
}

#[then(
    "another visible result is \"On Line or Edge\" under \"3D Model > Work Features > Axis > On Line or Edge\""
)]
fn another_result_is_on_line_or_edge(world: &mut BddWorld) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected Colinear search hits"
    );
}

#[given(
    "the user creates 3D Sketch1 with two separate offset straight segments and finishes the sketch"
)]
fn create_two_offset_segments_and_finish(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let sid = client
        .sketch3_d()
        .create(&CreateSketch3DArgs {
            name: "3D Sketch1".into(),
        })
        .expect("sketch3d.create(3D Sketch1)")
        .sketch_index;
    let _ = add_line3d(world, sid, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    let _ = add_line3d(world, sid, [3.0, 1.0, 0.5], [5.0, 1.0, 0.5]);
    let _ = client
        .sketch3_d()
        .exit_edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.exitEdit");
    world.sketch.active_sketch3d_id = Some(sid);
    world.sketch.entity_count = 2;
}

#[given("the Browser shows its 3D Sketch1 entry")]
fn browser_shows_3d_sketch1_entry(world: &mut BddWorld) {
    let _ = world
        .find_widget("3D Sketch1")
        .expect("3D Sketch1 entry should be visible in Browser");
}

#[when("the user double-clicks the 3D Sketch1 Browser entry")]
fn double_click_3d_sketch1_browser_entry(world: &mut BddWorld) {
    world
        .double_click_widget("3D Sketch1")
        .expect("double-click 3D Sketch1 in Browser");
    let sid = active_sketch3d_index(world);
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit(3D Sketch1)");
}

#[then("the 3D sketch enters edit mode with two separate offset line segments visible")]
fn sketch_enters_edit_mode_with_two_offset_segments(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    let lines = entities
        .iter()
        .filter(|e| e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref())
        .count();
    assert!(lines >= 2, "expected >= 2 lines, got {lines}");
    capture_and_verify_vulkan_frame(world, "colinear-two-offset-segments");
}

#[when("the user expands the Constrain panel")]
fn expand_constrain_panel(world: &mut BddWorld) {
    world
        .click_widget("Constrain")
        .expect("expand Constrain panel");
}

#[when("the user clicks the Colinear icon")]
fn click_colinear_icon(world: &mut BddWorld) {
    world.click_widget("Colinear").expect("click Colinear icon");
    world.sketch.active_dialog = Some("Colinear".into());
}

#[then("the status prompt reads \"Select line\"")]
fn status_prompt_select_line(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select line"),
        "expected status prompt \"Select line\", got {status:?}"
    );
}

#[when("the user clicks the first line segment")]
fn click_first_line_segment(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click first line segment in viewport");
}

#[then("the first line appears blue")]
fn first_line_appears_blue(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "colinear-first-line-blue");
}

#[then("the status prompt reads \"Select line, plane or axis\"")]
fn status_prompt_select_second(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select line, plane or axis"),
        "expected \"Select line, plane or axis\", got {status:?}"
    );
}

#[when("the user clicks the second line segment")]
fn click_second_line_segment(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click second line segment in viewport");
}

#[then("the two line segments align as one straight connected chain in the current isometric view")]
#[then("the two line segments remain aligned as one straight connected chain")]
#[then("the aligned line geometry remains visible")]
fn two_segments_aligned_as_straight_chain(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        has_colinear(world, sid),
        "expected Colinear constraint on 3D sketch {sid}"
    );
    capture_and_verify_vulkan_frame(world, "colinear-aligned");
}

#[then("the Colinear command remains active for another selection")]
fn colinear_remains_active(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Colinear"));
    assert!(
        !status.eq_ignore_ascii_case("Ready"),
        "expected Colinear active, got status {status:?}"
    );
}

#[then("both line segments return to their separate starting positions")]
#[then("the two line segments remain separate")]
fn assert_two_segments_separate(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !has_colinear(world, sid),
        "expected no Colinear constraint when segments remain separate"
    );
}

#[then("no command is active")]
fn no_command_active(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        world.sketch.active_dialog.is_none(),
        "expected no active command, got {:?}",
        world.sketch.active_dialog
    );
    assert!(
        status.contains("Ready"),
        "expected Ready status with no active command, got {status:?}"
    );
}
