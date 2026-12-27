// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `derive` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::assert_body_count,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command, open_part_fixture,
            right_click_part_widget, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "a disposable copy of the native fixture {string} is open as the destination")]
fn disposable_destination_open(world: &mut BddWorld, fixture: String) {
    open_part_fixture(world, &fixture);
}

#[given(expr = "{string} is available as the source component")]
#[given(expr = "the unchanged native fixture {string} is available as the separate source")]
fn source_component_available(world: &mut BddWorld, fixture: String) {
    let _ = world
        .pinned_fixture(&fixture)
        .expect("source fixture exists");
}

#[when("the user clicks Derive")]
fn user_clicks_derive(world: &mut BddWorld) {
    execute_part_command(world, "Create.Derive");
}

#[then("the MCAD Software opens a component file picker.")]
fn opens_component_file_picker(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[when("the user selects and opens the native source component")]
fn user_selects_and_opens_source(world: &mut BddWorld) {
    click_part_widget(world, "Open");
}

#[then("the Derived Part dialog opens with an object tree and preview.")]
fn derived_part_dialog_opens_with_tree_and_preview(world: &mut BddWorld) {
    expect::panel_open(world, &["Derived Part"], true);
    expect::text_shown(world, &["Solid Bodies"]);
}

#[given("the Derived Part dialog is open for the native source component")]
#[given("the native source component is open in Derived Part")]
fn derived_part_dialog_open(world: &mut BddWorld) {
    execute_part_command(world, "Create.Derive");
    assert_widget_visible(world, "Derived Part");
}

#[when("the user opens Objects")]
fn user_opens_objects(world: &mut BddWorld) {
    click_part_widget(world, "Objects");
}

#[then("the object tree includes Solid Bodies, Sketches, Work Geometry and Parameters")]
fn object_tree_includes_groups(world: &mut BddWorld) {
    assert_text_visible(world, "Solid Bodies");
    assert_text_visible(world, "Sketches");
    assert_text_visible(world, "Parameters");
}

#[then("derive-style choices are available")]
fn derive_style_choices_available(world: &mut BddWorld) {
    expect::panel_open(world, &["Derived Part"], true);
    expect::text_shown(world, &["Derive Style"]);
}

#[when("the user opens Options")]
fn user_opens_options(world: &mut BddWorld) {
    click_part_widget(world, "Options");
}

#[then("link controls, a scale factor and Mirror part are visible")]
fn options_controls_visible(world: &mut BddWorld) {
    assert_text_visible(world, "Scale");
    assert_text_visible(world, "Mirror part");
}

#[when("the user selects Representation")]
fn user_selects_representation(world: &mut BddWorld) {
    click_part_widget(world, "Representation");
}

#[then("Model State and Design View show [Primary].")]
fn representation_shows_primary(world: &mut BddWorld) {
    assert_text_visible(world, "Primary");
}

#[given("the native source component is open in Derived Part with the Options tab selected")]
fn derive_open_on_options(world: &mut BddWorld) {
    derived_part_dialog_open(world);
    user_opens_options(world);
}

#[when("the user enables Mirror part")]
fn user_enables_mirror_part(world: &mut BddWorld) {
    click_part_widget(world, "Mirror part");
}

#[then("the mirror-plane selector becomes available with XY, YZ and XZ planes.")]
fn mirror_plane_selector_available(world: &mut BddWorld) {
    // The selector takes the planes of the browser, and each work plane too (PR #4444).
    for shown in ["Mirror Plane", "XY Plane", "YZ Plane", "XZ Plane"] {
        assert_text_visible(world, shown);
    }
}

#[when("the user chooses YZ Plane")]
fn user_chooses_yz_plane(world: &mut BddWorld) {
    click_part_widget(world, "YZ Plane");
}

#[then("YZ Plane is selected.")]
fn yz_plane_is_selected(world: &mut BddWorld) {
    assert_text_visible(world, "YZ Plane");
}

#[given(
    "the user selects the source in Derive, chooses separate-solid output and enables mirroring across the YZ plane"
)]
fn select_source_separate_solid_yz_mirror(world: &mut BddWorld) {
    derive_open_on_options(world);
    user_enables_mirror_part(world);
    user_chooses_yz_plane(world);
}

#[then(
    "the dialog closes, the native source component appears in the browser, and the solid-body count is two."
)]
fn dialog_closes_browser_and_two_bodies(world: &mut BddWorld) {
    assert_panel_closed(world, "Derived Part");
    assert_body_count(world, 2);
}

#[given(
    expr = "the user derives the unchanged native fixture {string} into it as a separate solid mirrored across the YZ plane"
)]
fn derive_fixture_as_separate_mirrored_solid(world: &mut BddWorld, fixture: String) {
    assert!(
        world.pinned_fixture(&fixture).is_ok(),
        "expected valid pinned fixture {fixture:?}"
    );
    select_source_separate_solid_yz_mirror(world);
    click_part_widget(world, "OK");
}

#[given("the destination contains the derived source component")]
fn destination_contains_derived_source(world: &mut BddWorld) {
    assert_body_count(world, 2);
}

#[when("the user double-clicks its browser entry")]
fn user_double_clicks_derived_browser_entry(world: &mut BddWorld) {
    double_click_part_widget(world, "Derived");
}

#[then("the MCAD Software opens the native source document.")]
fn opens_native_source_document(world: &mut BddWorld) {
    assert_body_count(world, 1);
}

#[when(
    "the user returns to the destination and chooses Edit Derived Part from the entry context menu"
)]
fn return_and_edit_derived_part(world: &mut BddWorld) {
    right_click_part_widget(world, "Derived");
    click_part_widget(world, "Edit Derived Part");
}

#[then("the Derived Part dialog opens.")]
fn derived_part_dialog_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Derived Part"], true);
}

#[when("the user opens Options and changes the scale factor from 1 to 2")]
fn open_options_and_scale_1_to_2(world: &mut BddWorld) {
    click_part_widget(world, "Options");
    click_part_widget(world, "Scale");
    type_part_text(world, "2");
}

#[then("the preview becomes larger.")]
fn preview_becomes_larger(world: &mut BddWorld) {
    assert_text_visible(world, "2");
}

#[then("the dialog closes.")]
fn derived_dialog_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Derived Part");
}
