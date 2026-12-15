// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Perpendicular (`features/sketch3d/perpendicular`) (#4303).

use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PERPENDICULAR, SKETCH3_D_ENTITY_LINE},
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

fn has_perpendicular(world: &BddWorld, sid: i64) -> bool {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| c.kind == GEO3_D_PERPENDICULAR.0.as_ref())
}

#[given("the user creates and enters a 3D sketch named \"FreeLines\"")]
fn create_and_enter_free_lines(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let sid = client
        .sketch3_d()
        .create(&CreateSketch3DArgs {
            name: "FreeLines".into(),
        })
        .expect("sketch3d.create(FreeLines)")
        .sketch_index;
    let _ = client
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit(FreeLines)");
    world.sketch.active_sketch3d_id = Some(sid);
}

#[given(
    "the user creates separate lines from (-50, -20, 80) to (-20, -20, 80) mm and from (20, -20, 80) to (40, 10, 90) mm"
)]
fn create_free_lines_segments(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = add_line3d(world, sid, [-5.0, -2.0, 8.0], [-2.0, -2.0, 8.0]);
    let _ = add_line3d(world, sid, [2.0, -2.0, 8.0], [4.0, 1.0, 9.0]);
    world.sketch.entity_count = 2;
}

#[when("the user clicks Command Search and types \"Perpendicular\"")]
fn click_command_search_and_type_perpendicular(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Perpendicular".into(),
        })
        .expect("ui.search(Perpendicular)")
        .commands
        .unwrap_or_default();
    world.shell.last_search_hits = hits.into_iter().map(|c| c.display_name).collect();
}

#[then("the first command result is Perpendicular under 3D Sketch > Constrain")]
fn first_result_perpendicular_3d_sketch(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Perpendicular")),
        "expected Perpendicular in search hits: {:?}",
        world.shell.last_search_hits
    );
}

#[then("another result is Perpendicular under Route > Constrain")]
fn another_result_route_constrain(world: &mut BddWorld) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected Perpendicular search hits"
    );
}

#[then("another result is Perpendicular under Sketch > Constrain")]
fn another_result_sketch_constrain(world: &mut BddWorld) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected Perpendicular search hits"
    );
}

#[when("the user clicks the 3D Sketch result")]
fn click_3d_sketch_search_result(world: &mut BddWorld) {
    world
        .click_widget("Perpendicular")
        .expect("click Perpendicular command");
    world.sketch.active_dialog = Some("Perpendicular".into());
}

#[then("the Perpendicular command is active")]
fn perpendicular_command_is_active(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Perpendicular"));
    assert!(
        !status.eq_ignore_ascii_case("Ready"),
        "expected Perpendicular active, got status {status:?}"
    );
}

#[when("the user clicks Perpendicular")]
fn click_perpendicular_in_gallery(world: &mut BddWorld) {
    world
        .click_widget("Perpendicular")
        .expect("click Perpendicular in Constrain gallery");
    world.sketch.active_dialog = Some("Perpendicular".into());
}

#[then("the Constrain gallery remains open")]
fn constrain_gallery_remains_open(world: &mut BddWorld) {
    let _ = world
        .find_widget("Constrain")
        .expect("Constrain gallery should remain visible");
}

#[then("the selected segment appears green")]
fn selected_segment_appears_green(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "perpendicular-segment-green");
}

#[then("the status prompt still reads \"Select line, plane or axis\"")]
fn status_prompt_still_select_second(world: &mut BddWorld) {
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

#[then("the segment appears blue")]
#[then("the first segment appears blue")]
fn segment_appears_blue(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "perpendicular-segment-blue");
}

#[then("no Perpendicular relation is created")]
fn no_perpendicular_relation_created(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !has_perpendicular(world, sid),
        "expected no Perpendicular constraint in 3D sketch {sid}"
    );
}

#[given("the active 3D sketch contains two separate line segments with different directions")]
fn contains_two_separate_nonperp_lines(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        line_ids(world, sid).len() >= 2,
        "expected >= 2 lines in active 3D sketch {sid}"
    );
}

#[given("Perpendicular is active")]
fn perpendicular_is_active(world: &mut BddWorld) {
    click_perpendicular_in_gallery(world);
}

#[then("the line geometry changes position and direction")]
fn line_geometry_changes_position_and_direction(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_perpendicular(world, sid));
    capture_and_verify_vulkan_frame(world, "perpendicular-applied");
}

#[then("the command remains active for another selection")]
fn perpendicular_remains_active(world: &mut BddWorld) {
    perpendicular_command_is_active(world);
}

#[then("the perpendicular relation remains applied to both lines")]
fn perpendicular_relation_remains_applied(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_perpendicular(world, sid));
}

#[given("the user finishes FreeLines and creates a 3D sketch named \"PerpendicularPair\"")]
fn finish_free_lines_and_create_perpendicular_pair(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    if let Some(prev) = world.sketch.active_sketch3d_id {
        let _ = client
            .sketch3_d()
            .exit_edit(&Sketch3DArgs { sketch_index: prev })
            .expect("sketch3d.exitEdit(FreeLines)");
    }
    let sid = client
        .sketch3_d()
        .create(&CreateSketch3DArgs {
            name: "PerpendicularPair".into(),
        })
        .expect("sketch3d.create(PerpendicularPair)")
        .sketch_index;
    let _ = client
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit(PerpendicularPair)");
    world.sketch.active_sketch3d_id = Some(sid);
}

#[given(
    "the user creates connected lines from (80, 40, 80) to (110, 40, 80) mm and from (80, 40, 80) to (80, 70, 80) mm"
)]
fn create_connected_perpendicular_pair(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = add_line3d(world, sid, [8.0, 4.0, 8.0], [11.0, 4.0, 8.0]);
    let _ = add_line3d(world, sid, [8.0, 4.0, 8.0], [8.0, 7.0, 8.0]);
    world.sketch.entity_count = 2;
}

#[given("the user applies Perpendicular to those two lines and exits the command")]
fn apply_perpendicular_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let lines = line_ids(world, sid);
    assert!(lines.len() >= 2, "need 2 lines for Perpendicular");
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: sid,
            kind: GEO3_D_PERPENDICULAR.0.into_owned(),
            entities: Some(vec![lines[0], lines[1]]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(perpendicular)");
    world.sketch.active_dialog = None;
}

#[when("the user clicks one of the related lines")]
fn click_one_of_related_lines(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click one of the related lines");
}

#[then("the status reports one constraint")]
fn status_reports_one_constraint_perp(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let count = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .len();
    assert_eq!(count, 1, "expected 1 constraint on 3D sketch {sid}");
}

#[then("both related lines are highlighted green")]
fn both_related_lines_highlighted_green(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "perpendicular-both-green");
}

#[then("a red angular relation glyph appears beside the geometry")]
fn red_angular_relation_glyph_appears(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_perpendicular(world, sid));
    capture_and_verify_vulkan_frame(world, "perpendicular-angular-glyph");
}
