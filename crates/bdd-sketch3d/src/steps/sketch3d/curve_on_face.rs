// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Curve On Face (`features/sketch3d/curve-on-face`) (#4303).

use super::constraint_ops::{
    active_sketch3d, assert_tooltip_any, assert_ui_absent, assert_ui_contains, bodies_list,
    create_named_sketch3d, set_camera_view, start_tool, status_text,
};
use super::{curve_on_face_look, pick_colour};
use crate::steps::expect;
use crate::wait::wait_until_or_last;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{types::SKETCH3_D_ENTITY_ON_FACE, wire::AddSketch3DSurfaceCurveArgs};

/// The places of the points after the first one, from the middle of the window.
const ADDITIONAL_POINTS: [[i16; 2]; 2] = [[-24, 6], [-8, -14]];
/// The two points of the curve that has a third point at the place of the second one.
const TWO_POINTS: [[i16; 2]; 2] = [[-20, 0], [20, 0]];
/// A place over the face of the solid that looks to positive Z.
const FACE_PLACE: [f64; 3] = [-2.5, -1.25, 0.0];
const CURVE_TIME: std::time::Duration = std::time::Duration::from_secs(3);
/// The longest time between the presses of one double-click, and some more.
const DOUBLE_CLICK_TIME: std::time::Duration = std::time::Duration::from_millis(600);
const DUP_POINT_ERR: &str = "Failed to create a spline because two adjoining points were the same";

#[given("the user creates and enters an empty 3D Sketch3")]
#[given("3D Sketch3 is empty and active")]
fn given_create_and_enter_empty_3d_sketch3(world: &mut BddWorld) {
    let _ = create_named_sketch3d(world, "3D Sketch3");
    world.sketch.entity_count = 0;
}

#[given("Solid1 has a visible planar face")]
fn given_solid1_has_visible_planar_face(world: &mut BddWorld) {
    assert!(bodies_list(world).iter().any(|b| b.visible && b.faces >= 1));
}

#[when("the user clicks Curve On Face in the 3D Sketch ribbon's Draw panel")]
fn when_click_curve_on_face_in_draw_panel(world: &mut BddWorld) {
    start_tool(world, "Curve on Face", "Curve on Face");
}

#[then("the command prompts for a first point on a face or a face vertex")]
fn then_prompts_for_first_point_on_face(world: &mut BddWorld) {
    let is_prompt = |text: &String| {
        let text = text.to_ascii_lowercase();
        text.contains("first point") && text.contains("face")
    };
    let prompt = wait_until_or_last(CURVE_TIME, || status_text(world), is_prompt);
    assert!(is_prompt(&prompt), "got {prompt:?}");
}

#[when("the user clicks a point on the face")]
fn when_click_first_point_on_face(world: &mut BddWorld) {
    look_at_face(world);
    pick_colour::note(world);
    super::shared_live::click_viewport_offset(world, 0, 0);
}

/// The middle of the window is then on the face, and not on a corner of the solid.
fn look_at_face(world: &mut BddWorld) {
    let [x, y, z] = FACE_PLACE;
    set_camera_view(world, [x, y, z + 15.0], FACE_PLACE, "curve-on-face");
}

/// Each point is at a different place, because two equal points in sequence make no curve.
#[when("the user clicks additional points on the face")]
fn when_click_additional_points_on_face(world: &mut BddWorld) {
    for [x, y] in ADDITIONAL_POINTS {
        super::shared_live::click_viewport_offset(world, x, y);
    }
}

#[when("the user clicks along Curve On Face1 away from a visible point marker")]
fn when_click_along_curve_on_face_body(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let curve = super::constraint_ops::first_entity_of_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_ON_FACE.0.as_ref(),
    );
    let pts = curve.points.as_deref().unwrap_or(&[]);
    let p0 = pts.first().and_then(Option::as_deref).unwrap_or(&[0.0; 3]);
    let p1 = pts
        .get(1)
        .and_then(Option::as_deref)
        .unwrap_or(&[1.0, 0.5, 0.0]);
    let target = [
        (p0[0] + p1[0]) * 0.5,
        (p0[1] + p1[1]) * 0.5,
        (p0[2] + p1[2]) * 0.5,
    ];
    super::constraint_ops::aim_and_click_3d_point(world, target);
}

