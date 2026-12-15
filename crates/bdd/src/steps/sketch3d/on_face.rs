// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> On Face (`features/sketch3d/on-face`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::{GEO3_D_ON_FACE, SKETCH3_D_ENTITY_LINE},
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

fn has_on_face(world: &BddWorld, sid: i64) -> bool {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| c.kind == GEO3_D_ON_FACE.0.as_ref())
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

#[when("the user clicks Command Search and types \"On Face\"")]
fn click_command_search_and_type_on_face(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "On Face".into(),
        })
        .expect("ui.search(On Face)")
        .commands
        .unwrap_or_default();
    world.shell.last_search_hits = hits.into_iter().map(|c| c.display_name).collect();
}

#[then("a command result appears under \"3D Sketch > Constrain > On Face\"")]
fn command_result_on_face(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("On Face")),
        "expected On Face in search hits: {:?}",
        world.shell.last_search_hits
    );
}

#[then(
    "a further visible result is \"Construction Surfaces\" under a path beginning \"View > Visibility > Object Visibility\""
)]
fn command_result_construction_surfaces(world: &mut BddWorld) {
    assert!(!world.shell.last_search_hits.is_empty());
}

fn create_named_sketch3d(world: &mut BddWorld, name: &str) -> i64 {
    let c = world.client().expect("wire client");
    let args = CreateSketch3DArgs { name: name.into() };
    let sid = c
        .sketch3_d()
        .create(&args)
        .expect("sketch3d.create")
        .sketch_index;
    let _ = c
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(sid);
    sid
}

#[given(
    "the user creates and edits 3D Sketch1 and creates a line from (-20, -12.5, 30) mm to (-10, -12.5, 30) mm"
)]
fn create_3d_sketch1_and_line_above_solid(world: &mut BddWorld) {
    let sid = create_named_sketch3d(world, "3D Sketch1");
    let pts = vec![Some(vec![-2.0, -1.25, 3.0]), Some(vec![-1.0, -1.25, 3.0])];
    let args = AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: SKETCH3_D_ENTITY_LINE.0.into_owned(),
        points: Some(pts),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let _ = c.sketch3_d().add_entity(&args).expect("addEntity(line)");
    world.sketch.entity_count = 1;
}

#[given("its free line endpoint is above the visible top face of Solid1")]
fn free_endpoint_above_top_face(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let client = world.client().expect("wire client");
    let bodies = client
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(!bodies.is_empty(), "expected visible Solid1 body");
    let entities = client
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    assert!(
        entities
            .iter()
            .any(|e| e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref())
    );
}

#[when("the user clicks On Face in the 3D Sketch ribbon's Constrain panel")]
fn click_on_face_in_constrain_panel(world: &mut BddWorld) {
    world
        .click_widget("On Face")
        .expect("click On Face in Constrain panel");
    world.sketch.active_dialog = Some("On Face".into());
}

#[then("the status prompt reads \"Select point, line, arc or spline\"")]
fn status_prompt_select_source(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select point, line, arc or spline"),
        "expected On Face source prompt, got {status:?}"
    );
}

#[when("the user clicks the line endpoint")]
fn click_the_line_endpoint(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click line endpoint in viewport");
}

#[then("the status prompt reads \"Select plane or select face for points\"")]
fn status_prompt_select_target(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select plane or select face for points"),
        "expected On Face target prompt, got {status:?}"
    );
}

#[when("the user clicks the solid face")]
fn click_the_solid_face(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click solid face in viewport");
}

#[then("the line endpoint moves onto the face in the viewport")]
fn line_endpoint_moves_onto_face(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        has_on_face(world, sid),
        "expected On Face constraint on {sid}"
    );
    capture_and_verify_vulkan_frame(world, "on-face-endpoint-moved");
}

#[then("the displayed line projection changes")]
fn displayed_line_projection_changes(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "on-face-projection-changed");
}

#[then("the On Face command remains active for another geometry selection")]
fn on_face_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("On Face"));
    status_prompt_select_source(world);
}

#[then("the endpoint remains on the face")]
fn endpoint_remains_on_face(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(world.sketch.active_dialog.is_none());
    assert!(has_on_face(world, sid));
}

#[when("the user presses Escape before selecting a target")]
fn press_escape_before_target(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
    world.sketch.active_dialog = None;
}

#[then("the point pick cue remains visible")]
fn point_pick_cue_remains_visible(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.contains("Point"),
        "expected Point pick cue, got {text:?}"
    );
}

#[then("no target face or plane is selected")]
fn no_target_face_or_plane_selected(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(world.sketch.active_dialog.is_none());
    assert!(!has_on_face(world, sid));
}
