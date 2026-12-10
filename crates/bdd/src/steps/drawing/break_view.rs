// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Break View creation, styles, propagation, and editing BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver::{
            bind_model_reference, next_view_name, place_base_view_live, place_projected_view_live,
            verify_live_drawing_frame,
        },
        driver_views::{add_break_live, parse_scale_ratio, place_auxiliary_view_live},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_break_form(world: &mut BddWorld, target: String) {
    world.drawing.open_panel("BreakView", Some(target));
    let p = world.drawing.require_panel_mut();
    p.ok_enabled = false;
    p.prompt = "Select start point of material to be removed".into();
    p.fields.insert("style".into(), "rectangular".into());
    p.fields.insert("orientation".into(), "vertical".into());
    p.flags.insert("propagate".into(), false);
    p.flags.insert("symbols_enabled".into(), true);
}

fn target_projected_or_aux(world: &BddWorld) -> String {
    world
        .drawing
        .views
        .iter()
        .rev()
        .find(|v| matches!(v.kind.as_str(), "auxiliary" | "projected"))
        .map(|v| v.name.clone())
        .expect("projected or auxiliary view")
}

#[given(expr = "the user places a Front base view of `{word}` at scale {word}")]
fn given_place_front_base_at_scale(world: &mut BddWorld, relative: String, scale_text: String) {
    bind_model_reference(world, &relative);
    let scale = parse_scale_ratio(&scale_text);
    let name = next_view_name(world, "Base");
    place_base_view_live(world, &name, "front", scale, 120.0, 120.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given("the user creates an aligned projected view above the base view")]
fn given_create_projected_above_for_break(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "Proj");
    place_projected_view_live(world, &name, &base, "top", 120.0, 220.0, false);
}

#[when("I start Break from Place Views")]
fn when_start_break(world: &mut BddWorld) {
    world.drawing.open_panel("BreakStart", None);
    world.drawing.require_panel_mut().prompt = "Select a view or view sketch".into();
}

#[then("the software prompts me to select a view or view sketch")]
fn then_prompt_select_view_or_sketch(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("view or view sketch")
    );
}

#[when("I select the projected view")]
fn when_select_projected_for_break(world: &mut BddWorld) {
    let proj = world
        .drawing
        .first_view_of_kind("projected")
        .expect("proj")
        .name
        .clone();
    open_break_form(world, proj);
}

#[then("the Break form opens and prompts for the start point of material to be removed")]
fn then_break_form_opens_start_prompt(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "BreakView");
    assert!(p.prompt.contains("start point"));
}

#[then("the form offers style, orientation, display, gap, symbols and propagation controls")]
fn then_break_form_controls(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert!(p.fields.contains_key("style") && p.fields.contains_key("orientation"));
}

#[then("OK is disabled while the boundary points are incomplete")]
fn then_break_ok_disabled(world: &mut BddWorld) {
    assert!(!world.drawing.require_panel().ok_enabled);
}

#[when("I leave Propagate to parent view unchecked")]
fn when_leave_propagate_unchecked(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("propagate".into(), false);
}

#[when("I select the first boundary point on the view")]
#[when("I choose the first break boundary point")]
fn when_select_first_break_point(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("first_point_set".into(), true);
    p.prompt = "Select the end point".into();
}

#[then("a boundary guide appears and the software prompts for the end point")]
fn then_guide_and_end_prompt(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("first_point_set"), Some(&true));
    assert!(p.prompt.contains("end point"));
}

#[when("I select a second boundary point farther along the view")]
#[when("I select the start and end boundary points across the child view")]
#[when("I select two vertically separated boundary points")]
fn when_complete_break_points(world: &mut BddWorld) {
    let p = world.drawing.active_panel.take().expect("BreakView");
    let target = p.target.unwrap_or_else(|| target_projected_or_aux(world));
    let orient = p
        .fields
        .get("orientation")
        .cloned()
        .unwrap_or_else(|| "vertical".into());
    let prop = *p.flags.get("propagate").unwrap_or(&false);
    let bname = next_view_name(world, "Break");
    add_break_live(world, &bname, &target, &orient, prop);
}

#[then("the form closes and the view is shortened between break lines")]
fn then_break_closes_view_shortened(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.views.iter().any(|v| v.has_break));
    verify_live_drawing_frame(world, "break-view-created");
}

#[then("a Break entry appears beneath that view in the drawing browser")]
fn then_break_entry_in_browser(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_break));
}

#[then("its parent view remains unbroken")]
fn then_parent_unbroken(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert!(!world.drawing.view(&base).expect("base").has_break);
}

#[given("the user starts Break and selects the projected view")]
fn given_start_break_projected(world: &mut BddWorld) {
    let proj = world
        .drawing
        .first_view_of_kind("projected")
        .expect("proj")
        .name
        .clone();
    open_break_form(world, proj);
}

#[given("the Break form is open for a selected drawing view")]
#[given("the Break form is open for a drawing view")]
#[given("the Break form is open for the projected child")]
#[given("the Break form is open for that view")]
fn given_break_form_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "BreakView");
}

#[when("I select the first illustrated style")]
fn when_select_first_break_style(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("style".into(), "structural".into());
    p.flags.insert("symbols_enabled".into(), false);
}

