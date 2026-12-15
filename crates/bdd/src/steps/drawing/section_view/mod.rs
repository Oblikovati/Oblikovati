// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/section-view/section-view.feature` (#4301).

mod edit_steps;
mod steps;

use crate::{
    steps::drawing::{
        drawing_view_shared::{sheet_mm_to_screen, view_center_screen},
        helpers::{
            assert_widget_absent, click_widget_live, ensure_base_view, ensure_drawing_document,
            list_views, refresh_drawing_state, wait_for_widget,
        },
    },
    world::BddWorld,
};
use oblikovati_api::wire::DrawingViewInfo;

pub(super) fn find_base_view(world: &mut BddWorld) -> DrawingViewInfo {
    ensure_drawing_document(world);
    if let Some(base) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return base;
    }
    let name = ensure_base_view(world, "VIEW:1", 120.0, 140.0);
    list_views(world)
        .into_iter()
        .find(|v| v.name == name)
        .expect("created base view")
}

pub(super) fn ensure_section_base(world: &mut BddWorld) -> String {
    find_base_view(world).name
}

pub(super) fn find_section_view(world: &BddWorld) -> Option<DrawingViewInfo> {
    list_views(world)
        .into_iter()
        .rev()
        .find(|v| v.type_ == "section")
}

pub(super) fn open_section_form(world: &mut BddWorld) {
    let base = find_base_view(world);
    let center = view_center_screen(world, &base);
    let p1 = sheet_mm_to_screen(world, base.center_xmm, base.center_ymm - 30.0);
    let p2 = sheet_mm_to_screen(world, base.center_xmm, base.center_ymm + 30.0);
    let _ = click_widget_live(world, "Section");
    let _ = wait_for_widget(world, "Select a view or view sketch");
    world
        .click_at(center)
        .expect("select base view for section");
    let _ = wait_for_widget(world, "Click section line endpoints");
    world.click_at(p1).expect("click first section line point");
    std::thread::sleep(std::time::Duration::from_millis(120));
    world.click_at(p2).expect("click second section line point");
    let _ = wait_for_widget(world, "choose Continue");
    world
        .right_click_at(center)
        .expect("open section line menu");
    let _ = click_widget_live(world, "Continue");
    let _ = wait_for_widget(world, "Section View");
    world.drawing.active_dialog = Some("Section View".into());
}

pub(super) fn place_section_view_live(world: &mut BddWorld) -> DrawingViewInfo {
    if world.find_widget("Section View").is_err() {
        open_section_form(world);
    }
    let base = find_base_view(world);
    let place = sheet_mm_to_screen(world, base.center_xmm + 120.0, base.center_ymm);
    world.click_at(place).expect("place section view on sheet");
    assert_widget_absent(world, "Section View");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
    find_section_view(world).expect("expected placed section view")
}

pub(super) fn choose_distance_depth_combo(world: &mut BddWorld) {
    let combo = click_widget_live(world, "Section Depth");
    std::thread::sleep(std::time::Duration::from_millis(120));
    let b = combo.bounds.expect("Section Depth combo bounds");
    let distance_item = [b[0].saturating_add(40), b[1].saturating_add(b[3] + 38)];
    world
        .click_at(distance_item)
        .unwrap_or_else(|e| panic!("select Distance depth at {distance_item:?}: {e}"));
}
