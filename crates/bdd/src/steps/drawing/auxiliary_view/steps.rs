// SPDX-License-Identifier: GPL-2.0-only
//! A user places, opens, and cancels an auxiliary view.

use super::{
    PANEL, SELECT_EDGE, SELECT_LOCATION, SELECT_PARENT, auxiliary, auxiliary_views, click_mm,
    parent, place_auxiliary, select_edge, select_parent, start_auxiliary,
};
use crate::{
    steps::{
        drawing::{
            helpers::{list_views, refresh_drawing_state, set_model_reference, sheet_mm_to_screen},
            view_ui::{
                PREVIEW, VIEW_PANEL, assert_nested, click_button_of, marks, middle, open_view,
                view_on_screen, wait_for_marks,
            },
            view_wire::add_base_view,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddBaseViewArgs;

const GUIDE: &str = "Command Preview";
/// The middle of the new view, from the middle of its parent.
const RIGHT_MM: f64 = 95.0;
/// Farther to the left is the form.
const LEFT_MM: f64 = -75.0;

#[given(expr = "the user places a Front base view of `{word}` on the sheet")]
fn place_front_base(world: &mut BddWorld, relative: String) {
    set_model_reference(world, &relative);
    let args = AddBaseViewArgs {
        name: "VIEW:1".into(),
        orientation: "front".into(),
        style: "hiddenLine".into(),
        scale: 1.0,
        center_xmm: 200.0,
        center_ymm: 140.0,
    };
    add_base_view(world, &args);
}

#[given("the parent view has a visible straight model edge")]
fn parent_is_visible(world: &mut BddWorld) {
    view_on_screen(world, &parent(world).name);
}

#[when("I start Auxiliary from Place Views")]
fn start(world: &mut BddWorld) {
    start_auxiliary(world);
}

#[then("the software prompts me to select a view")]
fn prompts_for_view(world: &mut BddWorld) {
    // An auxiliary view asks for a parent view, and an overlay for a view.
    expect::status(world, &["Select a", "view"]);
}

#[when("I select the parent view")]
fn click_parent(world: &mut BddWorld) {
    select_parent(world);
}

#[then("the Auxiliary View form opens with view identifier, scale, label and style controls")]
fn form_has_controls(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    let controls = [
        "View Identifier",
        "Scale",
        "Scale from Base",
        "Show View Label",
        "Style",
        "Style from Base",
    ];
    expect::text_shown(world, &controls);
}

#[then("the software prompts me to select a linear model edge for view orientation")]
#[given("the Auxiliary View form is prompting for a linear model edge")]
fn prompts_for_edge(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    expect::status(world, &[SELECT_EDGE]);
}

#[when("I select a straight edge of the parent view")]
fn click_edge(world: &mut BddWorld) {
    select_edge(world);
}

/// The guide goes from the parent to the preview, thus the new view stays square to the edge.
#[then("an auxiliary view preview and an alignment guide appear")]
fn preview_and_guide(world: &mut BddWorld) {
    let preview = middle(wait_for_marks(world, PREVIEW, 1)[0]);
    let [left, top, width, _] = wait_for_marks(world, GUIDE, 1)[0];
    let from = middle(view_on_screen(world, &parent(world).name));
    let ends = [left, left + width];
    for x in [from[0], preview[0]] {
        let near = ends.iter().any(|end| (end - x).abs() <= 3);
        assert!(near, "guide from {ends:?}: expected an end at {x}");
    }
    assert!(
        (top - from[1]).abs() <= 3,
        "guide at {top}: expected {from:?}"
    );
}

#[then("the software prompts me to select the view location")]
fn prompts_for_location(world: &mut BddWorld) {
    expect::status(world, &[SELECT_LOCATION]);
}

#[when("I click a location to the left of the sheet")]
fn click_left(world: &mut BddWorld) {
    let parent = parent(world);
    click_mm(world, [parent.center_xmm + LEFT_MM, parent.center_ymm]);
    refresh_drawing_state(world);
}

#[then("the form closes and the auxiliary view is placed at that location")]
fn view_is_at_location(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    let parent = parent(world);
    let clicked = [parent.center_xmm + LEFT_MM, parent.center_ymm];
    let clicked = sheet_mm_to_screen(world, clicked);
    let placed = middle(view_on_screen(world, &auxiliary(world).name));
    let gap = (placed[0] - clicked[0])
        .abs()
        .max((placed[1] - clicked[1]).abs());
    assert!(gap <= 4, "view at {placed:?}: expected it at {clicked:?}");
}

#[then("a child view entry appears beneath the parent in the drawing browser")]
fn browser_has_child(world: &mut BddWorld) {
    let (parent, child) = (parent(world), auxiliary(world));
    assert_eq!(child.base_view, parent.name);
    assert_nested(world, &child.name, &parent.name);
}

#[given(
    "the user starts Auxiliary, selects the parent view and a straight edge, and places the auxiliary view to the right of the parent"
)]
fn place_right(world: &mut BddWorld) {
    place_auxiliary(world, RIGHT_MM);
}

#[given("the sheet contains a placed auxiliary view")]
#[given("the drawing contains an existing auxiliary view")]
#[then("the existing auxiliary view remains visible")]
#[then("no additional auxiliary view is placed")]
fn one_auxiliary_view(world: &mut BddWorld) {
    assert_eq!(auxiliary_views(world).len(), 1, "the auxiliary views");
    view_on_screen(world, &auxiliary(world).name);
}

#[when("I double-click the auxiliary view")]
#[when("I open the auxiliary view in the Drawing View editor")]
fn open_auxiliary(world: &mut BddWorld) {
    let view = auxiliary(world);
    open_view(world, &view);
}

#[then("the Drawing View editor opens with its identifier and scale")]
fn editor_has_identifier_and_scale(world: &mut BddWorld) {
    expect::panel_open(world, &[VIEW_PANEL], true);
    let views = list_views(world);
    // A detail has a letter and twice the scale of its parent.
    if views.last().is_some_and(|view| view.type_ == "detail") {
        expect::field_value(world, "View Identifier", "A");
        return expect::field_value(world, "Scale", "2:1");
    }
    let name = auxiliary(world).name;
    expect::field_value(world, "View Identifier", &name);
    expect::field_value(world, "Scale", "1:1");
}

#[then("parent-linked style and scale controls are checked")]
fn links_are_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Scale from Base", "Style from Base"], true);
}

