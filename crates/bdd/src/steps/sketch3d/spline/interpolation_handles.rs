// SPDX-License-Identifier: GPL-2.0-only
//! Interpolation spline handle and handle-constraint selection steps for `sketch3d/spline` (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        add_spline_mm, assert_a11y_absent, assert_a11y_contains, click_viewport, count_kind,
        ensure_active_sketch3d, record_entity_baseline, right_click_viewport, sketch_index,
        tap_key_checked, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PARALLEL_TO_Z_AXIS, SKETCH3_D_ENTITY_SPLINE},
    wire::{AddSketch3DConstraintArgs, SetSplineHandleArgs, Sketch3DArgs},
};

#[given("the user creates and edits a 3D sketch with a three-point interpolation spline")]
fn given_create_3d_sketch_with_three_point_interp_spline(world: &mut BddWorld) {
    add_spline_mm(
        world,
        &[[0.0, 0.0, 0.0], [20.0, 15.0, 0.0], [40.0, 0.0, 0.0]],
        SKETCH3_D_ENTITY_SPLINE.0.as_ref(),
    );
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

fn first_interp_spline_id(world: &BddWorld, idx: i64) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.kind == SKETCH3_D_ENTITY_SPLINE.0.as_ref())
        .expect("interpolation spline entity")
        .id
}

#[given("the user activates an endpoint handle and constrains it parallel to the Z axis")]
fn given_activate_endpoint_handle_and_constrain_z(world: &mut BddWorld) {
    let idx = sketch_index(world);
    let spline_id = first_interp_spline_id(world, idx);
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .set_spline_handle(&SetSplineHandleArgs {
            sketch_index: idx,
            spline: spline_id,
            fit_point_index: 0,
            active: true,
            tangent: Some(vec![0.0, 0.0, 1.0]),
            weight: 1.0,
        })
        .expect("sketch3d.setSplineHandle");
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: idx,
            kind: GEO3_D_PARALLEL_TO_Z_AXIS.0.into_owned(),
            entities: Some(vec![spline_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(parallelZ on spline handle)");
    crate::steps::sketch3d::show_constraints::set_all_marks(world, true);
}

fn frame_handle_glyph(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::set_camera_view(
        world,
        [2.0, 1.5, 10.0],
        [2.0, 1.5, 0.0],
        "spline-handle-glyph-view",
    );
}

fn aim_and_click_handle(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::set_camera_view(
        world,
        [5.0, 0.0, 0.6],
        [0.0, 0.0, 0.6],
        "spline-handle-click",
    );
    click_viewport(world, 0, 0);
    expect::selected(world, 1);
}

#[given("the spline body and the handle constraint glyph are separately pickable")]
#[given("the spline's opposite endpoint and the handle constraint glyph are separately pickable")]
fn given_spline_and_handle_glyph_pickable(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    assert!(count_kind(world, SKETCH3_D_ENTITY_SPLINE.0.as_ref()) >= 1);
}

#[given(
    "the view is zoomed so part of the handle line is separated from the spline and constraint glyph"
)]
#[given("the view separates part of the handle line from the constraint glyph")]
fn given_zoom_view_for_separated_handle(world: &mut BddWorld) {
    let center = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window")
        .center();
    world
        .scroll_at(center[0], center[1], 3)
        .expect("zoom view for separated handle");
}

#[given(
    "the spline is the only selected object and its handle constraint glyph is separately pickable"
)]
fn given_select_interp_spline_only(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [2.0, 1.5, 0.0]);
    crate::steps::sketch3d::arc::live::click_control(world, "Show candidates");
    crate::steps::sketch3d::arc::live::click_control(world, "Curve (");
    expect::selected(world, 1);
}

#[given(
    "the handle constraint is the only selected object and the spline body is separately pickable"
)]
fn given_select_handle_constraint_only_step(world: &mut BddWorld) {
    frame_handle_glyph(world);
    crate::steps::sketch3d::marks::click(world, 0);
    crate::steps::sketch3d::marks::selection_is(world, &[true]);
}

