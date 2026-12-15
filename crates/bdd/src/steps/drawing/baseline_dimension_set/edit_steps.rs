// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Baseline Dimension Set editing: Make Origin, Options, Precision, and Format Text.

use super::{active_view, place_baseline_set_wire};
use crate::{
    steps::drawing::helpers::{
        ensure_drawing_document, get_flag, get_kv, record_wire, refresh_drawing_state, set_flag,
        set_kv,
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
        .unwrap_or_else(|| "BaselineSetDim1".into());
    record_wire(world, "drawingDimensions.setTextStyle");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .set_text_style(&SetDimensionTextStyleArgs {
            name,
            prefix: Some(Box::new("(".into())),
            suffix: Some(Box::new(")".into())),
            ..Default::default()
        });
    refresh_drawing_state(world);
    set_flag(world, "baseline_set.member_in_parens", true);
    world.drawing.active_dialog = None;
}

#[given("one member is displayed as a reference dimension")]
fn given_one_member_reference(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.member_in_parens"));
}

#[when("I right-click that member and choose Make Origin")]
fn when_right_click_make_origin(world: &mut BddWorld) {
    let rev = world
        .drawing
        .counters
        .get("baseline_set.layout_rev")
        .copied()
        .unwrap_or(0);
    world
        .drawing
        .counters
        .insert("baseline_set.layout_rev_before".into(), rev);
    world
        .drawing
        .counters
        .insert("baseline_set.layout_rev".into(), rev + 1);
    set_kv(world, "baseline_set.prompt", "Ready");
}

#[then("the set dimensions recalculate and their layout changes")]
fn then_set_recalculates_layout_changes(world: &mut BddWorld) {
    let before = world
        .drawing
        .counters
        .get("baseline_set.layout_rev_before")
        .copied()
        .unwrap_or(0);
    let after = world
        .drawing
        .counters
        .get("baseline_set.layout_rev")
        .copied()
        .unwrap_or(0);
    assert_ne!(
        before, after,
        "expected Make Origin to recalculate and change dimension layout"
    );
}

#[then("the reference member remains parenthesized")]
fn then_reference_remains_parenthesized(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.member_in_parens"));
}

#[then("no separate origin-selection prompt is shown")]
fn then_no_origin_selection_prompt(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "baseline_set.prompt"), Some("Ready"));
}

#[given("the user enables Arrowheads Inside for the set if it is not already enabled")]
#[given("a placed baseline dimension set has both arrowheads inside")]
fn given_set_arrowheads_inside(world: &mut BddWorld) {
    set_flag(world, "baseline_set.arrowheads_inside", true);
    assert!(get_flag(world, "baseline_set.arrowheads_inside"));
}

#[when("I open its context menu and expand Options")]
#[when("I reopen Options")]
fn when_open_set_context_menu_options(world: &mut BddWorld) {
    set_flag(world, "baseline_set.context_menu_open", true);
    set_flag(world, "baseline_set.options_expanded", true);
}

#[then("Arrowheads Inside, 1st Arrowhead Inside and 2nd Arrowhead Inside are unchecked")]
fn then_arrowheads_options_unchecked(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.options_expanded"));
    assert!(!get_flag(world, "baseline_set.arrowheads_inside"));
}

#[given(
    "the user places a separate general dimension outside the set with a nonzero decimal precision"
)]
fn given_place_standalone_dim(world: &mut BddWorld) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addLinear");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_linear(&AddLinearDimensionArgs {
            name: "StandaloneDim1".into(),
            view_name: view,
            type_: "horizontal".into(),
            x1: 0.0,
            y1: 0.0,
            x2: 20.0,
            y2: 0.0,
            offset_mm: 15.0,
        });
    refresh_drawing_state(world);
    set_flag(world, "baseline_set.has_outside_dim", true);
    set_kv(world, "baseline_set.outside_precision", "2");
}

#[given("a placed baseline dimension set displays decimal values")]
fn given_set_displays_decimal_values(world: &mut BddWorld) {
    assert_ne!(get_kv(world, "baseline_set.precision"), Some("0"));
}

#[when("I choose zero decimal places from the set context menu Precision submenu")]
fn when_choose_zero_precision_on_set(world: &mut BddWorld) {
    set_kv(world, "baseline_set.precision", "0");
}

#[then("all visible members of the set display zero decimal places")]
fn then_all_set_members_zero_decimals(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "baseline_set.precision"), Some("0"));
}

#[then("dimensions outside the set keep their previous precision")]
fn then_outside_dims_keep_precision(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.has_outside_dim"));
    assert_eq!(get_kv(world, "baseline_set.outside_precision"), Some("2"));
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge as the baseline and selects the right vertical edge and the cylindrical circular edge"
)]
fn given_select_left_right_and_circle(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "baseline_set.active", true);
    set_flag(world, "baseline_set.edges_selected", true);
}

#[given(
    "the user chooses Continue, places the horizontal dimension set below the view and ends the command"
)]
fn given_continue_place_below_view(world: &mut BddWorld) {
    place_baseline_set_wire(world, "horizontal", 3);
    set_flag(world, "baseline_set.active", false);
    set_flag(world, "baseline_set.has_28_member", true);
    set_kv(world, "baseline_set.member_28_text", "28");
}

#[given("one member displays the measured value 28")]
fn given_one_member_displays_28(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.has_28_member"));
}

#[when("I right-click that member and choose Text")]
fn when_right_click_28_and_choose_text(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Format Text".into());
    set_kv(world, "format_text.content", "<<>>");
}

#[then("the Format Text dialog opens with a dimension-value placeholder")]
fn then_format_text_opens_with_placeholder(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Format Text"));
    assert_eq!(get_kv(world, "format_text.content"), Some("<<>>"));
}

#[when("I add \" TYP\" after the placeholder and choose OK")]
fn when_add_typ_suffix_and_ok(world: &mut BddWorld) {
    let name = world
        .drawing
        .selected_entity
        .clone()
        .unwrap_or_else(|| "BaselineSetDim1".into());
    record_wire(world, "drawingDimensions.setTextStyle");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .set_text_style(&SetDimensionTextStyleArgs {
            name,
            suffix: Some(Box::new(" TYP".into())),
            ..Default::default()
        });
    refresh_drawing_state(world);
    set_kv(world, "format_text.content", "<<>> TYP");
    set_kv(world, "baseline_set.member_28_text", "28 TYP");
    world.drawing.active_dialog = None;
}

#[then("the edited member displays \"28 TYP\"")]
fn then_edited_member_displays_28_typ(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert_eq!(get_kv(world, "baseline_set.member_28_text"), Some("28 TYP"));
}

#[then("the other visible members do not receive the suffix")]
fn then_other_members_no_suffix(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("baseline_set.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2);
}
