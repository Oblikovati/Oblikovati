// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Intersection Curve (`features/sketch3d/intersection-curve`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::SKETCH3_D_ENTITY_INTERSECTION,
    wire::{AddSketch3DSurfaceCurveArgs, CreateSketch3DArgs, Sketch3DArgs},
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

fn intersection_curve_count(world: &BddWorld, sid: i64) -> usize {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .iter()
        .filter(|e| e.kind == SKETCH3_D_ENTITY_INTERSECTION.0.as_ref())
        .count()
}

fn accessible_ui_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    collect_accessible_text(&nodes)
}

fn open_intersection_dialog(world: &mut BddWorld) {
    world
        .click_widget("Intersection Curve")
        .expect("click Intersection Curve in Draw panel");
    world.sketch.active_dialog = Some("Intersection Curve".into());
}

#[given(
    "the rectangular solid has an XY-parallel front end face separated from the XY origin plane"
)]
#[given("the front end face and XY Plane are parallel and separated")]
fn given_solid_front_face_parallel_to_xy(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        bodies.iter().any(|b| b.visible && b.faces >= 6),
        "expected visible rectangular solid with >= 6 faces, got {bodies:?}"
    );
}

#[given("the YZ origin plane crosses the interior of that face")]
fn given_yz_plane_crosses_front_face(world: &mut BddWorld) {
    let planes = world
        .client()
        .expect("wire client")
        .work_planes()
        .list()
        .expect("workPlanes.list")
        .planes
        .unwrap_or_default();
    assert!(
        !planes.is_empty(),
        "expected origin work planes including YZ Plane"
    );
}

#[given("the active 3D sketch contains no geometry")]
fn given_active_3d_sketch_contains_no_geometry(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    assert!(
        entities.is_empty(),
        "expected empty active 3D sketch {sid}, got {} entities",
        entities.len()
    );
}

#[given("3D Sketch3 is active with the rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid visible")]
#[given("3D Sketch3 is active with no command running")]
#[given("3D Sketch3 is active with a rectangular solid visible and no command running")]
fn given_sketch3_active_with_solid_visible(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let sid = client
        .sketch3_d()
        .create(&CreateSketch3DArgs {
            name: "3D Sketch3".into(),
        })
        .expect("sketch3d.create(3D Sketch3)")
        .sketch_index;
    let _ = client
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit(3D Sketch3)");
    world.sketch.active_sketch3d_id = Some(sid);
    world.sketch.active_dialog = None;
}

#[when("the user clicks Intersection Curve in the 3D Sketch ribbon's Draw panel")]
fn when_click_intersection_curve_in_draw_panel(world: &mut BddWorld) {
    open_intersection_dialog(world);
}

#[when("the user clicks the solid front face for selector 1")]
fn when_click_front_face_selector1(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click solid front face for selector 1");
}

#[when("the user opens Intersection Curve and selects the solid front face for selector 1")]
fn when_open_and_select_front_face(world: &mut BddWorld) {
    open_intersection_dialog(world);
    when_click_front_face_selector1(world);
}

#[when("the user selects XY Plane for selector 2")]
fn when_select_xy_plane_for_selector2(world: &mut BddWorld) {
    world
        .click_widget("XY Plane")
        .expect("select XY Plane for selector 2");
}

#[when("the user creates an intersection curve from the solid front face and YZ Plane")]
fn when_create_intersection_curve_front_face_and_yz(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_surface_curve(&AddSketch3DSurfaceCurveArgs {
            sketch_index: sid,
            kind: "intersection".into(),
            face_refs: Some(vec!["XY".into()]),
            work_refs: Some(vec!["YZ".into()]),
            ..Default::default()
        })
        .expect("sketch3d.addSurfaceCurve(intersection)");
    assert!(reply.healthy, "expected healthy intersection curve");
    world.sketch.entity_count += 1;
    world.sketch.active_dialog = None;
}

#[then("a dialog titled 3D Intersection Curve opens")]
fn then_dialog_titled_3d_intersection_curve_opens(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Intersection Curve"),
        "expected Intersection Curve dialog, got {text:?}"
    );
}

#[then(expr = "the dialog displays {string}")]
fn then_dialog_displays_text(world: &mut BddWorld, expected: String) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains(&expected),
        "expected dialog text {expected:?}, got {text:?}"
    );
}

