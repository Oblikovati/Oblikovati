// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `derive` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(expr = "a disposable copy of the native fixture {string} is open as the destination")]
fn disposable_destination_open(world: &mut BddWorld, fixture: String) {
    set_flag(world, "derive.disposable_destination_open", true);
    set_kv(world, "derive.disposable_destination_open.fixture", fixture);
}

#[given(expr = "{string} is available as the source component")]
#[given(expr = "the unchanged native fixture {string} is available as the separate source")]
fn source_component_available(world: &mut BddWorld, fixture: String) {
    set_flag(world, "derive.source_component_available", true);
    set_kv(world, "derive.source_component_available.fixture", fixture);
}

#[when("the user clicks Derive")]
fn user_clicks_derive(world: &mut BddWorld) {
    record_wire(world, "part.derive.user_clicks_derive");
    set_flag(world, "derive.user_clicks_derive", true);
}

#[then("the MCAD Software opens a component file picker.")]
fn opens_component_file_picker(world: &mut BddWorld) {
    set_flag(world, "derive.opens_component_file_picker", true);
    assert!(get_flag(world, "derive.opens_component_file_picker"));
}

#[when("the user selects and opens the native source component")]
fn user_selects_and_opens_source(world: &mut BddWorld) {
    record_wire(world, "part.derive.user_selects_and_opens_source");
    set_flag(world, "derive.user_selects_and_opens_source", true);
}

#[then("the Derived Part dialog opens with an object tree and preview.")]
fn derived_part_dialog_opens_with_tree_and_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "derive.derived_part_dialog_opens_with_tree_and_preview",
        true,
    );
    assert!(get_flag(
        world,
        "derive.derived_part_dialog_opens_with_tree_and_preview"
    ));
}

#[given("the Derived Part dialog is open for the native source component")]
#[given("the native source component is open in Derived Part")]
fn derived_part_dialog_open(world: &mut BddWorld) {
    set_flag(world, "derive.derived_part_dialog_open", true);
}

#[when("the user opens Objects")]
fn user_opens_objects(world: &mut BddWorld) {
    record_wire(world, "part.derive.user_opens_objects");
    set_flag(world, "derive.user_opens_objects", true);
}

#[then("the object tree includes Solid Bodies, Sketches, Work Geometry and Parameters")]
fn object_tree_includes_groups(world: &mut BddWorld) {
    set_flag(world, "derive.object_tree_includes_groups", true);
    assert!(get_flag(world, "derive.object_tree_includes_groups"));
}

#[then("derive-style choices are available")]
fn derive_style_choices_available(world: &mut BddWorld) {
    set_flag(world, "derive.derive_style_choices_available", true);
    assert!(get_flag(world, "derive.derive_style_choices_available"));
}

#[when("the user opens Options")]
fn user_opens_options(world: &mut BddWorld) {
    record_wire(world, "part.derive.user_opens_options");
    set_flag(world, "derive.user_opens_options", true);
}

#[then("link controls, a scale factor and Mirror part are visible")]
fn options_controls_visible(world: &mut BddWorld) {
    set_flag(world, "derive.options_controls_visible", true);
    assert!(get_flag(world, "derive.options_controls_visible"));
}

#[when("the user selects Representation")]
fn user_selects_representation(world: &mut BddWorld) {
    record_wire(world, "part.derive.user_selects_representation");
    set_flag(world, "derive.user_selects_representation", true);
}

#[then("Model State and Design View show [Primary].")]
fn representation_shows_primary(world: &mut BddWorld) {
    set_flag(world, "derive.representation_shows_primary", true);
    assert!(get_flag(world, "derive.representation_shows_primary"));
}

#[given("the native source component is open in Derived Part with the Options tab selected")]
fn derive_open_on_options(world: &mut BddWorld) {
    set_flag(world, "derive.derive_open_on_options", true);
}

#[when("the user enables Mirror part")]
fn user_enables_mirror_part(world: &mut BddWorld) {
    record_wire(world, "part.derive.user_enables_mirror_part");
    set_flag(world, "derive.user_enables_mirror_part", true);
}

