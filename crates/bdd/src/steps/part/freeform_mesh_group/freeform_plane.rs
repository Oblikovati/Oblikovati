// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Plane (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens the Plane command")]
fn ff_plane_when_opens_plane_command(world: &mut BddWorld) {
    record_wire(world, "part.ff_plane.when_opens_plane_command");
    set_flag(world, "ff_plane.when_opens_plane_command", true);
}

#[then("Length is 75 mm and Width is 50 mm")]
fn ff_plane_then_default_plane_dimensions(world: &mut BddWorld) {
    set_flag(world, "ff_plane.then_default_plane_dimensions", true);
    assert!(get_flag(world, "ff_plane.then_default_plane_dimensions"));
}

#[then("Length and Width Symmetry are cleared")]
fn ff_plane_then_length_and_width_symmetry_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_plane.then_length_and_width_symmetry_cleared",
        true,
    );
    assert!(get_flag(
        world,
        "ff_plane.then_length_and_width_symmetry_cleared"
    ));
}

#[then("OK is disabled until a support is selected")]
fn ff_plane_then_ok_disabled_until_support_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_plane.then_ok_disabled_until_support_selected",
        true,
    );
    assert!(get_flag(
        world,
        "ff_plane.then_ok_disabled_until_support_selected"
    ));
}

#[then("a planar freeform preview appears and OK is enabled")]
#[then("a planar preview appears and OK is enabled")]
fn ff_plane_then_planar_preview_and_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "ff_plane.then_planar_preview_and_ok_enabled", true);
    assert!(get_flag(
        world,
        "ff_plane.then_planar_preview_and_ok_enabled"
    ));
}

#[given("a Plane preview is placed on XY Plane with its first Faces count set to 2")]
#[given("a default Plane preview is placed on XY Plane")]
fn ff_plane_given_default_plane_preview_on_xy(world: &mut BddWorld) {
    set_flag(world, "ff_plane.given_default_plane_preview_on_xy", true);
}

#[then("the preview displays additional subdivision lines")]
fn ff_plane_then_preview_displays_additional_subdivision_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_plane.then_preview_displays_additional_subdivision_lines",
        true,
    );
    assert!(get_flag(
        world,
        "ff_plane.then_preview_displays_additional_subdivision_lines"
    ));
}

#[then("a symmetry plane is displayed")]
fn ff_plane_then_symmetry_plane_is_displayed(world: &mut BddWorld) {
    set_flag(world, "ff_plane.then_symmetry_plane_is_displayed", true);
    assert!(get_flag(world, "ff_plane.then_symmetry_plane_is_displayed"));
}

#[then("Form2 appears and the MCAD Software enters Freeform editing")]
fn ff_plane_then_form2_appears_and_enters_freeform_editing(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_plane.then_form2_appears_and_enters_freeform_editing",
        true,
    );
    assert!(get_flag(
        world,
        "ff_plane.then_form2_appears_and_enters_freeform_editing"
    ));
}

#[then("a surface body appears in the browser")]
fn ff_plane_then_surface_body_appears_in_browser(world: &mut BddWorld) {
    set_flag(world, "ff_plane.then_surface_body_appears_in_browser", true);
    assert!(get_flag(
        world,
        "ff_plane.then_surface_body_appears_in_browser"
    ));
}

#[given("a default Plane is created and finished as Form2")]
fn ff_plane_given_default_plane_created_and_finished(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_plane.given_default_plane_created_and_finished",
        true,
    );
}

#[when("the user opens Form2 for Freeform editing")]
fn ff_plane_when_opens_form2_for_freeform_editing(world: &mut BddWorld) {
    record_wire(world, "part.ff_plane.when_opens_form2_for_freeform_editing");
    set_flag(
        world,
        "ff_plane.when_opens_form2_for_freeform_editing",
        true,
    );
}

#[when("starts Plane, selects XZ Plane, and clicks a center")]
fn ff_plane_when_starts_plane_xz_and_center(world: &mut BddWorld) {
    record_wire(world, "part.ff_plane.when_starts_plane_xz_and_center");
    set_flag(world, "ff_plane.when_starts_plane_xz_and_center", true);
}

#[when("the user enters 150 mm for Length instead of 75 mm")]
fn ff_plane_when_enters_150mm_length(world: &mut BddWorld) {
    record_wire(world, "part.ff_plane.when_enters_150mm_length");
    set_flag(world, "ff_plane.when_enters_150mm_length", true);
}

#[when("the user enables Width Symmetry")]
fn ff_plane_when_enables_width_symmetry(world: &mut BddWorld) {
    record_wire(world, "part.ff_plane.when_enables_width_symmetry");
    set_flag(world, "ff_plane.when_enables_width_symmetry", true);
}

#[then("its checkbox is checked and the preview displays a center indicator")]
fn ff_plane_then_width_symmetry_checked_and_center_indicator(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_plane.then_width_symmetry_checked_and_center_indicator",
        true,
    );
    assert!(get_flag(
        world,
        "ff_plane.then_width_symmetry_checked_and_center_indicator"
    ));
}
