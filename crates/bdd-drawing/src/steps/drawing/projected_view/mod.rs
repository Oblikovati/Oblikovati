// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/projected-view/projected-view.feature` (#4434).

mod advanced_steps;
mod steps;

use crate::{
    steps::{
        drawing::{
            helpers::{
                click_menu_item_live, list_views, refresh_drawing_state, sheet_mm_to_screen,
            },
            view_ui::{
                PREVIEW, middle, open_view, start_view_command, view_on_screen, wait_for_marks,
            },
        },
        expect,
    },
    world::BddWorld,
};
use oblikovati_api::wire::DrawingViewInfo;

const START: &str = "Select view location";
const ANOTHER: &str = "Select another view location or right-click and choose Create";
/// The places of new views, from the middle of the parent.
const ABOVE: [f64; 2] = [0.0, 45.0];
const BELOW: [f64; 2] = [0.0, -45.0];
const RIGHT: [f64; 2] = [90.0, 0.0];
const DIAGONAL: [f64; 2] = [90.0, -60.0];

/// The base view that the user placed last.
fn base(world: &BddWorld) -> DrawingViewInfo {
    let views = list_views(world);
    let base = views.iter().rfind(|view| view.type_ == "base");
    base.cloned()
        .unwrap_or_else(|| panic!("expected a base view, got {views:?}"))
}

fn children(world: &BddWorld) -> Vec<DrawingViewInfo> {
    let views = list_views(world).into_iter();
    views.filter(|view| view.type_ == "projected").collect()
}

/// The projected view that the steps edit.
fn child(world: &BddWorld) -> DrawingViewInfo {
    let first = children(world).into_iter().next();
    first.expect("a projected view on the sheet")
}

fn start_projected(world: &mut BddWorld) {
    start_view_command(world, "Projected");
    expect::status(world, &[START]);
}

fn select_base(world: &mut BddWorld) {
    let at = middle(view_on_screen(world, &base(world).name));
    world.click_at(at).expect("click the base view");
    wait_for_marks(world, "Selected View", 1);
}

/// Click a place on the sheet; `count` new views then wait for Create.
fn stage(world: &mut BddWorld, by_mm: [f64; 2], count: usize) {
    let base = base(world);
    let at = [base.center_xmm + by_mm[0], base.center_ymm + by_mm[1]];
    let place = sheet_mm_to_screen(world, at);
    let clicked = world.click_at(place);
    clicked.unwrap_or_else(|cause| panic!("click the sheet at {at:?}: {cause}"));
    wait_for_marks(world, PREVIEW, count);
}

fn create(world: &mut BddWorld) {
    let count = list_views(world).len();
    let staged = wait_for_marks_any(world);
    let base = base(world);
    let beside = [base.center_xmm + 45.0, base.center_ymm + 22.0];
    let place = sheet_mm_to_screen(world, beside);
    world.right_click_at(place).expect("right-click the sheet");
    click_menu_item_live(world, "Create");
    wait_for_marks(world, PREVIEW, 0);
    expect::status(world, &["Added view"]);
    refresh_drawing_state(world);
    assert_eq!(list_views(world).len(), count + staged, "the new views");
}

fn wait_for_marks_any(world: &BddWorld) -> usize {
    crate::steps::drawing::view_ui::marks(world, PREVIEW).len()
}

/// Place one projected view at the right of the base view, in line with it.
pub(crate) fn place_beside(world: &mut BddWorld) {
    project(world, &[RIGHT]);
}

/// Place projected views as a user does.
fn project(world: &mut BddWorld, places: &[[f64; 2]]) {
    select_base(world);
    start_projected(world);
    for (index, by_mm) in places.iter().enumerate() {
        stage(world, *by_mm, index + 1);
    }
    create(world);
}

fn edit_child(world: &mut BddWorld) {
    let child = child(world);
    open_view(world, &child);
}

/// Place one projected view above its parent.
pub(crate) fn place_above(world: &mut BddWorld) {
    project(world, &[ABOVE]);
}