#[then("the face is highlighted green")]
fn then_face_is_highlighted(world: &mut BddWorld) {
    pick_colour::is_highlighted(world);
}

/// The first click is in the middle of the window.
fn clicked_places() -> Vec<[i16; 2]> {
    [[0, 0]].into_iter().chain(ADDITIONAL_POINTS).collect()
}

#[then("a spline preview follows the selected points on the face")]
fn then_preview_follows_the_points(world: &mut BddWorld) {
    curve_on_face_look::preview_connects(world, &clicked_places());
}

#[then("cyan point markers appear at the selected points")]
fn then_points_are_marked(world: &mut BddWorld) {
    curve_on_face_look::points_are_marked(world, &clicked_places());
}

#[then("the second point is the current spline endpoint")]
fn then_second_point_is_the_endpoint(world: &mut BddWorld) {
    curve_on_face_look::points_are_marked(world, &TWO_POINTS);
    curve_on_face_look::preview_connects(world, &TWO_POINTS);
}

#[when("the user double-clicks a new endpoint on the face")]
#[when("the user double-clicks that same endpoint")]
fn when_double_click_endpoint_on_face(world: &mut BddWorld) {
    // A press soon after the last click is the end of a double-click there, and not a new one.
    std::thread::sleep(DOUBLE_CLICK_TIME);
    super::shared_live::double_click_viewport_offset(world, 20, 0);
}

/// The first click, the additional clicks, and the double-click give one point each.
#[then("a Curve On Face1 entry appears under 3D Sketch3")]
fn then_curve_on_face1_has_the_clicked_points(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let kind = SKETCH3_D_ENTITY_ON_FACE.0.as_ref();
    let wanted = ADDITIONAL_POINTS.len() + 2;
    let points = || {
        let curves = super::shared_live::sketch3d_entities(world, sid).into_iter();
        let mut curves = curves.filter(|entity| entity.kind == kind);
        curves
            .next()
            .and_then(|curve| curve.points)
            .map(|it| it.len())
    };
    let made = wait_until_or_last(CURVE_TIME, points, |count| *count == Some(wanted));
    assert_eq!(made, Some(wanted), "points of Curve On Face1");
}

#[then("Curve On Face1 appears under 3D Sketch3")]
#[then("the curve remains visible on the face")]
#[then("Curve On Face1 is visible on Solid1")]
fn then_curve_on_face1_visible(world: &mut BddWorld) {
    expect::solid_visible(world);
    curve_on_face_look::curve_is_drawn(world);
}

#[then("Curve On Face remains active for another placement")]
#[then("Curve On Face remains active and prompts for a first point on a face or a face vertex")]
fn then_curve_on_face_remains_active(world: &mut BddWorld) {
    assert!(
        !crate::steps::sketch3d::shared_live::status_text(world).eq_ignore_ascii_case("Ready"),
        "expected {} active",
        "Curve on Face"
    );
    then_prompts_for_first_point_on_face(world);
}

#[given("3D Sketch3 is empty and the solid top face is visible")]
fn given_sketch3_empty_and_top_face_visible(world: &mut BddWorld) {
    given_create_and_enter_empty_3d_sketch3(world);
    given_solid1_has_visible_planar_face(world);
}

#[when("the user clicks two distinct points on the face")]
fn when_click_two_distinct_points_on_face(world: &mut BddWorld) {
    look_at_face(world);
    for [x, y] in TWO_POINTS {
        super::shared_live::click_viewport_offset(world, x, y);
    }
}

#[then("a Create Curve on Face error dialog opens")]
fn then_create_curve_on_face_error_dialog_opens(world: &mut BddWorld) {
    let shown = wait_until_or_last(
        CURVE_TIME,
        || crate::steps::sketch3d::shared_live::accessible_text(world),
        |text| text.contains("Create Curve on Face"),
    );
    assert!(
        shown.contains("Create Curve on Face"),
        "error dialog: expected its title, got {shown:?}"
    );
}

