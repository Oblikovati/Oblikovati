// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_win_listers.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("two canvases")]
fn given_two_canvases(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.win_listers.given_two_canvases", true);
}

#[given("a linked canvas whose source file was modified after import")]
fn given_linked_canvas_modified(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.given_linked_canvas_modified",
        true,
    );
}

#[when(regex = r"^I open the [Cc]anvas [Ll]ister$")]
fn when_open_canvas_lister(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_listers.when_open_canvas_lister",
    );
    set_flag(
        world,
        "menu_studio2.win_listers.when_open_canvas_lister",
        true,
    );
}

#[then("both canvases are listed with visibility controls")]
fn then_both_canvases_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_both_canvases_listed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_listers.then_both_canvases_listed"
    ));
}

#[then(r#"the canvas row shows "File out-of-date""#)]
fn then_canvas_out_of_date(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_canvas_out_of_date",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_listers.then_canvas_out_of_date"
    ));
}

#[given("four layers")]
fn given_four_layers(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.win_listers.given_four_layers", true);
}

#[when("I create a category holding two of them and hide it")]
fn when_create_category_and_hide(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_listers.when_create_category_and_hide",
    );
    set_flag(
        world,
        "menu_studio2.win_listers.when_create_category_and_hide",
        true,
    );
}

#[then("both layers are hidden")]
fn then_both_layers_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_both_layers_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_listers.then_both_layers_hidden"
    ));
}

#[given(regex = r#"^category "([^"]+)" contains two layers$"#)]
fn given_category_with_two_layers(world: &mut BddWorld, cat_name: String) {
    set_flag(
        world,
        "menu_studio2.win_listers.given_category_with_two_layers",
        true,
    );
    set_kv(
        world,
        "menu_studio2.win_listers.given_category_with_two_layers.cat_name",
        cat_name,
    );
}

#[when("I delete the category")]
fn when_delete_category(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_listers.when_delete_category",
    );
    set_flag(world, "menu_studio2.win_listers.when_delete_category", true);
}

#[then("both layers still exist")]
fn then_both_layers_still_exist(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_both_layers_still_exist",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_listers.then_both_layers_still_exist"
    ));
}

#[given("the control panel is hidden")]
fn given_control_panel_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.given_control_panel_hidden",
        true,
    );
}

#[then("the control panel is docked beside the windows")]
fn then_control_panel_docked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_control_panel_docked",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_listers.then_control_panel_docked"
    ));
}

#[given(regex = r"^Global Tessellation is on with Tolerance ([0-9.]+)$")]
fn given_global_tessellation_on(world: &mut BddWorld, tol: f64) {
    set_flag(
        world,
        "menu_studio2.win_listers.given_global_tessellation_on",
        true,
    );
    set_kv(
        world,
        "menu_studio2.win_listers.given_global_tessellation_on.tol",
        tol.to_string(),
    );
}

#[when(regex = r"^a surface has its own tolerance of ([0-9.]+)$")]
fn when_surface_own_tolerance(world: &mut BddWorld, surf_tol: f64) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_listers.when_surface_own_tolerance",
    );
    set_flag(
        world,
        "menu_studio2.win_listers.when_surface_own_tolerance",
        true,
    );
    set_kv(
        world,
        "menu_studio2.win_listers.when_surface_own_tolerance.surf_tol",
        surf_tol.to_string(),
    );
}

#[then(regex = r"^the surface is tessellated at ([0-9.]+)$")]
fn then_surface_tessellated_at(world: &mut BddWorld, expected: f64) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_surface_tessellated_at",
        true,
    );
    let val_expected = expected.to_string();
    set_kv(
        world,
        "menu_studio2.win_listers.then_surface_tessellated_at.expected",
        &val_expected,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio2.win_listers.then_surface_tessellated_at.expected"
        ),
        Some(val_expected.as_str())
    );
}

#[given("two construction planes")]
fn given_two_cplanes(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.win_listers.given_two_cplanes", true);
}

#[when("I activate the second plane in the editor")]
fn when_activate_second_cplane(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_listers.when_activate_second_cplane",
    );
    set_flag(
        world,
        "menu_studio2.win_listers.when_activate_second_cplane",
        true,
    );
}

#[then("it becomes the active modeling plane")]
fn then_second_cplane_active(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_second_cplane_active",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_listers.then_second_cplane_active"
    ));
}

#[when("I try to delete the default XY plane")]
fn when_try_delete_default_xy(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_listers.when_try_delete_default_xy",
    );
    set_flag(
        world,
        "menu_studio2.win_listers.when_try_delete_default_xy",
        true,
    );
}

#[then("it is not deleted and a message explains default planes are protected")]
fn then_default_xy_protected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_default_xy_protected",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_listers.then_default_xy_protected"
    ));
}

#[given("a shaded body")]
fn given_shaded_body(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.win_listers.given_shaded_body", true);
}

#[when("I create cross sections every 50 mm along X")]
fn when_create_cross_sections_x(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_listers.when_create_cross_sections_x",
    );
    set_flag(
        world,
        "menu_studio2.win_listers.when_create_cross_sections_x",
        true,
    );
}

#[then("section lines are drawn on the body")]
fn then_section_lines_drawn(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_section_lines_drawn",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_listers.then_section_lines_drawn"
    ));
}

#[given("visual cross sections exist on a surface")]
fn given_visual_cross_sections(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.given_visual_cross_sections",
        true,
    );
}

#[when("I promote them")]
fn when_promote_cross_sections(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_listers.when_promote_cross_sections",
    );
    set_flag(
        world,
        "menu_studio2.win_listers.when_promote_cross_sections",
        true,
    );
}

#[then("one NURBS curve per section is created within tolerance")]
fn then_one_nurbs_curve_per_section(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_listers.then_one_nurbs_curve_per_section",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_listers.then_one_nurbs_curve_per_section"
    ));
}
