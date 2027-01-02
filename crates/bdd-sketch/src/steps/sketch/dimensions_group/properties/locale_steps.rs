// SPDX-License-Identifier: GPL-2.0-only
//! Steps that open a fixture of `sketch/dimension-settings`, and choose the decimal comma.

use super::{
    super::{super::options_page, annotation, ops, round_tool},
    tables, window,
};
use crate::{
    a11y::A11yNode,
    steps::{drawing::panel_fields::open_options, expect},
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The label of the fixture with a fraction, as the usual display shows it.
const FRACTION: &str = "3,559";

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-settings/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    let path = format!("fixtures/cad/dimension-settings/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
}

/// An option of the application gives the comma, thus the language of the computer has no effect.
#[given("the application uses a metric decimal-comma display locale")]
fn use_decimal_comma(world: &mut BddWorld) {
    round_tool::leave(world);
    options_page::open(world);
    options_page::set(world, options_page::DECIMAL_COMMA, true);
    options_page::accept(world);
}

#[given("the user opens Dimension Properties for d50")]
fn open_d50(world: &mut BddWorld) {
    window::open(world, "d50");
    window::note_precision(world);
}

#[given("the d50 annotation displays 12 in the current sketch")]
fn d50_is_12(world: &mut BddWorld) {
    window::work_with(world, "d50");
    annotation::shown(world, &["12"]);
}

#[when("the user right click it and choose Dimension Properties")]
fn open_from_text(world: &mut BddWorld) {
    window::ready(world);
}

#[then("Dimension Settings identifies d50 and displays 12,000 mm")]
fn d50_in_window(world: &mut BddWorld) {
    window::reads(world, &[("Name", "d50"), ("Value", "12,000 mm")]);
}

#[then("the precision list and tolerance type list are available")]
fn lists_available(world: &mut BddWorld) {
    expect::field_enabled(world, "Type", true);
    open_options(world, "Precision");
    expect::text_shown(world, &["0.1234", "0.12345"]);
}

#[when("the user dismiss the precision list and select Symmetric tolerance")]
fn close_list_and_choose(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    expect::text_absent(world, &["0.12345"]);
    window::kind(world, "Symmetric");
}

#[then("Show Value and the current linear and angular precision values are visible")]
fn document_values(world: &mut BddWorld) {
    let fields = [
        (tables::DISPLAY, "Show Value"),
        ("Linear Precision", "0.123"),
        ("Angular Precision", "0.12"),
    ];
    window::shows(world, &fields);
}

#[then("both standard tolerance options are unchecked")]
fn options_off(world: &mut BddWorld) {
    tables::options_are(world, [false, false]);
}

#[then("the Linear and Angular tolerance tables are visible")]
fn tables_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Click to add Linear", "Click to add Angular"]);
}

#[given("the fixture sketch retains d50 nominal 12 mm with Deviation +1/-2 mm")]
fn fixture_deviation(world: &mut BddWorld) {
    window::open(world, "d50");
    window::reads(world, &[("Value", "12,000 mm"), ("Type", "Deviation")]);
    window::deviations(world, ["+", "1,000 mm"], ["-", "2,000 mm"]);
    window::cancel(world);
}

#[then("the rounded-rectangle annotation shows 12 with stacked +1 and -2 limits")]
fn stacked_deviation(world: &mut BddWorld) {
    expect::label_shown(world, "12 +1 / -2");
}

#[then("the 12 annotation no longer shows its stacked tolerance limits")]
fn plain_12(world: &mut BddWorld) {
    expect::label_shown(world, "12");
    expect::text_absent(world, &["12 +1 / -2"]);
}

/// The texts of dimensions that start with the first two decimals of the fraction.
fn fractions(world: &BddWorld) -> Vec<String> {
    let nodes = world.query_widgets().expect("query widgets").into_iter();
    let is_it = |node: &A11yNode| node.role == "label" && node.name.starts_with("3,55");
    nodes.filter(is_it).map(|node| node.name).collect()
}

#[then("the fractional label previously shown as 3,559 displays additional decimal places")]
fn more_decimals(world: &mut BddWorld) {
    let longer = || {
        fractions(world)
            .into_iter()
            .find(|text| text.len() > FRACTION.len())
    };
    let found = wait_for(annotation::LABEL_TIME, longer);
    assert!(
        found.is_some(),
        "fraction {FRACTION}: expected more decimals, got {:?}",
        fractions(world)
    );
}

#[then(
    "the fractional label returns to 3,559 and the tolerance-bearing annotation displays plain 12"
)]
fn usual_decimals(world: &mut BddWorld) {
    expect::label_shown(world, FRACTION);
    let shown = fractions(world);
    assert!(
        shown.iter().all(|text| text == FRACTION),
        "expected only {FRACTION}, got {shown:?}"
    );
    plain_12(world);
}

#[then("the result status is Ready with 259 dimensions needed")]
fn ready_at_259(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 259);
}

#[then("the sketch is Ready at status 259 with the 12 annotation still visible")]
#[then("the sketch is Ready with annotation 12 and 259 dimensions needed")]
fn ready_with_12(world: &mut BddWorld) {
    ready_at_259(world);
    expect::label_shown(world, "12");
}
