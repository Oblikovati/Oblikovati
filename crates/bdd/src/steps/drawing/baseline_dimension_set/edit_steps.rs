// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Baseline Dimension Set editing: Make Origin, Options, Precision, and Format Text.

use super::{open_member_menu, when_start_baseline_set};
use crate::{
    input_actions::KEYSYM_END,
    steps::{
        drawing::{
            baseline_ui::{
                Side, assert_selected, circle_chords, click_edge, close_menu, is_reference,
                left_edge, member_text, members, place_and_end, right_edge, top_edge,
            },
            helpers::{
                click_dialog_button_live, click_menu_item_live, list_dimensions, open_ribbon_tab,
                right_click_until_widget, sheet_mm_to_screen,
            },
            panel_fields::choose_option,
            state_polling::poll_state,
            text_ui::{FORMAT_TEXT, focus_text},
            view_ui::{click_button_of, parent_view, view_corners_mm},
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DrawingDimensionInfo;

const ARROWHEADS: [&str; 3] = [
    "Arrowheads Inside",
    "1st Arrowhead Inside",
    "2nd Arrowhead Inside",
];

fn shortest_of_set(world: &BddWorld) -> DrawingDimensionInfo {
    let mut dims = list_dimensions(world);
    dims.retain(|dim| dim.type_ == "vertical");
    let shortest = dims
        .into_iter()
        .min_by(|a, b| a.value_mm.total_cmp(&b.value_mm));
    shortest.expect("a vertical member of the set")
}

/// The name and the length of each dimension of the sheet.
fn named_values(world: &BddWorld) -> Vec<String> {
    let dims = list_dimensions(world).into_iter();
    dims.map(|dim| format!("{} {:.3}", dim.name, dim.value_mm))
        .collect()
}

#[given("the user edits one set member, selects Reference on Precision and Tolerance and accepts")]
fn given_edit_one_member_reference(world: &mut BddWorld) {
    open_member_menu(world, 0);
    click_menu_item_live(world, "Edit");
    expect::panel_open(world, &["Edit Dimension"], true);
    if world.find_widget("Tolerance Method").is_err() {
        click_control(world, "Precision and Tolerance");
    }
    choose_option(world, "Tolerance Method", "Reference");
    click_dialog_button_live(world, "OK");
    expect::panel_open(world, &["Edit Dimension"], false);
}

#[given("one member is displayed as a reference dimension")]
fn given_one_member_reference(world: &mut BddWorld) {
    assert!(
        is_reference(&shortest_of_set(world)),
        "the reference member"
    );
}

#[when("I right-click that member and choose Make Origin")]
fn when_right_click_make_origin(world: &mut BddWorld) {
    world.drawing.dimension_names = named_values(world);
    open_member_menu(world, 0);
    click_menu_item_live(world, "Make Origin");
}

#[then("the set dimensions recalculate and their layout changes")]
fn then_set_recalculates_layout_changes(world: &mut BddWorld) {
    let before = world.drawing.dimension_names.clone();
    let after = poll_state(world, named_values, |now| *now != before);
    assert_eq!(after.len(), before.len(), "the members of the set");
    assert_ne!(after, before, "the lengths from the new origin");
}

#[then("the reference member remains parenthesized")]
fn then_reference_remains_parenthesized(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    let references = dims.iter().filter(|dim| is_reference(dim)).count();
    assert_eq!(references, 1, "reference members: {dims:?}");
}

#[then("no separate origin-selection prompt is shown")]
fn then_no_origin_selection_prompt(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the user enables Arrowheads Inside for the set if it is not already enabled")]
#[given("a placed baseline dimension set has both arrowheads inside")]
fn given_set_arrowheads_inside(world: &mut BddWorld) {
    when_open_set_context_menu_options(world);
    expect::widget_checked(world, &ARROWHEADS, true);
    close_menu(world, ARROWHEADS[0]);
}

#[when("I open its context menu and expand Options")]
#[when("I reopen Options")]
fn when_open_set_context_menu_options(world: &mut BddWorld) {
    open_member_menu(world, 0);
    click_menu_item_live(world, "Options");
}

#[then("Arrowheads Inside, 1st Arrowhead Inside and 2nd Arrowhead Inside are unchecked")]
fn then_arrowheads_options_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &ARROWHEADS, false);
}

#[given(
    "the user places a separate general dimension outside the set with a nonzero decimal precision"
)]
fn given_place_standalone_dim(world: &mut BddWorld) {
    open_ribbon_tab(world, "Annotate");
    click_control(world, "General Dimension");
    let edge = top_edge(world);
    click_edge(world, edge);
    let [[left, _], [right, top]] = view_corners_mm(world, &parent_view(world).name);
    let place = sheet_mm_to_screen(world, [0.5 * (left + right), top + 15.0]);
    world.click_at(place).expect("place the dimension");
    click_dialog_button_live(world, "OK");
    world.tap_key("Escape").expect("end the command");
    expect::status(world, &["Ready"]);
}

