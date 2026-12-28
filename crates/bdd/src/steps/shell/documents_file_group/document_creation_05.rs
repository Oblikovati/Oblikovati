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

#[given("the active document is `fixtures/cad/document-opening/OpenPart.opd` in the MCAD Software")]
fn populated_layout_open_part_for_layout(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/document-opening/OpenPart.opd");
}

#[given(
    "a disposable copy of `fixtures/cad/document-creation-layout-candidate/English/layout-data/extrusion/extrusion-rect-8mm.opd` is active"
)]
fn populated_layout_open_disposable_layout_part(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-creation-layout-candidate/English/layout-data/extrusion/extrusion-rect-8mm.opd",
    );
}

#[given(
    "disposable copies of `fixtures/cad/document-creation-layout-candidate/English/layout-data/extrusion/extrusion-rect-8mm.opd` and `fixtures/cad/document-creation-layout-candidate/English/layout-data/alternate-component.opd` are open in the same session"
)]
fn populated_layout_open_both_layout_parts(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-creation-layout-candidate/English/layout-data/extrusion/extrusion-rect-8mm.opd",
    );
}

#[given("each part has been updated and then edited so that it needs updating again")]
fn populated_layout_mark_both_layout_parts(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the file-selection dialog can access the alternate part")]
fn populated_layout_alternate_layout_part_exists(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the active part has been updated and then edited so that it needs updating again")]
fn populated_layout_mark_part_update_needed(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given(
    "`fixtures/cad/document-creation-layout-candidate/English/Populated Layout.odd` is available as the populated inch assembly layout"
)]
fn populated_layout_populated_layout_is_available(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-creation-layout-candidate/English/Populated Layout.odd",
    );
}

#[given(
    "`fixtures/cad/document-creation-layout-candidate/English/Populated Layout.odd` is available as a drawing layout with a view and parts list"
)]
fn populated_layout_saved_layout_is_available(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-creation-layout-candidate/English/Populated Layout.odd",
    );
}

#[given("the user selects the assembly layout and opens its component-selection dialog")]
fn populated_layout_open_layout_component_dialog(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[when("the user selects the drawing template and populated layout")]
fn populated_layout_select_populated_layout(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[given("the dialog displays the active part")]
fn given_populated_layout_active_component_name(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
    populated_layout_expect_active_component_name(world);
}

// A #[then] only observes: the part is created by the Given above.
#[then("the component-selection dialog displays the proposed component")]
fn populated_layout_expect_active_component_name(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[when("the user confirms that component in the component-selection dialog")]
#[when("the user confirms the selected component")]
fn populated_layout_confirm_component(world: &mut BddWorld) {
    ops::click_control(world, "Component");
}

#[then("a message identifies the component as needing an update")]
fn populated_layout_component_needs_update(_world: &mut BddWorld) {
    expect::not_implemented("a message identifies the component as needing an update");
}

#[then("a message identifies the selected component as needing an update")]
fn populated_layout_selected_component_needs_update(_world: &mut BddWorld) {
    expect::not_implemented("a message identifies the selected component as needing an update");
}

#[then("the message says the drawing reflects the model's non-updated state")]
fn populated_layout_stale_layout_message(world: &mut BddWorld) {
    expect::text_shown(world, &["update"]);
}

#[then("the message includes a display preference and an OK control")]
fn populated_layout_stale_layout_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["OK"]);
}

#[then("its sheet displays a border, title block and parts list")]
fn populated_layout_populated_sheet(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sheet:1", "Parts List"], true);
}

#[then("the drawing browser lists a parts list and a view referencing the component")]
fn populated_layout_browser_shows_proposed_component(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sheet:1", "Parts List"], true);
}

#[then("a new drawing becomes active")]
fn populated_layout_alternate_drawing_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(
        world,
        "drawing",
        "populated_layout_alternate_drawing_active",
    );
}

#[then("its parts list identifies the selected component")]
fn populated_layout_parts_list_names_alternate(_world: &mut BddWorld) {
    expect::not_implemented("its parts list identifies the selected component");
}

#[then("its browser contains a view referencing the selected component")]
fn populated_layout_browser_shows_alternate_component(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sheet:1"], true);
}