#[then("the dialog says \"Failed to create a spline because two adjoining points were the same\"")]
fn then_dialog_says_adjoining_duplicate(world: &mut BddWorld) {
    assert_ui_contains(world, &[DUP_POINT_ERR]);
}

#[then("the error dialog closes")]
fn then_error_dialog_closes(world: &mut BddWorld) {
    assert_ui_absent(world, DUP_POINT_ERR);
}

#[when(
    "the user creates a Curve On Face spline with a first point, an additional point, and a double-clicked endpoint"
)]
#[when("the user creates a Curve On Face spline on Solid1")]
fn when_create_curve_on_face_spline(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let args = AddSketch3DSurfaceCurveArgs {
        sketch_index: sid,
        kind: "onFace".into(),
        face_refs: Some(vec!["XY".into()]),
        uv: Some(vec![0.0, 0.0, 1.0, 0.5, 2.0, 0.0]),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let reply = c
        .sketch3_d()
        .add_surface_curve(&args)
        .expect("addSurfaceCurve(onFace)");
    assert!(reply.healthy, "expected healthy Curve On Face spline");
    world.sketch.entity_count += 1;
}

#[when("the user right-clicks Curve On Face1 in the model browser")]
fn when_right_click_curve_on_face1_in_browser(world: &mut BddWorld) {
    world
        .right_click_widget("Curve On Face1")
        .expect("right-click Curve On Face1");
}

#[then("the context menu offers Repeat Curve on Face")]
fn then_context_menu_offers_repeat(world: &mut BddWorld) {
    assert_ui_contains(world, &["Repeat Curve on Face"]);
}

#[then("the context menu offers Insert Point and Close Spline")]
fn then_context_menu_offers_insert_and_close(world: &mut BddWorld) {
    assert_ui_contains(world, &["Insert Point", "Close Spline"]);
}

#[then("the context menu offers Break Link")]
fn then_context_menu_offers_break_link(world: &mut BddWorld) {
    assert_ui_contains(world, &["Break Link"]);
}

#[then("the context menu offers Delete and Finish 3D Sketch")]
fn then_context_menu_offers_delete_and_finish(world: &mut BddWorld) {
    assert_ui_contains(world, &["Delete", "Finish 3D Sketch"]);
}

#[then("the pick cue identifies \"1. Curve (3D Sketch3)\"")]
fn then_pick_cue_identifies_curve_3d_sketch3(world: &mut BddWorld) {
    assert_ui_contains(world, &["1. Curve (3D Sketch3)"]);
}

#[given("the 3D Sketch tab is active and no command is active")]
fn given_sketch3d_tab_active_no_command(world: &mut BddWorld) {
    let _ = active_sketch3d(world);
}

#[when("the pointer hovers over the Curve On Face ribbon command")]
fn when_hover_curve_on_face_ribbon_command(world: &mut BddWorld) {
    super::constraint_ops::hover_panel_button(world, "Draw", "Curve on Face");
}

#[then("the tooltip says it creates an associative 3D curve directly on a face")]
fn then_tooltip_tells_the_result(world: &mut BddWorld) {
    let wanted = "associative 3d curve directly on a face";
    assert_tooltip_any(world, "Curve On Face", &[wanted]);
}

#[then("the tooltip says the curve can be associated with edges or vertices using constraints")]
fn then_tooltip_tells_the_constraints(world: &mut BddWorld) {
    assert_tooltip_any(world, "Curve On Face", &["edges or vertices"]);
    assert_tooltip_any(world, "Curve On Face", &["use constraints"]);
}

#[then("the tooltip says the curve is constrained to the part face")]
fn then_tooltip_tells_the_face(world: &mut BddWorld) {
    let wanted = "constrained to the face of the part";
    assert_tooltip_any(world, "Curve On Face", &[wanted]);
}
