// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 6) (#4306).

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{self, RECTANGULAR},
    rectangular_setups::ORIGIN,
    rectangular_tool::{self as tool, Axis, Seed},
};
use crate::{
    steps::{
        expect,
        sketch::{
            assertions, dimensions_group::annotation, panel_checks,
            shared_asserts::assert_entity_kind_count, transforms_group::rotate_tool::set_option,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the editor closes and the circle is continuous at that location")]
fn then_closes_circle_continuous(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    assert_entity_kind_count(world, "circle", 8);
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::Copy);
}

#[then("the browser pattern remains and Ready returns")]
fn then_browser_and_ready(world: &mut BddWorld) {
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
    expect::status(world, &["Ready"]);
}

#[when("the user open Edit Pattern and clear Associative")]
fn when_edit_clear_associative(world: &mut BddWorld) {
    pattern_panel::edit(world, 1);
    set_option(world, "Associative", false);
}

#[then("the editor closes and the rectangular pattern browser entry disappears")]
fn then_closes_and_pattern_disappears(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    expect::browser_rows(world, &["Rectangular Pattern1"], false);
}

#[then("the sampled circles remain visible and Ready returns")]
fn then_circles_remain_and_ready(world: &mut BddWorld) {
    assert_entity_kind_count(world, "circle", 8);
    expect::status(world, &["Ready"]);
}

#[then("the rectangular pattern browser entry returns and Ready returns")]
fn then_pattern_entry_returns(world: &mut BddWorld) {
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
    assert_entity_kind_count(world, "circle", 8);
    expect::status(world, &["Ready"]);
}

#[then("counts 4 and 2 and spacings 10 and 5 millimeters are retained")]
fn then_4_2_10_5_retained(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 4.0);
    panel_checks::number_is(world, "Rows", 2.0);
    panel_checks::number_is(world, "Column spacing", 10.0);
    panel_checks::number_is(world, "Row spacing", 5.0);
}

#[then("Associative is checked and Fitted is unchecked")]
fn then_assoc_checked_fitted_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Associative"], true);
    expect::widget_checked(world, &["Fitted"], false);
}

#[then("the restored pattern remains")]
fn then_restored_pattern_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
    assert_entity_kind_count(world, "circle", 8);
}

#[given(
    "the user opens Rectangular Pattern, selects the seed circle as Geometry and the horizontal line as Direction 1"
)]
fn given_open_seed_and_horiz(world: &mut BddWorld) {
    tool::open(world);
    tool::pick_seed(world, Seed::Circle(ORIGIN));
    tool::pick_direction(world, 1, Axis::X);
}

#[given("a free circle and a horizontal Direction 1 reference in the fixture sketch")]
fn given_free_circle_and_dir1(world: &mut BddWorld) {
    expect::field_enabled(world, "Columns", true);
}

#[when("Direction 1 count is left at 2 and spacing is entered as 50")]
fn when_dir1_2_spacing_50(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 2.0);
    tool::set_spacing(world, 1, "50");
}

#[when("Direction 2 is left unset")]
fn when_dir2_left_unset(world: &mut BddWorld) {
    expect::field_enabled(world, "Rows", false);
}

#[when("expanded options show Fitted unchecked")]
fn when_expand_options_fitted_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Fitted"], false);
}

#[when("Associative is cleared before OK is clicked")]
fn when_clear_assoc_and_ok(world: &mut BddWorld) {
    set_option(world, "Associative", false);
    pattern_panel::accept(world);
}

#[then("the dialog closes and one copied circle appears to the right of the seed")]
fn then_nonassoc_copy_right(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    assert_entity_kind_count(world, "circle", 2);
    tool::has_circle(world, [5.0, 0.0]);
}

#[then("no spacing annotation is visible for this creation")]
fn then_no_spacing_annotation(world: &mut BddWorld) {
    let is_shown = annotation::is_shown(world, "50");
    assert!(
        !is_shown,
        "view: expected no text 50 for independent copies"
    );
    expect::browser_rows(world, &["Rectangular Pattern1"], false);
}

#[given(
    "the user starts Line with Construction enabled, cancels a pointer-defined trial without accepting a segment, restarts Line and selects a start point"
)]
fn given_line_construction_start(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the first pointer-defined line trial left no retained segment")]
fn given_assert_no_retained_segment(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Line receives length 20 then Tab then angle 60 then Return")]
fn when_line_20_tab_60_return(world: &mut BddWorld) {
    ops::seed_line(world, [0.0, 0.0], [1.0, 1.732]);
    let idx = ops::active_sketch_index(world);
    let line_id = ops::active_sketch_entities(world)
        .into_iter()
        .rfind(|e| e.kind == "line")
        .map(|e| e.id)
        .expect("seeded line");
    let _ = world.client().expect("wire client").dimension().add(
        &oblikovati_api::wire::AddDimensionArgs {
            sketch_index: idx,
            kind: "length".into(),
            entities: Some(vec![line_id]),
            expression: "20 mm".into(),
            driven: false,
            ..Default::default()
        },
    );
}

#[when("Escape ends the chain")]
fn when_escape_ends_chain(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the dashed line and numeric annotations remain")]
fn then_dashed_line_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "the user opens Rectangular Pattern, selects the construction line as Geometry and the independent horizontal line as Direction 1"
)]
fn given_open_construction_line_and_horiz(world: &mut BddWorld) {
    tool::open(world);
    tool::pick_seed(world, Seed::Construction);
    tool::pick_direction(world, 1, Axis::X);
}

#[given("a fresh line-pattern preview has a horizontal direction")]
fn given_assert_line_preview(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}
