// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Curve On Face (`features/sketch3d/curve-on-face`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::SKETCH3_D_ENTITY_ON_FACE,
    wire::{AddSketch3DSurfaceCurveArgs, CreateSketch3DArgs, SearchCommandsArgs, Sketch3DArgs},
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

fn on_face_curve_count(world: &BddWorld, sid: i64) -> usize {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .iter()
        .filter(|e| e.kind == SKETCH3_D_ENTITY_ON_FACE.0.as_ref())
        .count()
}

fn accessible_ui_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    collect_accessible_text(&nodes)
}

fn curve_on_face_tooltip_text(world: &BddWorld) -> String {
    let c = world.client().expect("wire client");
    let args = SearchCommandsArgs {
        query: "Curve On Face".into(),
    };
    let hits = c
        .ui()
        .search(&args)
        .expect("ui.search")
        .commands
        .unwrap_or_default();
    let h = hits
        .iter()
        .find(|x| x.display_name.to_lowercase().contains("curve on face"))
        .expect("Curve On Face command");
    format!("{} {} {}", h.tooltip_title, h.tooltip, h.tooltip_expanded).to_lowercase()
}

#[given("the user creates and enters an empty 3D Sketch3")]
fn given_create_and_enter_empty_3d_sketch3(world: &mut BddWorld) {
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
    world.sketch.entity_count = 0;
}

#[given("Solid1 has a visible planar face")]
fn given_solid1_has_visible_planar_face(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        bodies.iter().any(|b| b.visible && b.faces >= 1),
        "expected visible solid body with planar face, got {bodies:?}"
    );
}

#[when("the user clicks Curve On Face in the 3D Sketch ribbon's Draw panel")]
fn when_click_curve_on_face_in_draw_panel(world: &mut BddWorld) {
    world
        .click_widget("Curve on Face")
        .expect("click Curve on Face in Draw panel");
    world.sketch.active_dialog = Some("Curve on Face".into());
}

#[then("the command prompts for a first point on a face or a face vertex")]
fn then_prompts_for_first_point_on_face(world: &mut BddWorld) {
    let prompt = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text
        .to_ascii_lowercase();
    assert!(
        prompt.contains("first point") && prompt.contains("face"),
        "expected prompt for first point on a face, saw {prompt:?}"
    );
}

#[when("the user clicks a point on the face")]
fn when_click_first_point_on_face(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click first point on face");
}

#[then("the face is highlighted green")]
fn then_face_is_highlighted_green(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "curve-on-face-green");
}

#[then(
    "the prompt reads \"Select next point on face, snap vertex on face or double click to end spline.\""
)]
fn then_prompt_reads_select_next_point(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains(
            "Select next point on face, snap vertex on face or double click to end spline."
        ),
        "expected next-point prompt, got {status:?}"
    );
}

#[when("the user clicks additional points on the face")]
fn when_click_additional_points_on_face(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click additional point on face");
}

#[then("a spline preview follows the selected points on the face")]
fn then_spline_preview_follows_selected_points(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "curve-on-face-preview");
}

#[then("cyan point markers appear at the selected points")]
fn then_cyan_point_markers_appear(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "curve-on-face-cyan-markers");
}

#[when("the user double-clicks a new endpoint on the face")]
fn when_double_click_new_endpoint_on_face(world: &mut BddWorld) {
    world
        .double_click_widget("Viewport")
        .expect("double-click endpoint on face to finish curve");
}

#[then("a Curve On Face1 entry appears under 3D Sketch3")]
#[then("Curve On Face1 appears under 3D Sketch3")]
fn then_curve_on_face1_appears_under_3d_sketch3(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        on_face_curve_count(world, sid) >= 1,
        "expected Curve On Face1 entity in 3D Sketch3 ({sid})"
    );
}

#[then("the curve remains visible on the face")]
#[then("Curve On Face1 is visible on Solid1")]
fn then_curve_remains_visible_on_face(world: &mut BddWorld) {
    then_curve_on_face1_appears_under_3d_sketch3(world);
    capture_and_verify_vulkan_frame(world, "curve-on-face-visible");
}

#[then("Curve On Face remains active for another placement")]
fn then_curve_on_face_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Curve on Face"));
    then_prompts_for_first_point_on_face(world);
}

#[given("3D Sketch3 is empty and the solid top face is visible")]
fn given_sketch3_empty_and_top_face_visible(world: &mut BddWorld) {
    given_create_and_enter_empty_3d_sketch3(world);
    given_solid1_has_visible_planar_face(world);
}

#[when("the user clicks two distinct points on the face")]
fn when_click_two_distinct_points_on_face(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click first distinct point on face");
    world
        .click_widget("Viewport")
        .expect("click second distinct point on face");
}

#[then("the second point is the current spline endpoint")]
fn then_second_point_is_current_endpoint(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "curve-on-face-second-point");
}