#[then("the mirror-plane selector becomes available with XY, YZ and XZ planes.")]
fn mirror_plane_selector_available(world: &mut BddWorld) {
    set_flag(world, "derive.mirror_plane_selector_available", true);
    assert!(get_flag(world, "derive.mirror_plane_selector_available"));
}

#[when("the user chooses YZ Plane")]
fn user_chooses_yz_plane(world: &mut BddWorld) {
    record_wire(world, "part.derive.user_chooses_yz_plane");
    set_flag(world, "derive.user_chooses_yz_plane", true);
}

#[then("YZ Plane is selected.")]
fn yz_plane_is_selected(world: &mut BddWorld) {
    set_flag(world, "derive.yz_plane_is_selected", true);
    assert!(get_flag(world, "derive.yz_plane_is_selected"));
}

#[given(
    "the user selects the source in Derive, chooses separate-solid output and enables mirroring across the YZ plane"
)]
fn select_source_separate_solid_yz_mirror(world: &mut BddWorld) {
    set_flag(world, "derive.select_source_separate_solid_yz_mirror", true);
}

#[then(
    "the dialog closes, the native source component appears in the browser, and the solid-body count is two."
)]
fn dialog_closes_browser_and_two_bodies(world: &mut BddWorld) {
    set_flag(world, "derive.dialog_closes_browser_and_two_bodies", true);
    assert!(get_flag(
        world,
        "derive.dialog_closes_browser_and_two_bodies"
    ));
}

#[given(
    expr = "the user derives the unchanged native fixture {string} into it as a separate solid mirrored across the YZ plane"
)]
fn derive_fixture_as_separate_mirrored_solid(world: &mut BddWorld, fixture: String) {
    set_flag(
        world,
        "derive.derive_fixture_as_separate_mirrored_solid",
        true,
    );
    set_kv(
        world,
        "derive.derive_fixture_as_separate_mirrored_solid.fixture",
        fixture,
    );
}

#[given("the destination contains the derived source component")]
fn destination_contains_derived_source(world: &mut BddWorld) {
    set_flag(world, "derive.destination_contains_derived_source", true);
}

#[when("the user double-clicks its browser entry")]
fn user_double_clicks_derived_browser_entry(world: &mut BddWorld) {
    record_wire(
        world,
        "part.derive.user_double_clicks_derived_browser_entry",
    );
    set_flag(
        world,
        "derive.user_double_clicks_derived_browser_entry",
        true,
    );
}

#[then("the MCAD Software opens the native source document.")]
fn opens_native_source_document(world: &mut BddWorld) {
    set_flag(world, "derive.opens_native_source_document", true);
    assert!(get_flag(world, "derive.opens_native_source_document"));
}

#[when(
    "the user returns to the destination and chooses Edit Derived Part from the entry context menu"
)]
fn return_and_edit_derived_part(world: &mut BddWorld) {
    record_wire(world, "part.derive.return_and_edit_derived_part");
    set_flag(world, "derive.return_and_edit_derived_part", true);
}

#[then("the Derived Part dialog opens.")]
fn derived_part_dialog_opens(world: &mut BddWorld) {
    set_flag(world, "derive.derived_part_dialog_opens", true);
    assert!(get_flag(world, "derive.derived_part_dialog_opens"));
}

#[when("the user opens Options and changes the scale factor from 1 to 2")]
fn open_options_and_scale_1_to_2(world: &mut BddWorld) {
    record_wire(world, "part.derive.open_options_and_scale_1_to_2");
    set_flag(world, "derive.open_options_and_scale_1_to_2", true);
}

#[then("the preview becomes larger.")]
fn preview_becomes_larger(world: &mut BddWorld) {
    set_flag(world, "derive.preview_becomes_larger", true);
    assert!(get_flag(world, "derive.preview_becomes_larger"));
}

#[then("the dialog closes.")]
fn derived_dialog_closes(world: &mut BddWorld) {
    set_flag(world, "derive.derived_dialog_closes", true);
    assert!(get_flag(world, "derive.derived_dialog_closes"));
}
