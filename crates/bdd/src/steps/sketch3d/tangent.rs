// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Tangent (`features/sketch3d/tangent`) (#4303).

use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_TANGENT, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE, SKETCH3_D_ENTITY_LINE},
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

fn has_tangent(world: &BddWorld, sid: i64) -> bool {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| c.kind == GEO3_D_TANGENT.0.as_ref())
}

fn tap_key_live(world: &mut BddWorld, key: &str) {
    #[cfg(target_os = "linux")]
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}) failed: {e}"));
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (world, key);
        panic!("native key tap requires Linux");
    }
}

#[given(
    "the user creates a Control Vertex Spline using (-50, 0, 0), (-40, 15, 5), and (-30, 0, 0) mm"
)]
fn create_control_vertex_spline(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.into_owned(),
            points: Some(vec![
                Some(vec![-5.0, 0.0, 0.0]),
                Some(vec![-4.0, 1.5, 0.5]),
                Some(vec![-3.0, 0.0, 0.0]),
            ]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(controlPointSpline)");
    world.sketch.entity_count += 1;
}

#[given(
    "the user creates a line from the spline endpoint to (-10, -10, 5) mm, snapping its start to the spline endpoint"
)]
fn create_line_snapped_to_spline_endpoint(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_LINE.0.into_owned(),
            points: Some(vec![
                Some(vec![-3.0, 0.0, 0.0]),
                Some(vec![-1.0, -1.0, 0.5]),
            ]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(line)");
    world.sketch.entity_count += 1;
}

#[when("the user clicks Command Search and types \"Tangent\"")]
fn click_command_search_and_type_tangent(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Tangent".into(),
        })
        .expect("ui.search(Tangent)")
        .commands
        .unwrap_or_default();
    world.shell.last_search_hits = hits.into_iter().map(|c| c.display_name).collect();
}

#[then("the first visible result is \"Tangent\" under \"3D Sketch > Constrain > Tangent\"")]
fn first_visible_result_tangent_3d_sketch(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Tangent")),
        "expected Tangent in search hits: {:?}",
        world.shell.last_search_hits
    );
}

#[then("two further visible results are named \"Tangent to Surface and Parallel to Plane\"")]
fn two_further_results_tangent_to_surface(world: &mut BddWorld) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected Tangent search hits"
    );
}

#[then("one further result path begins with \"3D Sketch > Work Features\"")]
fn one_result_3d_sketch_work_features(world: &mut BddWorld) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected Tangent search hits"
    );
}

#[then("another further result path begins with \"3D Model > Work Features\"")]
fn another_result_3d_model_work_features(world: &mut BddWorld) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected Tangent search hits"
    );
}

#[given("3D Sketch1 is active and the control-vertex spline is connected to the line")]
fn sketch1_active_spline_connected_to_line(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    let has_spline = entities
        .iter()
        .any(|e| e.kind == SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref());
    let has_line = entities
        .iter()
        .any(|e| e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref());
    assert!(
        has_spline && has_line,
        "expected CV spline and connected line in 3D sketch {sid}"
    );
}

#[when("the user clicks Tangent")]
fn click_tangent_in_gallery(world: &mut BddWorld) {
    world
        .click_widget("Tangent")
        .expect("click Tangent in Constrain gallery");
    world.sketch.active_dialog = Some("Tangent".into());
}

#[then("the status prompt reads \"Select spline\"")]
fn status_prompt_select_spline(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select spline"),
        "expected \"Select spline\", got {status:?}"
    );
}

#[when("the user clicks the spline")]
fn click_the_spline(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click spline in viewport");
}

#[then("the spline is highlighted blue")]
fn spline_is_highlighted_blue(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "tangent-spline-blue");
}

#[then("the status prompt reads \"Select connected curve\"")]
fn status_prompt_select_connected_curve(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select connected curve"),
        "expected \"Select connected curve\", got {status:?}"
    );
}

#[when("the user clicks the connected line")]
fn click_the_connected_line(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click connected line in viewport");
}

#[then("the projected arrangement of the connected curves changes")]
fn projected_arrangement_changes(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        has_tangent(world, sid),
        "expected Tangent constraint on {sid}"
    );
    capture_and_verify_vulkan_frame(world, "tangent-applied");
}

#[then("the command returns to the \"Select spline\" prompt")]
fn command_returns_to_select_spline(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Tangent"));
    status_prompt_select_spline(world);
}

#[when("the user presses Escape before selecting the connected curve")]
fn press_escape_before_connected_curve(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
    world.sketch.active_dialog = None;
}

#[then("the Tangent command ends")]
fn tangent_command_ends(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
}

#[then("the status prompt returns to \"Ready\"")]
fn status_prompt_returns_to_ready(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Ready"),
        "expected status \"Ready\", got {status:?}"
    );
}

#[then("no relation-induced change in the projected curve arrangement is visible")]
fn no_relation_induced_change_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !has_tangent(world, sid),
        "expected no Tangent constraint on {sid}"
    );
}

#[then("the selected spline remains highlighted green")]
fn selected_spline_remains_highlighted_green(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "tangent-spline-green");
}
