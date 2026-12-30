// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `derive` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::assert_body_count,
        preview_view,
        shared::{assert_panel_closed, assert_text_visible, open_part_fixture},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TITLE: &str = "Derive";
const DEFAULT_SOURCE: &str = "fixtures/cad/body-properties-start.opd";

fn source_path(world: &BddWorld, fixture: &str) -> String {
    world
        .pinned_fixture(fixture)
        .expect("source fixture exists")
        .to_string_lossy()
        .into_owned()
}

fn open_derive_with_source(world: &mut BddWorld, fixture: &str) {
    let path = source_path(world, fixture);
    panel::open(world, "Create.Derive", TITLE);
    panel::enter(world, "Source Part File", &path);
}

#[given(expr = "a disposable copy of the native fixture {string} is open as the destination")]
fn disposable_destination_open(world: &mut BddWorld, fixture: String) {
    open_part_fixture(world, &fixture);
}

#[given(expr = "{string} is available as the source component")]
#[given(expr = "the unchanged native fixture {string} is available as the separate source")]
fn source_component_available(world: &mut BddWorld, fixture: String) {
    let _ = source_path(world, &fixture);
}

#[when("the user clicks Derive")]
fn user_clicks_derive(world: &mut BddWorld) {
    panel::open(world, "Create.Derive", TITLE);
}

#[then("the MCAD Software opens a component file picker.")]
fn opens_component_file_picker(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::text_shown(world, &["Source Part File"]);
}

#[when("the user selects and opens the native source component")]
fn user_selects_and_opens_source(world: &mut BddWorld) {
    let path = source_path(world, DEFAULT_SOURCE);
    panel::enter(world, "Source Part File", &path);
}

#[then("the Derived Part dialog opens with an object tree and preview.")]
fn derived_part_dialog_opens_with_tree_and_preview(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::text_shown(world, &["Solid Bodies"]);
    preview_view::shown_on_a_side(world);
}

#[given("the Derived Part dialog is open for the native source component")]
#[given("the native source component is open in Derived Part")]
fn derived_part_dialog_open(world: &mut BddWorld) {
    open_derive_with_source(world, DEFAULT_SOURCE);
}

#[when("the user opens Objects")]
fn user_opens_objects(world: &mut BddWorld) {
    panel::reveal(world, "Solid Bodies");
}

#[then("the object tree includes Solid Bodies, Sketches, Work Geometry and Parameters")]
fn object_tree_includes_groups(world: &mut BddWorld) {
    for label in ["Solid Bodies", "Sketches", "Work Geometry", "Parameters"] {
        panel::reveal(world, label);
        assert_text_visible(world, label);
    }
}

#[then("derive-style choices are available")]
fn derive_style_choices_available(world: &mut BddWorld) {
    panel::reveal(world, "Derive Style");
    expect::text_shown(world, &["Derive Style"]);
}

#[when("the user opens Options")]
fn user_opens_options(world: &mut BddWorld) {
    panel::reveal(world, "Mirror Part");
}

#[then("link controls, a scale factor and Mirror part are visible")]
fn options_controls_visible(world: &mut BddWorld) {
    panel::reveal(world, "Scale Factor");
    assert_text_visible(world, "Scale Factor");
    panel::reveal(world, "Mirror Part");
    assert_text_visible(world, "Mirror Part");
}

#[when("the user selects Representation")]
fn user_selects_representation(world: &mut BddWorld) {
    panel::reveal(world, "Design View");
}

#[then("Model State and Design View show [Primary].")]
fn representation_shows_primary(world: &mut BddWorld) {
    panel::field_holds(world, "Model State", "[Primary]");
    panel::field_holds(world, "Design View", "[Primary]");
}

#[given("the native source component is open in Derived Part with the Options tab selected")]
fn derive_open_on_options(world: &mut BddWorld) {
    derived_part_dialog_open(world);
    user_opens_options(world);
}

#[when("the user enables Mirror part")]
fn user_enables_mirror_part(world: &mut BddWorld) {
    panel::press(world, "Mirror Part", "check box");
    expect::widget_checked(world, &["Mirror Part"], true);
}

#[then("the mirror-plane selector becomes available with XY, YZ and XZ planes.")]
fn mirror_plane_selector_available(world: &mut BddWorld) {
    panel::reveal(world, "Mirror Plane");
    for shown in ["Mirror Plane", "XY Plane", "YZ Plane", "XZ Plane"] {
        assert_text_visible(world, shown);
    }
}

#[when("the user chooses YZ Plane")]
fn user_chooses_yz_plane(world: &mut BddWorld) {
    panel::pick_row(world, "Mirror Plane", "YZ Plane");
}

#[then("YZ Plane is selected.")]
fn yz_plane_is_selected(world: &mut BddWorld) {
    panel::field_holds(world, "Mirror Plane", "1/1");
}

#[given(
    "the user selects the source in Derive, chooses separate-solid output and enables mirroring across the YZ plane"
)]
fn select_source_separate_solid_yz_mirror(world: &mut BddWorld) {
    open_derive_with_source(world, DEFAULT_SOURCE);
    panel::choose(world, "Derive Style", "MaintainSolids");
    user_enables_mirror_part(world);
    user_chooses_yz_plane(world);
}

#[then(
    "the dialog closes, the native source component appears in the browser, and the solid-body count is two."
)]
fn dialog_closes_browser_and_two_bodies(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
    expect::browser_rows(world, &["Derive1"], true);
    panel::healthy(world, "Derive1");
    assert_body_count(world, 2);
}

#[given(
    expr = "the user derives the unchanged native fixture {string} into it as a separate solid mirrored across the YZ plane"
)]
fn derive_fixture_as_separate_mirrored_solid(world: &mut BddWorld, fixture: String) {
    open_derive_with_source(world, &fixture);
    panel::choose(world, "Derive Style", "MaintainSolids");
    user_enables_mirror_part(world);
    user_chooses_yz_plane(world);
    panel::accept(world, TITLE);
    panel::healthy(world, "Derive1");
}

#[given("the destination contains the derived source component")]
fn destination_contains_derived_source(world: &mut BddWorld) {
    expect::browser_rows(world, &["Derive1"], true);
    assert_body_count(world, 2);
}

#[when("the user double-clicks its browser entry")]
fn user_double_clicks_derived_browser_entry(world: &mut BddWorld) {
    panel::reopen(world, "Derive1", TITLE);
}

#[then("the MCAD Software opens the native source document.")]
fn opens_native_source_document(world: &mut BddWorld) {
    let path = source_path(world, DEFAULT_SOURCE);
    panel::field_holds(world, "Source Part File", &path);
}

#[when(
    "the user returns to the destination and chooses Edit Derived Part from the entry context menu"
)]
fn return_and_edit_derived_part(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
    panel::reopen(world, "Derive1", TITLE);
}

#[then("the Derived Part dialog opens.")]
fn derived_part_dialog_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
}

#[when("the user opens Options and changes the scale factor from 1 to 2")]
fn open_options_and_scale_1_to_2(world: &mut BddWorld) {
    panel::enter(world, "Scale Factor", "2");
}

#[then("the preview becomes larger.")]
fn preview_becomes_larger(world: &mut BddWorld) {
    panel::field_holds(world, "Scale Factor", "2");
    preview_view::shown_on_a_side(world);
}

#[then("the dialog closes.")]
fn derived_dialog_closes(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
}