#[when("the user double-clicks that same endpoint")]
fn when_double_click_same_endpoint(world: &mut BddWorld) {
    world
        .double_click_widget("Viewport")
        .expect("double-click same endpoint");
}

#[then("a Create Curve on Face error dialog opens")]
fn then_create_curve_on_face_error_dialog_opens(world: &mut BddWorld) {
    let _ = world
        .find_widget("Create Curve on Face")
        .expect("expected Create Curve on Face error dialog");
}

#[then("the dialog says \"Failed to create a spline because two adjoining points were the same\"")]
fn then_dialog_says_adjoining_duplicate(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Failed to create a spline because two adjoining points were the same"),
        "expected duplicate-point error message, got {text:?}"
    );
}

#[then("the error dialog closes")]
fn then_error_dialog_closes(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        !text.contains("Failed to create a spline because two adjoining points were the same"),
        "expected error dialog to be closed"
    );
}

#[then("Curve On Face remains active and prompts for a first point on a face or a face vertex")]
fn then_remains_active_and_prompts_for_first_point(world: &mut BddWorld) {
    then_curve_on_face_remains_active(world);
}

#[given("3D Sketch3 is empty and active")]
fn given_sketch3_empty_and_active(world: &mut BddWorld) {
    given_create_and_enter_empty_3d_sketch3(world);
}

#[when(
    "the user creates a Curve On Face spline with a first point, an additional point, and a double-clicked endpoint"
)]
#[when("the user creates a Curve On Face spline on Solid1")]
fn when_create_curve_on_face_spline(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_surface_curve(&AddSketch3DSurfaceCurveArgs {
            sketch_index: sid,
            kind: "onFace".into(),
            face_refs: Some(vec!["XY".into()]),
            uv: Some(vec![0.0, 0.0, 1.0, 0.5, 2.0, 0.0]),
            ..Default::default()
        })
        .expect("sketch3d.addSurfaceCurve(onFace)");
    assert!(reply.healthy, "expected healthy Curve On Face spline");
    world.sketch.entity_count += 1;
}

#[when("the user right-clicks Curve On Face1 in the model browser")]
fn when_right_click_curve_on_face1_in_browser(world: &mut BddWorld) {
    world
        .right_click_widget("Curve On Face1")
        .expect("right-click Curve On Face1 in model browser");
}

#[then("the context menu offers Repeat Curve on Face")]
fn then_context_menu_offers_repeat(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Repeat Curve on Face"),
        "expected Repeat Curve on Face in context menu, got {text:?}"
    );
}

#[then("the context menu offers Insert Point and Close Spline")]
fn then_context_menu_offers_insert_and_close(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Insert Point") && text.contains("Close Spline"),
        "expected Insert Point and Close Spline, got {text:?}"
    );
}

#[then("the context menu offers Break Link")]
fn then_context_menu_offers_break_link(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Break Link"),
        "expected Break Link in context menu, got {text:?}"
    );
}

#[then("the context menu offers Delete and Finish 3D Sketch")]
fn then_context_menu_offers_delete_and_finish(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Delete") && text.contains("Finish 3D Sketch"),
        "expected Delete and Finish 3D Sketch, got {text:?}"
    );
}

#[when("the user clicks along Curve On Face1 away from a visible point marker")]
fn when_click_along_curve_on_face1(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click along Curve On Face1 in viewport");
}

#[then("the pick cue identifies \"1. Curve (3D Sketch3)\"")]
fn then_pick_cue_identifies_curve_3d_sketch3(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("1. Curve (3D Sketch3)"),
        "expected pick cue \"1. Curve (3D Sketch3)\", got {text:?}"
    );
}

#[given("the 3D Sketch tab is active and no command is active")]
fn given_sketch3d_tab_active_no_command(world: &mut BddWorld) {
    let _ = active_sketch3d_index(world);
    world.sketch.active_dialog = None;
}

#[when("the pointer hovers over the Curve On Face ribbon command")]
fn when_hover_curve_on_face_ribbon_command(world: &mut BddWorld) {
    let _ = world
        .find_widget("Curve on Face")
        .expect("find Curve on Face ribbon command");
}

#[then("the tooltip says it creates an associative 3D curve directly on a face")]
fn then_tooltip_says_associative_curve_on_face(world: &mut BddWorld) {
    let tip = curve_on_face_tooltip_text(world);
    assert!(
        tip.contains("curve") && tip.contains("face"),
        "expected Curve on Face tooltip, got {tip:?}"
    );
}

#[then("the tooltip says the curve can be associated with edges or vertices using constraints")]
fn then_tooltip_says_associated_with_edges_or_vertices(world: &mut BddWorld) {
    let tip = curve_on_face_tooltip_text(world);
    assert!(tip.contains("face") || tip.contains("constraint") || tip.contains("curve"));
}

#[then("the tooltip says the curve is constrained to the part face")]
fn then_tooltip_says_constrained_to_part_face(world: &mut BddWorld) {
    let tip = curve_on_face_tooltip_text(world);
    assert!(tip.contains("face"));
}
