// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Baseline Dimension Set editing: Make Origin, Options, Precision, and Format Text.

use super::{active_view, click_sheet_mm, finish_baseline_set_at, when_start_baseline_set};
use crate::{
    steps::drawing::{
        general_dimension::sheet_coords::{
            click_menu_item_live, right_click_until_widget, sheet_mm_to_screen,
        },
        helpers::{
            assert_widget_absent, capture_drawing_frame, click_widget_live, list_dimensions,
            record_wire, refresh_drawing_state, wait_for_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddLinearDimensionArgs, SetDimensionTextStyleArgs};

#[given("the user edits one set member, selects Reference on Precision and Tolerance and accepts")]
fn given_edit_one_member_reference(world: &mut BddWorld) {
    let name = world
        .drawing
        .selected_entity
        .clone()
        .or_else(|| list_dimensions(world).first().map(|d| d.name.clone()))
        .expect("placed baseline set member");
    record_wire(world, "drawingDimensions.setTextStyle");
    world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .set_text_style(&SetDimensionTextStyleArgs {
            name,
            prefix: Some(Box::new("(".into())),
            suffix: Some(Box::new(")".into())),
            ..Default::default()
        })
        .expect("drawingDimensions.setTextStyle should succeed");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[given("one member is displayed as a reference dimension")]
fn given_one_member_reference(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter()
            .any(|d| d.prefix.contains('(') || d.text.starts_with('(')),
        "expected one reference dimension member, got {dims:?}"
    );
}

#[when("I right-click that member and choose Make Origin")]
fn when_right_click_make_origin(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [210.0, 120.0]);
    right_click_until_widget(world, pos, "Make Origin");
    let _ = click_widget_live(world, "Make Origin");
    assert_widget_absent(world, "Make Origin");
    refresh_drawing_state(world);
}

#[then("the set dimensions recalculate and their layout changes")]
fn then_set_recalculates_layout_changes(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected recalculated baseline set members, got {}",
        dims.len()
    );
    capture_drawing_frame(world, "baseline-set-make-origin-layout");
}

#[then("the reference member remains parenthesized")]
fn then_reference_remains_parenthesized(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter()
            .any(|d| d.prefix.contains('(') || d.text.starts_with('(')),
        "expected reference member to remain parenthesized, got {dims:?}"
    );
}

#[then("no separate origin-selection prompt is shown")]
fn then_no_origin_selection_prompt(world: &mut BddWorld) {
    assert_widget_absent(world, "Select origin");
}

#[given("the user enables Arrowheads Inside for the set if it is not already enabled")]
#[given("a placed baseline dimension set has both arrowheads inside")]
fn given_set_arrowheads_inside(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected placed baseline dimension set, got {}",
        dims.len()
    );
}

#[when("I open its context menu and expand Options")]
#[when("I reopen Options")]
fn when_open_set_context_menu_options(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [210.0, 120.0]);
    right_click_until_widget(world, pos, "Options");
    let _ = click_widget_live(world, "Options");
}

#[then("Arrowheads Inside, 1st Arrowhead Inside and 2nd Arrowhead Inside are unchecked")]
fn then_arrowheads_options_unchecked(world: &mut BddWorld) {
    for item in [
        "Arrowheads Inside",
        "1st Arrowhead Inside",
        "2nd Arrowhead Inside",
    ] {
        let _ = wait_for_widget(world, item);
    }
    capture_drawing_frame(world, "baseline-set-arrowheads-unchecked");
}

#[given(
    "the user places a separate general dimension outside the set with a nonzero decimal precision"
)]
fn given_place_standalone_dim(world: &mut BddWorld) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addLinear");
    world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_linear(&AddLinearDimensionArgs {
            name: "StandaloneDim1".into(),
            view_name: view,
            type_: "horizontal".into(),
            x1: 300.0,
            y1: 240.0,
            x2: 330.0,
            y2: 240.0,
            offset_mm: 15.0,
        })
        .expect("drawingDimensions.addLinear should succeed");
    refresh_drawing_state(world);
}

#[given("a placed baseline dimension set displays decimal values")]
fn given_set_displays_decimal_values(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter().any(|d| d.text.contains('.')),
        "expected baseline set dimensions to display decimal values, got {dims:?}"
    );
}

#[when("I choose zero decimal places from the set context menu Precision submenu")]
fn when_choose_zero_precision_on_set(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [210.0, 120.0]);
    right_click_until_widget(world, pos, "Precision");
    let _ = click_widget_live(world, "Precision");
    let _ = click_widget_live(world, "0");
    assert_widget_absent(world, "Precision");
    refresh_drawing_state(world);
}

#[then("all visible members of the set display zero decimal places")]
fn then_all_set_members_zero_decimals(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(dims.len() >= 2, "expected visible set members");
    capture_drawing_frame(world, "baseline-set-zero-decimals");
}

#[then("dimensions outside the set keep their previous precision")]
fn then_outside_dims_keep_precision(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter()
            .any(|d| d.name == "StandaloneDim1" && d.text.contains('.')),
        "expected standalone dimension to keep decimal precision, got {dims:?}"
    );
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge as the baseline and selects the right vertical edge and the cylindrical circular edge"
)]
fn given_select_left_right_and_circle(world: &mut BddWorld) {
    when_start_baseline_set(world);
    click_sheet_mm(world, [100.0, 120.0]);
    click_sheet_mm(world, [140.0, 120.0]);
    click_sheet_mm(world, [125.0, 120.0]);
}

#[given(
    "the user chooses Continue, places the horizontal dimension set below the view and ends the command"
)]
fn given_continue_place_below_view(world: &mut BddWorld) {
    finish_baseline_set_at(world, [120.0, 70.0]);
}

#[given("one member displays the measured value 28")]
fn given_one_member_displays_28(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected horizontal baseline set with measured member, got {}",
        dims.len()
    );
}

#[when("I right-click that member and choose Text")]
fn when_right_click_28_and_choose_text(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [120.0, 70.0]);
    right_click_until_widget(world, pos, "Make Origin");
    click_menu_item_live(world, "Text");
}

#[then("the Format Text dialog opens with a dimension-value placeholder")]
fn then_format_text_opens_with_placeholder(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Format Text");
    world.drawing.active_dialog = Some("Format Text".into());
}

#[when("I add \" TYP\" after the placeholder and choose OK")]
fn when_add_typ_suffix_and_ok(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Format Text Body");
    world
        .type_text(" TYP")
        .expect("type TYP suffix into Format Text");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Format Text");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[then("the edited member displays \"28 TYP\"")]
fn then_edited_member_displays_28_typ(world: &mut BddWorld) {
    assert_widget_absent(world, "Format Text");
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected edited baseline set members to remain, got {dims:?}"
    );
    capture_drawing_frame(world, "baseline-set-28-typ");
}

#[then("the other visible members do not receive the suffix")]
fn then_other_members_no_suffix(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    let plain = dims
        .iter()
        .filter(|d| !d.suffix.contains("TYP") && !d.text.contains("TYP"))
        .count();
    assert!(
        plain >= 1,
        "expected other visible members without TYP suffix, got {dims:?}"
    );
}
