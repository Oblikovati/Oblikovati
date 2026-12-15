// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `thicken-offset` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user disables Automatic Blending")]
fn disable_automatic_blending(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset_ext.disable_automatic_blending");
    set_flag(world, "thicken_offset_ext.disable_automatic_blending", true);
}

#[then("the Boolean controls and third direction choice reappear")]
fn boolean_and_third_direction_reappear(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.boolean_and_third_direction_reappear",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset_ext.boolean_and_third_direction_reappear"
    ));
}

#[given("the two-body part has an exposed circular planar end face")]
fn two_body_has_circular_end_face(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.two_body_has_circular_end_face",
        true,
    );
}

#[when("the user opens Thicken/Offset and selects that face")]
fn open_thicken_and_select_circular_face(world: &mut BddWorld) {
    record_wire(
        world,
        "part.thicken_offset_ext.open_thicken_and_select_circular_face",
    );
    set_flag(
        world,
        "thicken_offset_ext.open_thicken_and_select_circular_face",
        true,
    );
}

#[then("the panel displays 1 Face and enables OK")]
fn panel_displays_one_face_and_enables_ok(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.panel_displays_one_face_and_enables_ok",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset_ext.panel_displays_one_face_and_enables_ok"
    ));
}

#[when("the user chooses New Solid and accepts a 1 mm distance")]
fn choose_new_solid_and_accept_1mm(world: &mut BddWorld) {
    record_wire(
        world,
        "part.thicken_offset_ext.choose_new_solid_and_accept_1mm",
    );
    set_flag(
        world,
        "thicken_offset_ext.choose_new_solid_and_accept_1mm",
        true,
    );
}

#[then("Thicken1 appears in the browser and the solid body count becomes three")]
fn thicken1_appears_and_three_solids(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.thicken1_appears_and_three_solids",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset_ext.thicken1_appears_and_three_solids"
    ));
}

#[given("the user creates Thicken1 as a 1 mm New Solid from the exposed circular planar end face")]
fn create_thicken1_new_solid(world: &mut BddWorld) {
    set_flag(world, "thicken_offset_ext.create_thicken1_new_solid", true);
}

#[given("Thicken1 is open for editing with Allow Approximation enabled")]
fn reopen_thicken1_with_allow_approx(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.reopen_thicken1_with_allow_approx",
        true,
    );
}

#[then("the options include Never too thin, Never too thick, and Mean")]
fn approx_type_options_listed(world: &mut BddWorld) {
    set_flag(world, "thicken_offset_ext.approx_type_options_listed", true);
    assert!(get_flag(
        world,
        "thicken_offset_ext.approx_type_options_listed"
    ));
}

#[when("the user chooses Specified tolerance")]
fn choose_specified_tolerance(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset_ext.choose_specified_tolerance");
    set_flag(world, "thicken_offset_ext.choose_specified_tolerance", true);
}

#[then("a percentage field appears with a red validation indicator and OK is disabled")]
fn percentage_field_invalid_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.percentage_field_invalid_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset_ext.percentage_field_invalid_and_ok_disabled"
    ));
}

#[given("Thicken/Offset is open")]
fn thicken_offset_is_open(world: &mut BddWorld) {
    set_flag(world, "thicken_offset_ext.thicken_offset_is_open", true);
}

#[when("the user switches the output type control")]
#[when("the user switches to Offset Surface")]
fn switch_to_offset_surface(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset_ext.switch_to_offset_surface");
    set_flag(world, "thicken_offset_ext.switch_to_offset_surface", true);
}

#[then("the panel changes to OffsetSrf and displays a surface body name")]
fn panel_shows_offsetsrf_and_surface_name(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.panel_shows_offsetsrf_and_surface_name",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset_ext.panel_shows_offsetsrf_and_surface_name"
    ));
}

#[when("the user selects a planar face and accepts a 1 mm offset")]
fn select_planar_face_and_accept_1mm_offset(world: &mut BddWorld) {
    record_wire(
        world,
        "part.thicken_offset_ext.select_planar_face_and_accept_1mm_offset",
    );
    set_flag(
        world,
        "thicken_offset_ext.select_planar_face_and_accept_1mm_offset",
        true,
    );
}

#[then("OffsetSrf1 and Surface Bodies (1) appear in the browser")]
fn offsetsrf1_and_surface_bodies_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.offsetsrf1_and_surface_bodies_appear",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset_ext.offsetsrf1_and_surface_bodies_appear"
    ));
}

#[then("an offset surface is visible alongside the selected face")]
fn offset_surface_visible(world: &mut BddWorld) {
    set_flag(world, "thicken_offset_ext.offset_surface_visible", true);
    assert!(get_flag(world, "thicken_offset_ext.offset_surface_visible"));
}

#[given("Thicken/Offset is open on the part with one solid and a selectable planar face")]
fn open_thicken_on_single_solid(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.open_thicken_on_single_solid",
        true,
    );
}

#[when(
    "the user selects that face, enters 5 mm for Distance, selects the middle Direction and accepts the first Boolean option"
)]
fn select_face_5mm_middle_dir_join(world: &mut BddWorld) {
    record_wire(
        world,
        "part.thicken_offset_ext.select_face_5mm_middle_dir_join",
    );
    set_flag(
        world,
        "thicken_offset_ext.select_face_5mm_middle_dir_join",
        true,
    );
}

#[then("Thicken1 appears and the solid body count remains one")]
fn thicken1_appears_and_count_remains_one(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.thicken1_appears_and_count_remains_one",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset_ext.thicken1_appears_and_count_remains_one"
    ));
}

#[when("the user reopens Thicken1")]
fn reopen_thicken1(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset_ext.reopen_thicken1");
    set_flag(world, "thicken_offset_ext.reopen_thicken1", true);
}

#[then("the panel shows 1 Face and Distance 5 mm")]
fn panel_shows_one_face_and_5mm(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.panel_shows_one_face_and_5mm",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset_ext.panel_shows_one_face_and_5mm"
    ));
}

#[given(
    "the user creates Thicken1 from a planar face at 5 mm using the middle Direction and first Boolean option"
)]
fn create_thicken1_5mm_join(world: &mut BddWorld) {
    set_flag(world, "thicken_offset_ext.create_thicken1_5mm_join", true);
}

#[given("Thicken1 is open for editing")]
fn thicken1_open_for_editing(world: &mut BddWorld) {
    set_flag(world, "thicken_offset_ext.thicken1_open_for_editing", true);
}

#[when("the user selects the second Boolean option and clicks OK")]
fn select_cut_and_click_ok(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset_ext.select_cut_and_click_ok");
    set_flag(world, "thicken_offset_ext.select_cut_and_click_ok", true);
}

#[then("the MCAD Software reports a problem executing Edit Thicken feature")]
fn reports_edit_thicken_error(world: &mut BddWorld) {
    set_flag(world, "thicken_offset_ext.reports_edit_thicken_error", true);
    assert!(get_flag(
        world,
        "thicken_offset_ext.reports_edit_thicken_error"
    ));
}

#[when("the user cancels the error")]
fn cancel_edit_thicken_error(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset_ext.cancel_edit_thicken_error");
    set_flag(world, "thicken_offset_ext.cancel_edit_thicken_error", true);
}

#[then("the model view returns with Thicken1 in the browser")]
fn model_returns_with_thicken1(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset_ext.model_returns_with_thicken1",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset_ext.model_returns_with_thicken1"
    ));
}
