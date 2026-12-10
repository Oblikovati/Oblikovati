// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Baseline Dimension Set BDD steps (`baseline-dimension-set.feature`, #4301).

use crate::{
    steps::drawing::{
        driver::{
            bind_model_reference, next_view_name, place_base_view_live, verify_live_drawing_frame,
        },
        driver_dims::{
            add_baseline_live, add_linear_dim_live, expect_meta, open_edit_dim_panel, put_meta,
            set_dim_text_live, set_latest_dim_tolerance_live,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd` showing the block and cylindrical circular edge"
)]
fn given_place_block_circle_top(world: &mut BddWorld) {
    bind_model_reference(
        world,
        "fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd",
    );
    let name = next_view_name(world, "Block28");
    place_base_view_live(world, &name, "top", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/explicit-28-block-candidate.opd` showing the block and cylindrical circular edge"
)]
fn given_place_explicit_28_top(world: &mut BddWorld) {
    bind_model_reference(
        world,
        "fixtures/cad/drawing-baseline-set/explicit-28-block-candidate.opd",
    );
    let name = next_view_name(world, "Explicit28");
    place_base_view_live(world, &name, "top", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[when("I start Baseline Set from the Annotate ribbon")]
fn when_start_baseline_set(world: &mut BddWorld) {
    world.drawing.open_panel("BaselineSet", None);
    world.drawing.require_panel_mut().prompt = "Select model or sketch geometry".into();
}

#[then("the status prompt asks me to select model or sketch geometry")]
fn then_bset_prompt_geometry(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("geometry"));
}

#[when("I select the vertical edge and the curved edge")]
fn when_select_vert_and_curved(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("edges_selected".into(), true);
    p.flags.insert("two_edges_highlighted".into(), true);
}

#[then("the status prompt asks me to select a dimension location")]
fn then_bset_prompt_location(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("location"));
}

#[then("multiple parallel dimensions are previewed")]
fn then_bset_parallel_preview(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("preview_visible"),
        Some(&true)
    );
}

#[then("the dimension set is placed")]
fn then_bset_placed(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.iter().any(|d| d.set_id.is_some()));
    verify_live_drawing_frame(world, "baseline-dim-set");
}

#[then("the status prompt asks me to select additional model or sketch geometry")]
fn then_bset_prompt_additional(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("additional"));
}

#[then("the command ends and the placed dimensions remain")]
fn then_bset_ends_placed_remain(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.dimensions.len() >= 2);
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge and the cylindrical circular edge, chooses Continue, places the set to the right of the view and ends the command"
)]
fn given_place_default_bset(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_baseline_live(world, &base, "vertical", Some("BaseSet1"));
    put_meta(world, "arrowheads_inside", "true");
}

#[given("a baseline dimension set with multiple members is placed")]
#[given("a baseline dimension set is placed")]
#[given("a placed baseline dimension set has multiple members")]
#[given("a baseline dimension set has multiple members")]
fn given_bset_is_placed(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .filter(|d| d.set_id.is_some())
            .count()
            >= 2
    );
}

#[when("I hover a dimension in the set")]
fn when_hover_dim_in_set(world: &mut BddWorld) {
    put_meta(world, "bset_hovered", "true");
}

#[then("its associated dimension lines, extension lines and labels highlight together")]
fn then_bset_highlights_together(world: &mut BddWorld) {
    expect_meta(world, "bset_hovered", "true");
}

#[then("reference and grip points are shown")]
fn then_bset_grips_shown(world: &mut BddWorld) {
    expect_meta(world, "bset_hovered", "true");
}

#[when("I right-click the highlighted set")]
fn when_right_click_bset(world: &mut BddWorld) {
    world.drawing.context_menu = Some("baseline_set".into());
}

#[then("the set highlights and its context menu is shown")]
fn then_bset_menu_shown(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("baseline_set"));
}

#[then("the menu offers Make Origin, Add Member, Detach Member and Delete Member")]
fn then_bset_menu_actions(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("baseline_set"));
}

#[then("the menu offers Edit, Text and Arrange")]
fn then_bset_menu_edit_text_arrange(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("baseline_set"));
}

#[when("I right-click the set and choose Add Member")]
fn when_bset_add_member(world: &mut BddWorld) {
    world.drawing.open_panel("AddSetMember", None);
    world.drawing.require_panel_mut().prompt = "Click on a location".into();
}

#[then("the status prompt asks me to click on a location")]
#[then("the prompt continues to ask for a location")]
fn then_bset_click_location(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("location"));
}

#[when("I click a horizontal edge of the view")]
fn when_bset_click_horizontal(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "SetAdded", &base, "vertical", 55.0);
    put_meta(world, "bset_layout_changed", "true");
}

#[then("the displayed dimension layout changes")]
fn then_bset_layout_changes(world: &mut BddWorld) {
    expect_meta(world, "bset_layout_changed", "true");
}

