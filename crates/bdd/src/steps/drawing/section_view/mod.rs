// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/section-view/section-view.feature` (#4301).

mod edit_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        click_widget_live, ensure_base_view, ensure_drawing_document, list_views, record_wire,
        refresh_drawing_state, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddSectionViewArgs, DrawingViewInfo};

pub(super) fn ensure_section_base(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(base) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return base.name;
    }
    ensure_base_view(world, "VIEW:1", 120.0, 140.0)
}

pub(super) fn find_section_view(world: &BddWorld) -> Option<DrawingViewInfo> {
    list_views(world)
        .into_iter()
        .rev()
        .find(|v| v.type_ == "section")
}

pub(super) fn open_section_form(world: &mut BddWorld) {
    let base = ensure_section_base(world);
    let _ = click_widget_live(world, "Section");
    let _ = click_widget_live(world, &base);
    let node = wait_for_widget(world, &base);
    let c = node.center().unwrap_or([360, 320]);
    world
        .click_at([c[0], c[1].saturating_sub(50)])
        .expect("click first section line point");
    world
        .click_at([c[0], c[1].saturating_add(50)])
        .expect("click second section line point");
    let _ = right_click_widget_live(world, &base);
    let _ = click_widget_live(world, "Continue");
    let _ = wait_for_widget(world, "Section View");
    world.drawing.active_dialog = Some("Section View".into());
}

pub(super) fn place_section_view_wire(world: &mut BddWorld) -> DrawingViewInfo {
    let base = ensure_section_base(world);
    record_wire(world, "drawingViews.addSection");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_section(&AddSectionViewArgs {
            name: "SECTION A-A".into(),
            parent_view: base,
            x1: 0.0,
            y1: -28.0,
            x2: 0.0,
            y2: 28.0,
            center_xmm: 240.0,
            center_ymm: 140.0,
            full_depth: true,
            section_depth_mm: 0.0,
            reverse: false,
            section_type: String::new(),
        })
        .expect("drawingViews.addSection should succeed");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
    res.view
}
