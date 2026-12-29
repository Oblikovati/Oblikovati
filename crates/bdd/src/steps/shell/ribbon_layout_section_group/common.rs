// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon layout & section-view helpers re-exported from [`crate::steps::shell::shared`].

pub(crate) use crate::steps::shell::shared::{
    assert_a11y_contains, assert_camera_valid, assert_ribbon_populated, click_control,
    double_click_control, ensure_live_part, open_fixture_live as open_fixture, press_live_combo,
    tap_live_key, type_live_text,
};
use crate::{
    steps::shell::live_controls::{click_menu_row, click_until, control},
    world::BddWorld,
};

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

pub(crate) fn click_solid_planar_face(world: &mut BddWorld) {
    let [px, py] = crate::steps::part::part_viewport_center(world);
    let points = [
        [px, py],
        [px - 30, py - 40],
        [px + 30, py - 30],
        [px - 40, py + 30],
        crate::steps::shell::ribbon_panels::face_of_block(world),
        [px + 40, py + 20],
        [px, py - 50],
        [px, py + 50],
    ];
    click_until(world, "section at a face", &points, |world| {
        let is_cut = section_clipping_active(world);
        is_cut
            .then_some(())
            .ok_or_else(|| "expected a clipping plane, got none".to_owned())
    });
}

fn section_clipping_active(world: &BddWorld) -> bool {
    world
        .client()
        .ok()
        .and_then(|c| c.view().clipping_planes().ok())
        .and_then(|r| r.planes)
        .is_some_and(|p| !p.is_empty())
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
    click_control(world, "Section value");
    press_live_combo(world, "Control", "a");
    type_live_text(world, value);
    tap_live_key(world, "Return");
}

pub(crate) fn create_and_accept_half_section(world: &mut BddWorld) {
    ensure_live_part(world);
    choose_section_view_mode(world, "Half Section View");
    click_solid_planar_face(world);
    click_control(world, "OK");
}

pub(crate) fn create_and_accept_quarter_section(world: &mut BddWorld) {
    ensure_live_part(world);
    choose_section_view_mode(world, "Quarter Section View");
    select_browser_origin_plane(world, "YZ Plane");
    click_control(world, "Next >");
    select_browser_origin_plane(world, "XZ Plane");
    click_control(world, "OK");
}
