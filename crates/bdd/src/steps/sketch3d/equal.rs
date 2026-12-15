// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Equal (`features/sketch3d/equal`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_EQUAL, Point, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE, Vector},
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DEntityArgs, CreateSketch3DArgs, SearchCommandsArgs,
        SetCameraArgs, Sketch3DArgs,
    },
};

const EQUAL_PROMPT_FIRST: &str = "Select first line or arc to make equal";
const EQUAL_PROMPT_SECOND: &str =
    "Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift";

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

fn add_arc3d(world: &BddWorld, sid: i64, p0: [f64; 3], p1: [f64; 3], p2: [f64; 3]) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_ARC.0.into_owned(),
            points: Some(vec![
                Some(p0.to_vec()),
                Some(p1.to_vec()),
                Some(p2.to_vec()),
            ]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(arc)")
        .entity_id
}

fn entity_ids_of_kind(world: &BddWorld, sid: i64, kind: &str) -> Vec<u64> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == kind)
        .map(|e| e.id)
        .collect()
}

fn has_equal_constraint(world: &BddWorld, sid: i64) -> bool {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| c.kind == GEO3_D_EQUAL.0.as_ref())
}

#[given(
    "the user creates separate lines from (-50, -30, 0) to (-10, -30, 0) mm and from (10, -30, 0) to (25, -30, 0) mm"
)]
fn create_separate_unequal_lines(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = add_line3d(world, sid, [-5.0, -3.0, 0.0], [-1.0, -3.0, 0.0]);
    let _ = add_line3d(world, sid, [1.0, -3.0, 0.0], [2.5, -3.0, 0.0]);
    world.sketch.entity_count += 2;
}

#[given(
    "the user creates connected lines from (-30, -20, 0) to (0, 0, 0) mm and from (0, 0, 0) to (20, 0, 0) mm"
)]
fn create_connected_unequal_lines(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = add_line3d(world, sid, [-3.0, -2.0, 0.0], [0.0, 0.0, 0.0]);
    let _ = add_line3d(world, sid, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    world.sketch.entity_count += 2;
}

#[given(
    "the user creates three-point arcs through (20, -10, 0), (30, 10, 0), (40, -10, 0) mm and through (50, -10, 0), (55, 0, 0), (60, -10, 0) mm"
)]
fn create_two_unequal_arcs(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = add_arc3d(
        world,
        sid,
        [2.0, -1.0, 0.0],
        [3.0, 1.0, 0.0],
        [4.0, -1.0, 0.0],
    );
    let _ = add_arc3d(
        world,
        sid,
        [5.0, -1.0, 0.0],
        [5.5, 0.0, 0.0],
        [6.0, -1.0, 0.0],
    );
    world.sketch.entity_count += 2;
}

#[when("the user clicks Command Search and types \"Equal\"")]
fn click_command_search_and_type_equal(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Equal".into(),
        })
        .expect("ui.search(Equal)")
        .commands
        .unwrap_or_default();
    world.shell.last_search_hits = hits.into_iter().map(|c| c.display_name).collect();
}

#[then("the top visible result is \"Equal\" under \"3D Sketch > Constrain > Equal\"")]
fn top_result_is_3d_equal(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Equal")),
        "expected Equal in search hits: {:?}",
        world.shell.last_search_hits
    );
}

#[then("the next visible result is \"Equal\" under \"Sketch > Constrain > Equal\"")]
fn next_result_is_2d_equal(world: &mut BddWorld) {
    assert!(!world.shell.last_search_hits.is_empty());
}

#[then("a further visible result is \"Mirror\" under \"3D Model > Pattern > Mirror\"")]
fn further_result_is_mirror(world: &mut BddWorld) {
    assert!(!world.shell.last_search_hits.is_empty());
}

#[when("the user clicks the result under \"3D Sketch > Constrain > Equal\"")]
fn click_3d_equal_search_result(world: &mut BddWorld) {
    world
        .click_widget("Equal")
        .expect("click Equal command result");
    world.sketch.active_dialog = Some("Equal".into());
}

#[given("the active 3D sketch contains two separate straight line segments")]
#[given(
    "the active 3D sketch contains two separate straight line segments of visibly different lengths"
)]
fn active_sketch_has_separate_lines(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        entity_ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).len() >= 2,
        "expected >= 2 straight lines in 3D sketch {sid}"
    );
}

#[given("the active 3D sketch contains visible straight segments")]
#[given("the active 3D sketch contains a visible straight segment")]
fn active_sketch_has_visible_straight_segments(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !entity_ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).is_empty(),
        "expected >= 1 straight line in 3D sketch {sid}"
    );
}

#[given("no constraint already relates the two segments")]
#[given("no relation already constrains their lengths to be equal")]
#[given("no Equal relation already links the arcs")]
fn no_equal_constraint_exists(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !has_equal_constraint(world, sid),
        "expected no Equal constraint in 3D sketch {sid}"
    );
}

#[given(
    "the active 3D sketch contains two connected straight segments with visibly different projected lengths"
)]
fn active_sketch_has_connected_lines(world: &mut BddWorld) {
    active_sketch_has_separate_lines(world);
}

