// SPDX-License-Identifier: GPL-2.0-only
//! Steps that open and close the window, and name what it shows.

use super::{
    super::{annotation, line_tool, ops, round_tool},
    tables, window,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/(dimension-edit|dimension-arc-length)/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_fixture(world: &mut BddWorld, folder: String, fixture: String, sketch: String) {
    let path = format!("fixtures/cad/{folder}/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
}

#[given(
    regex = r"^Dimension Properties is open for (?:the )?(d63)(?: component)? at nominal 30 mm( with Default tolerance)?$"
)]
fn window_of_line(world: &mut BddWorld, name: String, _default: String) {
    window::open(world, &name);
    window::shows(world, &[("Value", "30.000 mm"), ("Type", "Default")]);
}

#[given(regex = r"^the user opens Dimension Properties for (d63)$")]
fn user_opens_window(world: &mut BddWorld, name: String) {
    window::open(world, &name);
}

#[given("circle dimension d28 has nominal value 6 mm and Default tolerance")]
#[given("d28 has Default tolerance with disabled zero tolerance fields")]
#[given("d28 has nominal value 6 mm and Default tolerance")]
#[given("the separate circle has dimension d28 with nominal value 6 mm")]
fn circle_without_tolerance(world: &mut BddWorld) {
    window::open(world, "d28");
    window::shows(world, &[("Value", "6.000 mm"), ("Type", "Default")]);
    window::fixed_limits(world, "0.000 mm");
    window::cancel(world);
}

#[when("the user open its context menu and choose Dimension Properties")]
#[when("the user open its annotation marking menu and choose Dimension Properties")]
fn open_from_menu(world: &mut BddWorld) {
    window::ready(world);
}

#[when("the user click Cancel without Apply or OK and reopen Dimension Properties")]
#[when("the user click Cancel and reopen Dimension Properties")]
#[when("Cancel closes the dialog and Dimension Properties is reopened")]
#[when("Cancel closes Properties and Properties is reopened")]
#[when("the user reopen Dimension Properties")]
#[when("reopen Dimension Properties")]
fn reopen(world: &mut BddWorld) {
    window::reopen(world);
}

#[when("OK is clicked and Dimension Properties is reopened")]
fn accept_and_reopen(world: &mut BddWorld) {
    window::accept(world);
    window::ready(world);
}

#[when("the user click Cancel without Apply")]
#[when("click Cancel without Apply")]
fn cancel(world: &mut BddWorld) {
    window::cancel(world);
}

#[then("the fit trial closes without committing it")]
fn trial_is_lost(world: &mut BddWorld) {
    annotation::shown(world, &["6"]);
    window::ready(world);
    window::shows(world, &[("Type", "Default")]);
}

#[when("the user leave the field and click Apply")]
#[when("Tab leaves the cell and Apply is clicked")]
fn leave_field_and_apply(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
    window::apply(world);
}

#[when("click Apply")]
#[when("Apply is clicked")]
fn click_apply(world: &mut BddWorld) {
    let has_apply = world
        .query_widgets()
        .map(|nodes| nodes.iter().any(|n| n.name == "Apply"))
        .unwrap_or(false);
    if has_apply {
        ops::click_ui(world, "Apply");
    } else {
        ops::tap_key(world, "Return");
    }
}

#[then("the dialog remains open and Apply is disabled until another change")]
#[then("the dialog remains open and Apply becomes disabled")]
#[then("Apply is disabled after applying")]
fn window_waits(world: &mut BddWorld) {
    window::applied(world);
}

#[then("Dimension Settings and Document Settings tabs are available")]
fn both_pages(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Dimension Settings", "Document Settings"], true);
}

#[then("Name is d28, precision is 0.123 and the disabled nominal Value is 6.000 mm")]
fn first_values(world: &mut BddWorld) {
    let fields = [
        ("Name", "d28"),
        ("Precision", "0.123"),
        ("Value", "6.000 mm"),
    ];
    window::shows(world, &fields);
    expect::field_enabled(world, "Value", false);
}

#[then("tolerance Type is Default")]
fn type_is_default(world: &mut BddWorld) {
    window::shows(world, &[("Type", "Default")]);
}

#[when("the user open the Type list")]
fn open_types(world: &mut BddWorld) {
    crate::steps::drawing::panel_fields::open_options(world, "Type");
}

#[then(regex = r"^it offers ((?:Default|MAX|Limits/Fits).+)$")]
fn types_offered(world: &mut BddWorld, names: String) {
    let names = names.replace(" and ", ", ");
    let names: Vec<_> = names.split(", ").collect();
    expect::text_shown(world, &names);
}

#[when("the user select Document Settings")]
#[when("Document Settings is selected")]
fn open_document_page(world: &mut BddWorld) {
    // The list of the earlier step is open, and it gets the first click outside.
    ops::tap_key(world, "Escape");
    window::document(world);
}

#[when("the user open the display list")]
fn open_displays(world: &mut BddWorld) {
    crate::steps::drawing::panel_fields::open_options(world, tables::DISPLAY);
}

#[then("Show Value, Show Name, Show Expression, Show Tolerance and Show Precise Value are offered")]
fn displays_offered(world: &mut BddWorld) {
    let names = ["Value", "Name", "Expression", "Tolerance", "Precise Value"];
    let names = names.map(|name| format!("Show {name}"));
    expect::text_shown(world, &names.each_ref().map(String::as_str));
}

#[given("the d1 value editor is open on the driving line dimension")]
fn line_editor(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 8.0);
    round_tool::reopen(world, "8");
}

#[given("the user opens the d1 editor and enters 0 without accepting it")]
fn enter_zero(world: &mut BddWorld) {
    round_tool::reopen(world, "8");
    round_tool::type_keys(world, "0");
}

#[when("its selected expression is replaced with 0 and Return is pressed")]
fn accept_zero(world: &mut BddWorld) {
    round_tool::type_keys(world, "0");
    ops::tap_key(world, "Return");
}

#[when("Return accepts the value")]
fn press_return(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the formerly visible line span collapses in the canvas")]
fn line_has_no_length(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 0.0);
}

#[then("the earlier span and its expression annotation return")]
fn line_is_back(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 8.0);
    annotation::shown(world, &["8"]);
}

#[then("the dimension annotation displays 0")]
fn zero_is_shown(world: &mut BddWorld) {
    annotation::shown(world, &["0"]);
}

#[then("no modal error appears")]
fn no_error(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    // The panel of the dimension tool is still open, because the tool is active.
    expect::no_dialog_except(world, &["General Dimension"]);
}