#[given("a placed baseline dimension set displays decimal values")]
fn given_set_displays_decimal_values(world: &mut BddWorld) {
    let dims = members(world, 3);
    assert!(
        dims.iter().all(|dim| dim.text.contains('.')),
        "decimals: {dims:?}"
    );
}

#[when("I choose zero decimal places from the set context menu Precision submenu")]
fn when_choose_zero_precision_on_set(world: &mut BddWorld) {
    open_member_menu(world, 0);
    click_menu_item_live(world, "Precision");
    click_menu_item_live(world, "0");
}

#[then("all visible members of the set display zero decimal places")]
fn then_all_set_members_zero_decimals(world: &mut BddWorld) {
    let is_whole = |dim: &DrawingDimensionInfo| !dim.text.contains('.');
    let of_set = |world: &BddWorld| -> Vec<_> {
        let dims = list_dimensions(world).into_iter();
        dims.filter(|dim| dim.type_ == "vertical").collect()
    };
    let dims = poll_state(world, of_set, |dims| dims.iter().all(is_whole));
    assert_eq!(dims.len(), 2, "the members of the set: {dims:?}");
    assert!(dims.iter().all(is_whole), "no decimal place: {dims:?}");
}

#[then("dimensions outside the set keep their previous precision")]
fn then_outside_dims_keep_precision(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    let outside = dims.iter().find(|dim| dim.type_ == "horizontal");
    let outside = outside.unwrap_or_else(|| panic!("a horizontal dimension: {dims:?}"));
    assert!(outside.text.contains('.'), "decimals: {outside:?}");
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge as the baseline and selects the right vertical edge and the cylindrical circular edge"
)]
fn given_select_left_right_and_circle(world: &mut BddWorld) {
    when_start_baseline_set(world);
    let (left, right) = (left_edge(world), right_edge(world));
    let [circle, _] = circle_chords(world);
    for edge in [left, right, circle] {
        click_edge(world, edge);
    }
    assert_selected(world, 3);
}

#[given(
    "the user chooses Continue, places the horizontal dimension set below the view and ends the command"
)]
fn given_continue_place_below_view(world: &mut BddWorld) {
    place_and_end(world, Side::Below);
}

#[given("one member displays the measured value 28")]
fn given_one_member_displays_28(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    let shown = dims.iter().filter(|dim| dim.text.starts_with("28")).count();
    assert_eq!(shown, 1, "the member with the value 28: {dims:?}");
    // The style shows two decimal places, and the scenario has the text 28.
    open_menu_of_28(world);
    click_menu_item_live(world, "Precision");
    click_menu_item_live(world, "0");
    let is_28 = |dims: &Vec<DrawingDimensionInfo>| dims.iter().any(|dim| dim.text == "28");
    let dims = poll_state(world, list_dimensions, is_28);
    assert!(is_28(&dims), "the text 28: {dims:?}");
}

fn open_menu_of_28(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    let mut lengths: Vec<f64> = dims.iter().map(|dim| dim.value_mm).collect();
    lengths.sort_by(f64::total_cmp);
    let row = lengths
        .iter()
        .position(|value| (value - 28.0).abs() < 0.005);
    let row = row.expect("the member with the value 28");
    let at = member_text(world, Side::Below, row);
    right_click_until_widget(world, at, "Make Origin");
}

#[when("I right-click that member and choose Text")]
fn when_right_click_28_and_choose_text(world: &mut BddWorld) {
    open_menu_of_28(world);
    click_menu_item_live(world, "Text");
}

#[then("the Format Text dialog opens with a dimension-value placeholder")]
fn then_format_text_opens_with_placeholder(world: &mut BddWorld) {
    expect::panel_open(world, &["Format Text"], true);
    expect::text_shown(world, &["<<>>"]);
}

#[when("I add \" TYP\" after the placeholder and choose OK")]
fn when_add_typ_suffix_and_ok(world: &mut BddWorld) {
    focus_text(world);
    world.key_combo(&[], KEYSYM_END).expect("press End");
    world.type_text(" TYP").expect("type after the placeholder");
    click_button_of(world, FORMAT_TEXT, "OK");
    expect::panel_open(world, &[FORMAT_TEXT], false);
}

#[then("the edited member displays \"28 TYP\"")]
fn then_edited_member_displays_28_typ(world: &mut BddWorld) {
    let is_edited = |dim: &DrawingDimensionInfo| dim.text == "28 TYP";
    let dims = poll_state(world, list_dimensions, |dims| dims.iter().any(is_edited));
    assert!(dims.iter().any(is_edited), "the text 28 TYP: {dims:?}");
}

#[then("the other visible members do not receive the suffix")]
fn then_other_members_no_suffix(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    let suffixed = dims.iter().filter(|dim| dim.text.contains("TYP")).count();
    assert_eq!(suffixed, 1, "one member with the suffix: {dims:?}");
}