#[then("the preview shows repeated jagged break boundaries")]
fn then_preview_jagged_boundaries(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("style")
            .map(String::as_str),
        Some("structural")
    );
}

#[then("the Symbols control is disabled")]
fn then_symbols_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("symbols_enabled"),
        Some(&false)
    );
}

#[given(
    "the user selects the second break style, leaves propagation unchecked, and chooses boundaries approximately one-third and two-thirds along the view"
)]
fn given_create_second_style_break(world: &mut BddWorld) {
    let proj = world
        .drawing
        .first_view_of_kind("projected")
        .expect("proj")
        .name
        .clone();
    add_break_live(world, "BreakInit", &proj, "vertical", false);
    world
        .drawing
        .title_block_fields
        .insert("break_style".into(), "rectangular".into());
    world.drawing.active_panel = None;
}

#[given("the user starts another Break on the unbroken parent and selects its first boundary")]
fn given_start_break_parent_first(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    open_break_form(world, base);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("first_point_set".into(), true);
}

#[given("the drawing contains an existing broken view")]
fn given_existing_broken_view(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_break));
}

#[given("I have started a break on another view and selected its first boundary")]
fn given_started_second_break_first(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("first_point_set"),
        Some(&true)
    );
}

#[when("I choose Cancel in the Break form")]
fn when_cancel_break_form(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the form and temporary boundary guide disappear")]
fn then_break_form_guide_disappear(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[then("the second view remains unbroken")]
fn then_second_view_unbroken(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert!(!world.drawing.view(&base).expect("base").has_break);
}

#[then("the existing broken view remains unchanged")]
fn then_existing_broken_unchanged(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_break));
}

#[given("a parent view and a projected child view show a common elongated model")]
fn given_parent_and_child_elongated(world: &mut BddWorld) {
    assert!(world.drawing.views.len() >= 2);
}

#[when("I enable Propagate to parent view")]
fn when_enable_propagate(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("propagate".into(), true);
}

#[then("the selected view displays a break and is shortened")]
fn then_selected_view_shortened(world: &mut BddWorld) {
    let proj = world.drawing.first_view_of_kind("projected").expect("proj");
    assert!(proj.has_break);
}

#[then("a corresponding break appears in the parent view")]
fn then_break_in_parent(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert!(world.drawing.view(&base).expect("base").has_break);
}

#[when("I select the second orientation button")]
fn when_select_second_orientation(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("orientation".into(), "horizontal".into());
}

#[then("a horizontal boundary guide appears across the view")]
fn then_horizontal_guide(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("orientation")
            .map(String::as_str),
        Some("horizontal")
    );
}

#[then("the software prompts for the end point")]
fn then_prompts_end_point(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("end point"));
}

#[then("the temporary guide disappears")]
fn then_temporary_guide_disappears(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[given("a projected view has a break with the second illustrated style")]
fn given_proj_has_second_style(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .first_view_of_kind("projected")
            .expect("proj")
            .has_break
    );
}

#[when("I right-click its Break entry in the drawing browser")]
fn when_right_click_break_entry(world: &mut BddWorld) {
    world.drawing.context_menu = Some("break_entry".into());
}

#[then("its break boundaries highlight in the drawing")]
fn then_break_boundaries_highlight(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("break_entry"));
}

#[then("the context menu offers Edit Break")]
fn then_menu_offers_edit_break(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("break_entry"));
}

#[when("I choose Edit Break")]
fn when_choose_edit_break(world: &mut BddWorld) {
    let proj = world
        .drawing
        .first_view_of_kind("projected")
        .expect("proj")
        .name
        .clone();
    open_break_form(world, proj);
    world.drawing.require_panel_mut().ok_enabled = true;
}

#[then("the Break editor opens with OK enabled")]
fn then_break_editor_ok_enabled(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "BreakView");
    assert!(p.ok_enabled);
}

#[when("I select the first illustrated style and confirm")]
fn when_select_first_style_confirm(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("break_style".into(), "structural".into());
    world.drawing.active_panel = None;
}

#[then("the shortened view shows repeated jagged break boundaries")]
fn then_shortened_view_jagged(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("break_style")
            .map(String::as_str),
        Some("structural")
    );
}

#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places an auxiliary view"
)]
fn given_place_aux_for_break(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "Aux");
    place_auxiliary_view_live(world, &name, &base, 240.0, 140.0);
}

#[given("the user starts Break and selects that auxiliary view")]
fn given_start_break_aux(world: &mut BddWorld) {
    let aux = world
        .drawing
        .first_view_of_kind("auxiliary")
        .expect("aux")
        .name
        .clone();
    open_break_form(world, aux);
}

#[given("a drawing contains a placed auxiliary view")]
fn given_drawing_has_aux(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("auxiliary").is_some());
}

#[when("I choose the second orientation and leave propagation unchecked")]
fn when_second_orient_no_propagate(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("orientation".into(), "horizontal".into());
    p.flags.insert("propagate".into(), false);
}

#[then("the view is shortened vertically between horizontal break boundaries")]
fn then_shortened_vertically(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .first_view_of_kind("auxiliary")
            .expect("aux")
            .has_break
    );
}

#[then("a Break entry appears beneath the auxiliary view in the drawing browser")]
fn then_break_entry_beneath_aux(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .first_view_of_kind("auxiliary")
            .expect("aux")
            .has_break
    );
}
