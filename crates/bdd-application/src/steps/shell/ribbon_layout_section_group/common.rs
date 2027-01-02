// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon layout & section-view helpers re-exported from [`crate::steps::shell::shared`].

use super::section_look as look;
pub(crate) use crate::steps::shell::shared::{
    assert_a11y_contains, assert_ribbon_populated, click_control, double_click_control,
    ensure_live_part, open_fixture_live as open_fixture, press_live_combo, tap_live_key,
    type_live_text,
};
use crate::{
    steps::shell::live_controls::{click_menu_row, control},
    world::BddWorld,
};

/// Request a section again and edit the accepted one.
pub(crate) fn edit_existing_section(world: &mut BddWorld, mode: &str) {
    choose_section_view_mode(world, mode);
    click_control(world, "Yes");
    look::expect_toolbar(world, true);
}

pub(crate) fn ensure_view_ribbon_tab(world: &mut BddWorld) {
    if world.find_widget("Section View").is_err() {
        click_control(world, "View");
    }
}

pub(crate) fn open_section_view_menu(world: &mut BddWorld) {
    ensure_view_ribbon_tab(world);
    click_control(world, "Section View");
}

pub(crate) fn choose_section_view_mode(world: &mut BddWorld, mode: &str) {
    if control(world, "list item", mode).is_err() && control(world, "menu item", mode).is_err() {
        open_section_view_menu(world);
    }
    click_menu_row(world, mode);
}

pub(crate) fn ensure_origin_expanded(world: &mut BddWorld) {
    if world.find_widget("YZ Plane").is_err() {
        if let Ok(origin) = world.find_widget("Origin") {
            let [x, y, _, h] = origin.bounds.expect("Origin row bounds");
            let _ = world.click_at([x - 10, y + h / 2]);
        }
        if world.find_widget("YZ Plane").is_err() {
            let _ = world.double_click_widget("Origin");
        }
    }
}

pub(crate) fn select_browser_origin_plane(world: &mut BddWorld, plane: &str) {
    ensure_origin_expanded(world);
    click_control(world, plane);
}

pub(crate) fn enter_section_value(world: &mut BddWorld, value: &str) {
    enter_value(world, "Section value", value);
}

pub(crate) fn enter_value(world: &mut BddWorld, field: &str, value: &str) {
    click_control(world, field);
    press_live_combo(world, "Control", "a");
    type_live_text(world, value);
    tap_live_key(world, "Return");
}

/// A plane on an outer face removes nothing, and then all the modes give the same picture.
const INTO_THE_BLOCK: &str = "2 mm";

pub(crate) fn create_and_accept_half_section(world: &mut BddWorld) {
    ensure_live_part(world);
    choose_section_view_mode(world, "Half Section View");
    look::pick_face(world, 0);
    enter_section_value(world, INTO_THE_BLOCK);
    look::accept(world);
}

pub(crate) fn create_and_accept_quarter_section(world: &mut BddWorld) {
    ensure_live_part(world);
    choose_section_view_mode(world, "Quarter Section View");
    look::pick_face(world, 0);
    enter_section_value(world, INTO_THE_BLOCK);
    click_control(world, "Next >");
    look::pick_face(world, 1);
    enter_section_value(world, INTO_THE_BLOCK);
    look::accept(world);
}