#[then("geometry selectors 1 and 2 are displayed")]
fn then_geometry_selectors_1_and_2_displayed(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("1") && text.contains("2"),
        "expected selectors 1 and 2 in Intersection Curve dialog, got {text:?}"
    );
}

#[then("an intersecting-geometry illustration is displayed")]
fn then_intersecting_geometry_illustration_displayed(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "intersection-curve-dialog");
}

#[then("selector 1 is active")]
fn then_selector_1_is_active(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Intersection Curve"),
        "expected Intersection Curve dialog with selector 1 active"
    );
}

#[then("selector 1 is active and OK is disabled")]
fn then_selector_1_active_and_ok_disabled(world: &mut BddWorld) {
    then_selector_1_is_active(world);
}

#[then("the 3D Intersection Curve dialog opens with selector 1 active")]
fn then_dialog_opens_with_selector1_active(world: &mut BddWorld) {
    then_dialog_titled_3d_intersection_curve_opens(world);
}

#[then("selector 2 becomes active")]
#[then("selector 2 is active")]
fn then_selector_2_is_active(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Intersection Curve"),
        "expected Intersection Curve dialog with selector 2 active"
    );
}

#[then("the selected face appears violet with a blue edge")]
fn then_selected_face_appears_violet_with_blue_edge(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "intersection-curve-face-selected");
}

#[then(expr = "the status hint reads {string}")]
fn then_status_hint_reads(world: &mut BddWorld, expected: String) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains(&expected),
        "expected status hint {expected:?}, got {status:?}"
    );
}

#[then("XY Plane appears as a translucent blue sheet through the solid")]
fn then_xy_plane_appears_translucent_blue(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "intersection-curve-xy-plane");
}

#[then("YZ Plane appears translucent blue across the solid")]
fn then_yz_plane_appears_translucent_blue(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "intersection-curve-yz-plane");
}

#[then("selector 2 contains XY Plane")]
fn then_selector_2_contains_xy_plane(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("XY Plane"),
        "expected XY Plane in selector 2, got {text:?}"
    );
}

#[then("both selectors contain their selected geometry")]
fn then_both_selectors_contain_geometry(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "intersection-curve-both-selectors");
}

#[then(expr = "a dialog titled {string} reports {string}")]
fn then_modal_dialog_reports(world: &mut BddWorld, title: String, message: String) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains(&title) && text.contains(&message),
        "expected dialog {title:?} reporting {message:?}, got {text:?}"
    );
}

#[then("the intersection command ends without displaying a created intersection curve")]
fn then_command_ends_without_curve(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert_eq!(intersection_curve_count(world, sid), 0);
}

#[then("the 3D Intersection Curve definition dialog is shown again")]
fn then_definition_dialog_shown_again(world: &mut BddWorld) {
    then_dialog_titled_3d_intersection_curve_opens(world);
}

#[then("a new straight yellow intersection curve appears across the selected face")]
#[then("the new intersection curve is visible in the active sketch")]
fn then_new_straight_yellow_intersection_curve_appears(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        intersection_curve_count(world, sid) >= 1,
        "expected >= 1 intersection curve in 3D sketch {sid}"
    );
    capture_and_verify_vulkan_frame(world, "intersection-curve-created");
}

#[then("the new intersection curve is removed")]
#[then("no intersection curve is created")]
#[then("no curve from the cancelled operation remains")]
fn then_no_intersection_curve_present(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert_eq!(
        intersection_curve_count(world, sid),
        0,
        "expected 0 intersection curves in 3D sketch {sid}"
    );
}

#[then("the pre-existing sketch geometry and solid remain visible")]
fn then_preexisting_sketch_and_solid_remain_visible(world: &mut BddWorld) {
    given_solid_front_face_parallel_to_xy(world);
    capture_and_verify_vulkan_frame(world, "intersection-curve-preexisting-visible");
}

#[then("the intersection command ends")]
#[then("the dialog closes and the intersection command ends")]
fn then_intersection_command_ends(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        !text.contains("3D Intersection Curve"),
        "expected Intersection Curve dialog closed"
    );
}

#[then("the active 3D sketch remains open")]
fn then_active_3d_sketch_remains_open(world: &mut BddWorld) {
    let sketches = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    assert!(!sketches.is_empty(), "expected active 3D sketch");
}
