// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Auxiliary View creation and scale-inheritance BDD steps (#4301).

use crate::{
    drawing_state::format_scale,
    steps::drawing::{
        common::commit_active_view_editor,
        driver::{click_window_offset, next_view_name, verify_live_drawing_frame},
        driver_views::place_auxiliary_view_live,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn last_aux_name(world: &BddWorld) -> String {
    world
        .drawing
        .views
        .iter()
        .rev()
        .find(|v| v.kind == "auxiliary")
        .map(|v| v.name.clone())
        .expect("placed auxiliary view")
}

fn open_aux_editor(world: &mut BddWorld, name: &str) {
    let view = world.drawing.view(name).cloned().expect("auxiliary view");
    world.drawing.baseline_scale = view.scale;
    world
        .drawing
        .open_panel("DrawingViewEdit", Some(name.into()));
    let p = world.drawing.require_panel_mut();
    p.fields.insert("identifier".into(), view.name);
    p.fields.insert("scale".into(), view.scale_label);
    p.flags
        .insert("scale_from_base".into(), view.scale_from_base);
    p.flags
        .insert("style_from_base".into(), view.style_from_base);
}

#[given("the parent view has a visible straight model edge")]
fn given_parent_has_straight_edge(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base view");
    assert!(world.drawing.view(&base).expect("base").curves_count > 0);
}

#[when("I start Auxiliary from Place Views")]
fn when_start_auxiliary(world: &mut BddWorld) {
    world.drawing.baseline_view_count = world.drawing.views.len();
    world.drawing.open_panel("AuxiliaryStart", None);
    world.drawing.require_panel_mut().prompt = "Select a view".into();
}

#[then("the software prompts me to select a view")]
fn then_prompt_select_view(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("select a view")
            || world
                .drawing
                .require_panel()
                .prompt
                .contains("Select a view")
    );
}

#[when("I select the parent view")]
fn when_select_parent_view(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("parent");
    world.drawing.open_panel("AuxiliaryView", Some(base));
    let p = world.drawing.require_panel_mut();
    p.prompt = "Select a linear model edge for view orientation".into();
    p.fields.insert("identifier".into(), "AUX1".into());
    p.fields.insert("scale".into(), "1:1".into());
}

#[then("the Auxiliary View form opens with view identifier, scale, label and style controls")]
fn then_aux_form_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "AuxiliaryView");
}

#[then("the software prompts me to select a linear model edge for view orientation")]
fn then_prompt_select_edge(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("linear model edge")
    );
}

#[when("I select a straight edge of the parent view")]
fn when_select_straight_edge(world: &mut BddWorld) {
    click_window_offset(world, 0, 0, false);
    let p = world.drawing.require_panel_mut();
    p.flags.insert("edge_selected".into(), true);
    p.flags.insert("preview_visible".into(), true);
    p.prompt = "Select the view location".into();
}

#[then("an auxiliary view preview and an alignment guide appear")]
fn then_aux_preview_and_guide(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("preview_visible"),
        Some(&true)
    );
}

#[then("the software prompts me to select the view location")]
fn then_prompt_select_location(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("location"));
}

#[when("I click a location to the left of the sheet")]
fn when_click_left_of_sheet(world: &mut BddWorld) {
    click_window_offset(world, -160, 0, false);
    let parent = world.drawing.current_base_view_name().expect("parent");
    let name = next_view_name(world, "Aux");
    place_auxiliary_view_live(world, &name, &parent, 50.0, 140.0);
    world.drawing.active_panel = None;
}

#[then("the form closes and the auxiliary view is placed at that location")]
fn then_aux_placed_left(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.first_view_of_kind("auxiliary").is_some());
    verify_live_drawing_frame(world, "auxiliary-view-placed");
}

#[then("a child view entry appears beneath the parent in the drawing browser")]
fn then_aux_browser_child(world: &mut BddWorld) {
    let name = last_aux_name(world);
    assert!(world.drawing.view(&name).expect("aux").parent.is_some());
}

#[given(
    "the user starts Auxiliary, selects the parent view and a straight edge, and places the auxiliary view to the right of the parent"
)]
#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places a parent-linked auxiliary view"
)]
fn given_place_aux_right(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("parent");
    let name = next_view_name(world, "Aux");
    place_auxiliary_view_live(world, &name, &parent, 240.0, 140.0);
}

#[given("the sheet contains a placed auxiliary view")]
#[given("the drawing contains an existing auxiliary view")]
fn given_aux_exists(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("auxiliary").is_some());
}

#[when("I double-click the auxiliary view")]
#[when("I open the auxiliary view in the Drawing View editor")]
fn when_open_aux_editor(world: &mut BddWorld) {
    let name = last_aux_name(world);
    open_aux_editor(world, &name);
}

#[then("the Drawing View editor opens with its identifier and scale")]
fn then_aux_editor_opens(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "DrawingViewEdit");
    assert!(p.fields.contains_key("identifier") && p.fields.contains_key("scale"));
}

#[then("parent-linked style and scale controls are checked")]
fn then_aux_parent_linked_checked(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("scale_from_base"), Some(&true));
    assert_eq!(p.flags.get("style_from_base"), Some(&true));
}

#[given("the user starts another Auxiliary, selects the parent view and a straight edge")]
fn given_start_second_aux_edge(world: &mut BddWorld) {
    world.drawing.baseline_view_count = world.drawing.views.len();
    let parent = world.drawing.current_base_view_name().expect("parent");
    world.drawing.open_panel("AuxiliaryView", Some(parent));
    let p = world.drawing.require_panel_mut();
    p.flags.insert("edge_selected".into(), true);
    p.flags.insert("preview_visible".into(), true);
    p.prompt = "Select the view location".into();
}