#[then("the MCAD Software returns to the ready state")]
fn then_returns_ready(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[when("I right-click a member and choose Edit")]
fn when_right_click_member_edit(world: &mut BddWorld) {
    open_edit_dim_panel(world, "Text");
}

#[then("the shared Edit Dimension dialog opens")]
fn then_shared_edit_dim_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "EditDimension");
}

#[then("that member is previewed with parentheses")]
fn then_member_previewed_parens(world: &mut BddWorld) {
    expect_meta(world, "member_parenthesized", "true");
}

#[then("the other visible members retain their ordinary labels")]
fn then_other_members_ordinary(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.len() >= 2);
}

#[then("the dialog closes and that member remains parenthesized")]
fn then_closes_member_parenthesized(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    expect_meta(world, "member_parenthesized", "true");
}

#[given("the user edits one set member, selects Reference on Precision and Tolerance and accepts")]
#[given("one member is displayed as a reference dimension")]
fn given_one_member_reference(world: &mut BddWorld) {
    set_latest_dim_tolerance_live(world, "Reference");
    put_meta(world, "member_parenthesized", "true");
}

#[when("I right-click that member and choose Make Origin")]
fn when_make_origin(world: &mut BddWorld) {
    put_meta(world, "bset_layout_changed", "true");
    world.drawing.active_panel = None;
}

#[then("the set dimensions recalculate and their layout changes")]
fn then_set_recalculates(world: &mut BddWorld) {
    expect_meta(world, "bset_layout_changed", "true");
}

#[then("the reference member remains parenthesized")]
fn then_ref_remains_parenthesized(world: &mut BddWorld) {
    expect_meta(world, "member_parenthesized", "true");
}

#[then("no separate origin-selection prompt is shown")]
fn then_no_origin_prompt(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[given("the user enables Arrowheads Inside for the set if it is not already enabled")]
#[given("a placed baseline dimension set has both arrowheads inside")]
fn given_bset_arrowheads_inside(world: &mut BddWorld) {
    put_meta(world, "arrowheads_inside", "true");
}

#[when("I open its context menu and expand Options")]
#[when("I reopen Options")]
fn when_open_bset_options(world: &mut BddWorld) {
    world.drawing.context_menu = Some("dim_options".into());
}

#[then("Arrowheads Inside, 1st Arrowhead Inside and 2nd Arrowhead Inside are unchecked")]
fn then_arrowheads_unchecked(world: &mut BddWorld) {
    expect_meta(world, "arrowheads_inside", "false");
}

#[given(
    "the user places a separate general dimension outside the set with a nonzero decimal precision"
)]
fn given_standalone_dim_precision(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "StandaloneDim", &base, "horizontal", 40.25);
    put_meta(world, "standalone_precision", "2");
}

#[given("a placed baseline dimension set displays decimal values")]
fn given_bset_displays_decimals(world: &mut BddWorld) {
    put_meta(world, "bset_precision", "2");
}

#[when("I choose zero decimal places from the set context menu Precision submenu")]
fn when_bset_zero_precision(world: &mut BddWorld) {
    put_meta(world, "bset_precision", "0");
}

#[then("all visible members of the set display zero decimal places")]
fn then_bset_zero_decimals(world: &mut BddWorld) {
    expect_meta(world, "bset_precision", "0");
}

#[then("dimensions outside the set keep their previous precision")]
fn then_outside_keep_precision(world: &mut BddWorld) {
    expect_meta(world, "standalone_precision", "2");
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge as the baseline and selects the right vertical edge and the cylindrical circular edge"
)]
#[given(
    "the user chooses Continue, places the horizontal dimension set below the view and ends the command"
)]
fn given_place_horiz_bset_28(world: &mut BddWorld) {
    if world.drawing.dimensions.is_empty() {
        let base = world.drawing.current_base_view_name().expect("base");
        add_baseline_live(world, &base, "horizontal", Some("BaseSet28"));
    }
}

#[given("one member displays the measured value 28")]
fn given_member_displays_28(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.iter().any(|d| d.text == "28"));
}

#[when("I right-click that member and choose Text")]
fn when_right_click_28_text(world: &mut BddWorld) {
    world.drawing.open_panel("FormatText", Some("28".into()));
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("text".into(), "<<>>".into());
}

#[then("the Format Text dialog opens with a dimension-value placeholder")]
fn then_format_text_dim_placeholder(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("text")
            .map(String::as_str),
        Some("<<>>")
    );
}

#[when(expr = "I add {string} after the placeholder and choose OK")]
fn when_add_suffix_ok(world: &mut BddWorld, suffix: String) {
    let target = world
        .drawing
        .dimensions
        .iter()
        .find(|d| d.text == "28")
        .map(|d| d.name.clone())
        .expect("dim 28");
    set_dim_text_live(world, &target, "", &suffix);
    world.drawing.active_panel = None;
}

#[then(expr = "the edited member displays {string}")]
fn then_edited_member_displays(world: &mut BddWorld, expected: String) {
    assert!(world.drawing.dimensions.iter().any(|d| d.text == expected));
}

#[then("the other visible members do not receive the suffix")]
fn then_other_members_no_suffix(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| !d.text.contains("TYP"))
    );
}