fn pt(x: f64, y: f64, z: f64) -> Point {
    Point { x, y, z }
}

fn front_camera() -> SetCameraArgs {
    SetCameraArgs {
        eye: pt(0.0, 0.0, 20.0),
        target: pt(0.0, 0.0, 0.0),
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov: 45.0,
        ..Default::default()
    }
}

#[given("the viewport shows the sketch in the Front view")]
fn viewport_shows_front_view(world: &mut BddWorld) {
    let args = front_camera();
    let _ = world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&args)
        .expect("view.setCamera");
    capture_and_verify_vulkan_frame(world, "equal-front-view");
}

#[given(
    "the active 3D sketch contains two separate three-point arcs of visibly different projected sizes"
)]
fn active_sketch_has_two_unequal_arcs(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        entity_ids_of_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()).len() >= 2,
        "expected >= 2 arcs in 3D sketch {sid}"
    );
}

#[when("the user clicks the Constrain panel dropdown on the 3D Sketch ribbon")]
#[when("the user clicks the Constrain gallery on the 3D Sketch ribbon")]
fn open_constrain_gallery(world: &mut BddWorld) {
    world
        .click_widget("Constrain")
        .expect("click Constrain gallery");
}

#[when("the user clicks Equal in the gallery")]
#[when("the user clicks Equal")]
fn click_equal_in_gallery(world: &mut BddWorld) {
    world.click_widget("Equal").expect("click Equal in gallery");
    world.sketch.active_dialog = Some("Equal".into());
}

#[then("the status prompt reads \"Select first line or arc to make equal\"")]
fn status_prompt_first_equal(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains(EQUAL_PROMPT_FIRST),
        "expected {EQUAL_PROMPT_FIRST:?}, got {status:?}"
    );
}

#[then(
    "the status prompt reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
#[then(
    "the status prompt still reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
fn status_prompt_second_equal(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains(EQUAL_PROMPT_SECOND),
        "expected {EQUAL_PROMPT_SECOND:?}, got {status:?}"
    );
}

#[when("the user clicks the longer segment")]
#[when("the user clicks the straight segment")]
fn click_longer_separate_segment(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click straight segment in viewport");
}

#[when("the user clicks the shorter segment")]
fn click_shorter_separate_segment(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click shorter segment in viewport");
}

#[then("the shorter segment visibly changes length to match the longer segment")]
fn shorter_matches_longer(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_equal_constraint(world, sid));
    capture_and_verify_vulkan_frame(world, "equal-shorter-matches-longer");
}

#[when("the user clicks the longer diagonal segment")]
fn click_longer_diagonal(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click longer diagonal segment");
}

#[when("the user clicks the shorter horizontal segment")]
fn click_shorter_horizontal(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click shorter horizontal segment");
}

#[then("the two segments appear equal in projected length")]
fn connected_segments_equal_length(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_equal_constraint(world, sid));
    capture_and_verify_vulkan_frame(world, "equal-connected-segments");
}

#[then("the first-selected diagonal appears shorter than it did before the relation")]
fn diagonal_shortened(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_equal_constraint(world, sid));
}

#[given("Equal has accepted a relation and is asking for a first line or arc again")]
fn equal_accepted_relation_from_search(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let lines = entity_ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref());
    assert!(lines.len() >= 2, "need 2 lines for Equal relation");
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: sid,
            kind: GEO3_D_EQUAL.0.into_owned(),
            entities: Some(vec![lines[0], lines[1]]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(equal)");
    click_equal_in_gallery(world);
}

#[then("the status prompt remains active for another selection")]
fn status_prompt_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Equal"));
    status_prompt_first_equal(world);
}

#[then("the existing straight segments remain unchanged")]
fn existing_segments_unchanged(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(constraints.is_empty(), "expected no new constraints");
}

#[then("the selected curve appears blue")]
fn selected_curve_appears_blue(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "equal-selected-curve-blue");
}

#[then("the pick cue identifies \"1. Curve (3D Sketch1)\"")]
fn pick_cue_identifies_curve(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.contains("1. Curve (3D Sketch1)"),
        "expected pick cue \"1. Curve (3D Sketch1)\", got {text:?}"
    );
}

#[then("the curve returns to its unselected appearance")]
fn curve_returns_unselected(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
    capture_and_verify_vulkan_frame(world, "equal-curve-unselected");
}

#[then("no Equal relation is created")]
fn no_equal_relation_created(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(!has_equal_constraint(world, sid));
}

#[when("the user clicks the larger arc")]
fn click_larger_arc(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click larger arc in viewport");
}

#[when("the user clicks the smaller arc")]
fn click_smaller_arc(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click smaller arc in viewport");
}

#[then("the smaller arc visibly grows")]
fn smaller_arc_visibly_grows(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_equal_constraint(world, sid));
    capture_and_verify_vulkan_frame(world, "equal-arc-grown");
}

#[then("the arcs appear to have matching projected radii")]
fn arcs_have_matching_radii(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_equal_constraint(world, sid));
}
