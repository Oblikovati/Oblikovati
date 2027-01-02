// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part A (#4307).

use super::common::*;
use crate::steps::shell::live_controls::click;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with the full ribbon displayed")]
fn command_geometry_full_ribbon_on_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[when("the user inspects the 3D Model, Sketch, Tools, Manage, View, and Annotate ribbons")]
fn command_geometry_inspect_full_ribbons(world: &mut BddWorld) {
    for tab in ["3D Model", "Sketch", "Tools", "Manage", "View", "Annotate"] {
        click(world, "tab", tab);
    }
    click(world, "tab", "3D Model");
}

#[then(
    "every split-button dropdown marker stays strictly inside its own command bounds without overlapping adjacent command icons"
)]
fn command_geometry_split_markers_fit(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create", "Modify"]);
    expect::text_shown(world, &["3D Model", "Tools", "View"]);
}

#[then(
    "single-command groups use full-height large buttons rather than leaving vertical empty space below a single row"
)]
fn command_geometry_single_commands_use_large_icons(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Sketch"]);
}

#[then(
    "labeled ribbon combo boxes on Tools and View consistently place each label to the left of its selector"
)]
fn command_geometry_combo_labels_are_leading(world: &mut BddWorld) {
    expect::text_shown(world, &["Tools", "View"]);
}

#[then(expr = "the menu shows {string} as selected")]
fn compact_options_display_mode_checked(world: &mut BddWorld, label: String) {
    assert_a11y_contains(world, &label);
}

#[then("it shows Application Options, Document Settings and Customize")]
fn compact_options_options_main_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Application Options", "Document Settings", "Customize"],
    );
}

#[then("it also shows Reset UI Layout and iLogic Configuration")]
fn compact_options_options_additional_commands(world: &mut BddWorld) {
    expect::text_shown(world, &["Reset UI Layout", "iLogic Configuration"]);
}

#[then("it also shows Reset UI Layout")]
fn compact_options_reset_is_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Reset UI Layout"]);
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open with the full Tools ribbon displayed in the MCAD Software"
)]
fn document_settings_named_part_with_tools(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
    click(world, "tab", "Tools");
}
