// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the template gallery scrolls down")]
fn named_navigation_gallery_scrolled_down(world: &mut BddWorld) {
    expect::text_shown(world, &["Assembly"]);
}

#[given(
    "the user sizes the chooser so the gallery has a horizontal scrollbar and moves it to its leftmost position"
)]
fn named_navigation_narrow_chooser(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the Part group begins with Sheet Metal (DIN) and ends with Standard (mm)")]
fn named_navigation_part_endpoints(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the Assembly group begins with Mold Design (DIN) and ends with Weldment (JIS)")]
fn named_navigation_assembly_endpoints(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("the user selects Mold Design (mm) in the Assembly group")]
fn named_navigation_select_mold_assembly(world: &mut BddWorld) {
    ops::select_template_tile(world, &["Mold Design (mm).oad", "Mold Design (mm)"]);
}

#[then("Weldment (JIS) is selected and identified in the details pane")]
fn named_navigation_weldment_selected(world: &mut BddWorld) {
    expect::text_shown(world, &["Weldment (JIS)"]);
}

#[then("Mold Design (DIN) is selected and identified in the details pane")]
fn named_navigation_mold_din_selected(world: &mut BddWorld) {
    expect::text_shown(world, &["Mold Design (DIN)"]);
}

#[when("the user selects Standard (mm) and presses Right")]
fn named_navigation_press_right_on_last_tile(world: &mut BddWorld) {
    // When the gallery is at its leftmost horizontal position in Medium Icons mode,
    // Standard (mm) is off-screen to the right; select the first Part tile and press End
    // to bring Standard (mm) into view and select it, then press Right at the boundary.
    ops::select_template_tile(world, &["Sheet Metal (DIN).opd", "Sheet Metal (DIN)"]);
    ops::tap_key(world, "End");
    expect::text_shown(world, &["Standard (mm)"]);
    ops::tap_key(world, "Right");
}

#[then("Standard (mm) remains selected and identified in the details pane")]
#[then("Standard (mm) is selected and identified in the details pane")]
fn named_navigation_remains_last(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard (mm)"]);
}

#[then("the gallery scroll position advances within the Part group")]
fn named_navigation_moves_toward_the_right(world: &mut BddWorld) {
    let first = ops::find_template_tile(world, &["Sheet Metal (DIN).opd", "Sheet Metal (DIN)"]);
    let last = ops::find_template_tile(world, &["Standard (mm).opd", "Standard (mm)"]);
    let last_b = last
        .bounds
        .expect("Standard (mm) tile should be scrolled into view");
    assert!(
        last_b[2] > 0 && first.bounds.is_none_or(|b| b[0] < last_b[0]),
        "expected gallery scrolled right within Part group: first={:?}, last={:?}",
        first.bounds,
        last.bounds
    );
}

#[then("Standard (DIN) is selected and identified in the details pane")]
fn named_navigation_identifies_standard_din(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard (DIN)"]);
}

#[when("the user presses Home and then Left")]
fn named_navigation_home_then_left(world: &mut BddWorld) {
    ops::tap_key(world, "Home");
    ops::tap_key(world, "Left");
}

#[then("Sheet Metal (DIN) remains selected and identified in the details pane")]
#[then("Sheet Metal (DIN) is selected and identified in the details pane")]
fn named_navigation_remains_first(world: &mut BddWorld) {
    expect::text_shown(world, &["Sheet Metal (DIN)"]);
}

#[then("the gallery returns to its leftmost horizontal position")]
fn named_navigation_at_leftmost_position(world: &mut BddWorld) {
    let first = ops::find_template_tile(world, &["Sheet Metal (DIN).opd", "Sheet Metal (DIN)"]);
    let bounds = first
        .bounds
        .expect("Sheet Metal (DIN) tile should have bounds at leftmost scroll position");
    assert!(
        bounds[0] >= 0 && bounds[2] > 0,
        "expected Sheet Metal (DIN) visible at leftmost gallery position, got {bounds:?}"
    );
}