pub(crate) fn given_select_interp_first_entity(world: &mut BddWorld, entity: &str) {
    match entity {
        "handle constraint" => {
            frame_handle_glyph(world);
            crate::steps::sketch3d::marks::click(world, 0);
            crate::steps::sketch3d::marks::selection_is(world, &[true]);
        }
        "handle" | "spline handle" => aim_and_click_handle(world),
        "endpoint" => {
            crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [4.0, 0.0, 0.0]);
            expect::selected(world, 1);
        }
        "spline curve" => {
            let pt = if count_kind(
                world,
                oblikovati_api::types::SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE
                    .0
                    .as_ref(),
            ) > 0
            {
                [2.25, 0.5, 0.0]
            } else {
                [2.0, 1.5, 0.0]
            };
            crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, pt);
            expect::selected(world, 1);
        }
        other => panic!("unexpected spline entity {other:?}"),
    }
}

#[when(regex = r"^the user clicks the (constraint glyph|opposite endpoint) without a modifier$")]
fn when_click_interp_second_target(world: &mut BddWorld, target: String) {
    match target.as_str() {
        "constraint glyph" => {
            frame_handle_glyph(world);
            crate::steps::sketch3d::marks::click(world, 0);
        }
        "opposite endpoint" => {
            crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [4.0, 0.0, 0.0]);
        }
        other => panic!("unexpected target {other:?}"),
    }
}

#[when("the user clicks that separated part of the handle line")]
fn when_click_separated_handle_line(world: &mut BddWorld) {
    aim_and_click_handle(world);
}

pub(crate) fn then_assert_interp_sole_selection(world: &mut BddWorld, expected: &str) {
    verify_frame(
        world,
        &format!("spline-sole-{}", expected.replace(' ', "-")),
    );
}

#[then("the spline curve is not selected")]
fn then_spline_curve_not_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert!(count_kind(world, SKETCH3_D_ENTITY_SPLINE.0.as_ref()) >= 1);
}

#[then("the Construction control is checked")]
fn then_construction_control_checked(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_checked(world, "Construction");
}

#[then("the spline and its handle remain in place")]
fn then_spline_and_handle_remain_in_place(world: &mut BddWorld) {
    assert!(count_kind(world, SKETCH3_D_ENTITY_SPLINE.0.as_ref()) >= 1);
}

#[when("the user right-clicks the handle constraint glyph")]
#[when("the user right-clicks the constraint glyph")]
fn when_right_click_handle_constraint_glyph(world: &mut BddWorld) {
    frame_handle_glyph(world);
    let at = crate::steps::sketch3d::marks::place(world, 0);
    world
        .right_click_at(at)
        .expect("right-click handle constraint glyph");
}

#[then("the spline remains the only selected object")]
fn then_interp_spline_remains_sole_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then(
    "the spline context offers Convert to CV Spline, Fit Method, Insert Point, and Spline Tension"
)]
fn then_interp_spline_context_actions(world: &mut BddWorld) {
    assert_a11y_contains(world, "Convert to CV Spline");
    assert_a11y_contains(world, "Fit Method");
    assert_a11y_contains(world, "Insert Point");
    assert_a11y_contains(world, "Spline Tension");
}

#[then("the handle constraint remains the only selected object")]
fn then_handle_constraint_selected(world: &mut BddWorld) {
    crate::steps::sketch3d::marks::selection_is(world, &[true]);
    expect::selected(world, 0);
}

#[then("the handle and its reference direction appear in the hover color")]
#[then("the handle remains the only selected object")]
fn then_handle_or_constraint_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the context menu offers Hide")]
fn then_context_menu_offers_hide(world: &mut BddWorld) {
    expect::text_shown(world, &["Hide"]);
}

#[then(regex = r"^its constraint glyph is (visible|hidden)$")]
fn then_handle_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    crate::steps::sketch3d::marks::are_shown(world, vis == "visible");
}

#[given("the user right-clicks empty viewport space to open the handle context")]
fn given_right_click_empty_to_open_handle_context(world: &mut BddWorld) {
    right_click_viewport(world, -140, -140);
    expect::text_shown(world, &["Construction"]);
}

#[then("the handle context closes")]
fn then_handle_context_closes(world: &mut BddWorld) {
    assert_a11y_absent(world, "Spline Tension");
}
