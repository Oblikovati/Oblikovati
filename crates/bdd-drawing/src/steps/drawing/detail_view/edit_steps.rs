// SPDX-License-Identifier: GPL-2.0-only
//! The steps that change the fence, the boundary and the scale of a detail (#4434).

use super::{
    ENLARGEMENT, FENCE_MM, RIGHT_MM, assert_drawn, beside_parent, last_detail, place_detail,
};
use crate::{
    steps::{
        drawing::{
            frame_probe::{level_line_part, upright_line_part},
            helpers::{
                click_menu_item_live, list_views, refresh_drawing_state, right_click_until_widget,
            },
            panel_fields::{choose_option, enter_text},
            view_ui::{
                click_button_of, confirm_view_panel, open_view, parent_view, place_large_base_view,
            },
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const MENU: &str = "Edit Detail Properties";
const BOUNDARY: &str = "Display Full Detail Boundary";
const CONNECTION: &str = "Display Connection Line";
const SHOWN_PART: f64 = 0.5;

#[when("I secondary-click its parent fence and choose Edit Detail Properties")]
fn open_properties(world: &mut BddWorld) {
    let at = beside_parent(world, [-FENCE_MM, 0.0]);
    right_click_until_widget(world, at, MENU);
    click_menu_item_live(world, MENU);
}

#[given("the user edits its detail properties, selects the irregular cutout shape and confirms")]
fn make_cutout_irregular(world: &mut BddWorld) {
    open_properties(world);
    choose_option(world, "Cutout Shape", "Irregular");
    confirm_properties(world);
}

fn confirm_properties(world: &mut BddWorld) {
    click_button_of(world, MENU, "OK");
    expect::panel_open(world, &[MENU], false);
    expect::status(world, &["Changed detail"]);
}

#[given("a circular detail uses the irregular cutout shape")]
fn cutout_is_irregular(world: &mut BddWorld) {
    open_properties(world);
    expect::field_value(world, "Fence Shape", "Circular");
    expect::field_value(world, "Cutout Shape", "Irregular");
    click_button_of(world, MENU, "Cancel");
    expect::panel_open(world, &[MENU], false);
}

#[then("a form shows fence shape and cutout shape controls")]
fn form_has_shapes(world: &mut BddWorld) {
    expect::panel_open(world, &[MENU], true);
    expect::field_value(world, "Fence Shape", "Circular");
    expect::field_value(world, "Cutout Shape", "Irregular");
}

#[then("Display Full Detail Boundary and Display Connection Line are disabled")]
fn lines_are_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &[BOUNDARY, CONNECTION], false);
}

#[when("I select the second cutout shape")]
fn select_smooth(world: &mut BddWorld) {
    choose_option(world, "Cutout Shape", "Smooth");
}

#[then("Display Full Detail Boundary becomes enabled")]
fn boundary_is_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &[BOUNDARY], true);
}

#[when("I enable Display Full Detail Boundary")]
fn enable_boundary(world: &mut BddWorld) {
    expect::widget_checked(world, &[BOUNDARY], false);
    click_control(world, BOUNDARY);
    expect::widget_checked(world, &[BOUNDARY], true);
}

#[then("Display Connection Line becomes enabled")]
fn connection_is_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &[CONNECTION], true);
}

#[when("I enable Display Connection Line and confirm")]
fn enable_connection(world: &mut BddWorld) {
    click_control(world, CONNECTION);
    expect::widget_checked(world, &[CONNECTION], true);
    confirm_properties(world);
}

#[then("a full circular boundary appears around the detail view")]
fn detail_has_boundary(world: &mut BddWorld) {
    let radius = ENLARGEMENT * FENCE_MM;
    for side in [-radius, radius] {
        let top = beside_parent(world, [RIGHT_MM[0] + side, 3.0]);
        let bottom = beside_parent(world, [RIGHT_MM[0] + side, 1.0])[1];
        let part = upright_line_part(world, top, bottom);
        assert!(
            part >= SHOWN_PART,
            "the boundary at {side} mm: {part:.2} is shown"
        );
    }
}

#[then("a connection line joins the parent detail indicator to the detail boundary")]
fn detail_has_connection(world: &mut BddWorld) {
    let ends = [FENCE_MM, RIGHT_MM[0] - ENLARGEMENT * FENCE_MM];
    let quarter = 0.25 * (ends[1] - ends[0]);
    for right in [ends[0] + quarter, ends[1] - quarter] {
        let from = beside_parent(world, [right, 0.0]);
        let to = beside_parent(world, [right + 4.0, 0.0])[0];
        let part = level_line_part(world, from, to);
        assert!(
            part >= SHOWN_PART,
            "the connection line at {right} mm: {part:.2} is shown"
        );
    }
}

#[given(
    "the user starts Base View, selects `fixtures/cad/drawing-large-view/large-block.opd`, sets scale to 1:100 and places a second top base view"
)]
fn place_large_base(world: &mut BddWorld) {
    let model = "fixtures/cad/drawing-large-view/large-block.opd";
    place_large_base_view(world, model, "Top", [160.0, 220.0]);
}

#[given(
    "the user creates a rectangular detail on that parent and sets its independent scale to 1:50"
)]
fn place_detail_1_50(world: &mut BddWorld) {
    place_detail(world, "Rectangular", RIGHT_MM);
    open_detail(world);
    enter_text(world, "Scale", "1:50");
    confirm_view_panel(world);
    refresh_drawing_state(world);
}

#[given("a parent view uses scale 1 to 100")]
fn parent_is_1_100(world: &mut BddWorld) {
    let mut bases = list_views(world).into_iter();
    let base = bases.find(|view| view.type_ == "base" && view.scale == 0.01);
    assert!(base.is_some(), "expected a base view with the scale 0.01");
}

#[given("its rectangular detail uses an independent scale of 1 to 50")]
fn detail_is_1_50(world: &mut BddWorld) {
    assert_eq!(last_detail(world).scale, 0.02);
}

#[when("I open the detail in the Drawing View editor")]
#[when("I open the detail view in the Drawing View editor")]
pub(super) fn open_detail(world: &mut BddWorld) {
    let detail = last_detail(world);
    open_view(world, &detail);
}

#[when("I check its scale link to the parent")]
fn link_scale(world: &mut BddWorld) {
    click_control(world, "Scale from Base");
}

#[then("the detail is smaller and its label shows scale 1 to 100")]
fn detail_is_smaller(world: &mut BddWorld) {
    refresh_drawing_state(world);
    assert_eq!(last_detail(world).scale, 0.01);
    expect::label_shown(world, "DETAIL A  SCALE 1:100");
}

#[then("the parent view remains visible")]
fn parent_stays(world: &mut BddWorld) {
    assert_drawn(world, &parent_view(world));
}