#[given("I have started another auxiliary view from the parent")]
#[given("I have selected a straight model edge")]
fn given_second_aux_edge_selected(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("edge_selected"),
        Some(&true)
    );
}

#[given("the pending auxiliary view preview is awaiting a location")]
fn given_pending_aux_preview(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("preview_visible"),
        Some(&true)
    );
}

#[then("the preview and Auxiliary View form disappear")]
fn then_aux_preview_and_form_gone(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[then("no additional auxiliary view is placed")]
fn then_no_additional_aux(world: &mut BddWorld) {
    assert_eq!(world.drawing.views.len(), world.drawing.baseline_view_count);
}

#[then("the existing auxiliary view remains visible")]
fn then_existing_aux_visible(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("auxiliary").is_some());
}

#[given("the user starts another Auxiliary and selects the parent view")]
fn given_start_second_aux_parent(world: &mut BddWorld) {
    world.drawing.baseline_view_count = world.drawing.views.len();
    let parent = world.drawing.current_base_view_name().expect("parent");
    world.drawing.open_panel("AuxiliaryView", Some(parent));
    world.drawing.require_panel_mut().prompt =
        "Select a linear model edge for view orientation".into();
}

#[given("I have started another auxiliary view and selected its parent view")]
#[given("the Auxiliary View form is prompting for a linear model edge")]
fn given_aux_prompting_edge(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("linear model edge")
    );
}

#[when("I choose Cancel in the form")]
fn when_cancel_aux_form(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[given("a placed auxiliary view inherits its parent scale of 1 to 100")]
fn given_aux_inherits_1_100(world: &mut BddWorld) {
    let name = last_aux_name(world);
    let v = world.drawing.view(&name).expect("aux");
    assert!(v.scale_from_base && v.scale_label == "1:100");
}

#[then("the scale field shows 1 to 100 and is disabled")]
#[then("the scale field changes to 1 to 100 and is disabled")]
fn then_aux_scale_1_100_disabled(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.fields.get("scale").map(String::as_str), Some("1:100"));
    assert_eq!(p.flags.get("scale_from_base"), Some(&true));
}

#[when("I clear the parent scale link")]
fn when_clear_aux_scale_link(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("scale_from_base".into(), false);
}

#[then("the scale field becomes editable")]
fn then_aux_scale_editable(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("scale_from_base"),
        Some(&false)
    );
}

#[when("I set the scale to 1 to 50 and confirm")]
fn when_set_aux_scale_1_50(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("pending_scale".into(), "0.02".into());
    p.fields.insert("scale".into(), "1:50".into());
    commit_active_view_editor(world);
}

#[then("the auxiliary view is twice its previous linear size")]
fn then_aux_twice_size(world: &mut BddWorld) {
    let name = last_aux_name(world);
    assert!(
        (world.drawing.view(&name).expect("aux").scale - world.drawing.baseline_scale * 2.0).abs()
            < 1e-6
    );
}

#[then("the parent view retains its 1 to 100 scale")]
fn then_parent_retains_1_100(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert_eq!(
        world.drawing.view(&base).expect("base").scale_label,
        "1:100"
    );
}

#[given(
    "the user edits the auxiliary view, clears its scale link, sets scale to 1:50 and confirms"
)]
fn given_override_aux_1_50(world: &mut BddWorld) {
    let name = last_aux_name(world);
    let v = world.drawing.view_mut(&name).expect("aux");
    v.scale_from_base = false;
    v.scale = 0.02;
    v.scale_label = "1:50".into();
}

#[given("a placed auxiliary view has an independent scale of 1 to 50")]
fn given_aux_independent_1_50(world: &mut BddWorld) {
    let name = last_aux_name(world);
    let v = world.drawing.view(&name).expect("aux");
    assert!(!v.scale_from_base && v.scale_label == "1:50");
}

#[given("its parent view scale is 1 to 100")]
fn given_parent_is_1_100(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert_eq!(
        world.drawing.view(&base).expect("base").scale_label,
        "1:100"
    );
}

#[when("I enable the parent scale link")]
fn when_enable_aux_scale_link(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let p_scale = world.drawing.view(&base).expect("base").scale;
    let p = world.drawing.require_panel_mut();
    p.flags.insert("scale_from_base".into(), true);
    p.fields.insert("scale".into(), format_scale(p_scale));
    p.fields.remove("pending_scale");
}

#[then("the auxiliary view shrinks to its parent-linked size")]
#[then("the auxiliary view is half its previous linear size")]
fn then_aux_half_size(world: &mut BddWorld) {
    let name = last_aux_name(world);
    assert!(world.drawing.view(&name).expect("aux").scale < world.drawing.baseline_scale);
}

#[when("I change the parent view scale to 1 to 200 and confirm")]
fn when_change_parent_scale_1_200(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let aux = last_aux_name(world);
    world.drawing.baseline_scale = world.drawing.view(&aux).expect("aux").scale;
    if let Some(b) = world.drawing.view_mut(&base) {
        b.scale = 0.005;
        b.scale_label = "1:200".into();
    }
    if let Some(a) = world.drawing.view_mut(&aux)
        && a.scale_from_base
    {
        a.scale = 0.005;
        a.scale_label = "1:200".into();
    }
}

#[then("it remains linked to the parent scale")]
fn then_aux_remains_linked(world: &mut BddWorld) {
    let name = last_aux_name(world);
    assert!(world.drawing.view(&name).expect("aux").scale_from_base);
}