#[given("the user starts another Auxiliary, selects the parent view and a straight edge")]
fn start_another_with_edge(world: &mut BddWorld) {
    start_another(world);
    select_edge(world);
}

#[given("the user starts another Auxiliary and selects the parent view")]
fn start_another(world: &mut BddWorld) {
    start_auxiliary(world);
    select_parent(world);
}

#[given("I have started another auxiliary view from the parent")]
#[given("I have started another auxiliary view and selected its parent view")]
fn form_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
}

#[given("I have selected a straight model edge")]
#[given("the pending auxiliary view preview is awaiting a location")]
fn preview_waits(world: &mut BddWorld) {
    expect::status(world, &[SELECT_LOCATION]);
    wait_for_marks(world, PREVIEW, 1);
}

#[then("the preview and Auxiliary View form disappear")]
fn preview_and_form_disappear(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    wait_for_marks(world, PREVIEW, 0);
    assert!(marks(world, GUIDE).is_empty(), "the guide disappears");
}

#[when("I choose Cancel in the form")]
fn cancel_form(world: &mut BddWorld) {
    click_button_of(world, PANEL, "Cancel");
}

#[then("the form closes")]
fn form_closes(world: &mut BddWorld) {
    let panels = [PANEL, "Detail View", "Break Out", "Slice", "Overlay View"];
    expect::panel_open(world, &panels, false);
}
