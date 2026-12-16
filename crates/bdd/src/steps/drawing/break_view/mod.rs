// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/break-view/break-view.feature` (#4301).

mod create_steps;
mod manage_steps;

use crate::{
    steps::drawing::{
        break_out::sheet_mm_to_screen_live,
        helpers::{
            add_projected_view_wire, click_widget_live, ensure_base_view, ensure_drawing_document,
            list_views, open_ribbon_tab, record_wire, refresh_drawing_state, set_model_reference,
            wait_for_widget,
        },
    },
    world::BddWorld,
};
use oblikovati_api::wire::AddBaseViewArgs;

pub(super) fn view_screen_point(
    world: &BddWorld,
    view_name: &str,
    dx_mm: f64,
    dy_mm: f64,
) -> [i16; 2] {
    let (vx, vy) = list_views(world)
        .into_iter()
        .find(|v| v.name == view_name)
        .map_or((160.0, 140.0), |v| (v.center_xmm, v.center_ymm));
    sheet_mm_to_screen_live(world, [vx + dx_mm, vy + dy_mm])
}

pub(super) fn parse_scale(text: &str) -> f64 {
    if let Some((num, den)) = text.split_once(':') {
        let n: f64 = num.trim().parse().unwrap_or(1.0);
        let d: f64 = den.trim().parse().unwrap_or(1.0);
        if d > 0.0 {
            return n / d;
        }
    }
    text.trim().parse().unwrap_or(1.0)
}

pub(super) fn place_base_at_scale(world: &mut BddWorld, relative: &str, scale_text: &str) {
    ensure_drawing_document(world);
    set_model_reference(world, relative);
    let scale = parse_scale(scale_text);
    record_wire(world, "drawingViews.addBase");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: "VIEW1".into(),
            orientation: "front".into(),
            scale,
            center_xmm: 160.0,
            center_ymm: 100.0,
            ..Default::default()
        })
        .expect("drawingViews.addBase should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name);
}

pub(super) fn ensure_break_base(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(base) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return base.name;
    }
    ensure_base_view(world, "VIEW1", 160.0, 100.0)
}

pub(super) fn ensure_break_projected(world: &mut BddWorld) -> String {
    if let Some(proj) = list_views(world)
        .into_iter()
        .find(|v| v.projected && v.name != "AUX1")
    {
        return proj.name;
    }
    let base = ensure_break_base(world);
    add_projected_view_wire(world, &base, "VIEW2", 160.0, 210.0)
}

pub(super) fn ensure_break_auxiliary(world: &mut BddWorld) -> String {
    if let Some(aux) = list_views(world)
        .into_iter()
        .find(|v| v.type_ == "auxiliary" || v.name == "AUX1")
    {
        return aux.name;
    }
    let base = ensure_break_base(world);
    add_projected_view_wire(world, &base, "AUX1", 260.0, 190.0)
}

pub(super) fn open_break_form(world: &mut BddWorld, target_view: &str) {
    open_ribbon_tab(world, "Place Views");
    let _ = click_widget_live(world, "Break");
    let _ = wait_for_widget(world, "view or view sketch");
    let pt = view_screen_point(world, target_view, 0.0, 0.0);
    crate::steps::drawing::helpers::click_until_widget(world, pt, "Propagate to parent view");
    let _ = wait_for_widget(world, "Propagate to parent view");
    world.drawing.selected_view = Some(target_view.into());
}
