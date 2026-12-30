// SPDX-License-Identifier: GPL-2.0-only
//! The user changes the panels, the place, and the form of the ribbon.

use super::{
    claims::{Display, Dock, PANELS, TABS},
    drive,
    view::RibbonView,
};
use crate::{
    steps::shell::live_controls::{click, eventually},
    world::BddWorld,
};
use cucumber::{gherkin::Step, when};
use oblikovati_bdd_core::steps::shell::browser_tree::layout::change_layout;

/// The first of the names in the text; "Create Freeform" comes before "Create".
fn first_of(names: &[&'static str], text: &str) -> Option<&'static str> {
    let places = names
        .iter()
        .filter_map(|name| Some((text.find(name)?, *name)));
    places
        .min_by_key(|(at, name)| (*at, usize::MAX - name.len()))
        .map(|it| it.1)
}

pub(super) fn panel_in(step: &Step) -> &'static str {
    let found = first_of(&PANELS, &step.value);
    found.unwrap_or_else(|| panic!("step {:?}: expected one of {PANELS:?}", step.value))
}

pub(super) fn tab_in(step: &Step) -> &'static str {
    let found = first_of(&TABS, &step.value);
    found.unwrap_or_else(|| panic!("step {:?}: expected one of {TABS:?}", step.value))
}

#[when("the user clears Modify in the panel list")]
#[when("the user clears Modify in the panel selector")]
#[when("the user clears Modify in the selector")]
#[when("the user clears Primitives in the panel selector")]
#[when("the user clicks Modify in the checklist")]
#[when("the user clicks Modify in the checklist again")]
#[when("the user hides Find from Show Panels on the Tools tab")]
#[when("the user hides Modify through Show Panels")]
#[when("the user hides Pattern using Show Panels in the Sketch tab context menu")]
#[when("the user selects Create in the panel selector")]
#[when("the user selects Find")]
#[when("the user selects Layout")]
#[when("the user selects Modify")]
#[when("the user selects Modify in Show Panels")]
#[when("the user selects Modify in the panel list")]
#[when("the user selects Modify in the panel selector")]
#[when("the user selects Modify in the selector")]
#[when("the user selects Navigate in Show Panels")]
#[when("the user selects Parameters")]
#[when("the user selects Parameters again")]
#[when("the user selects Parameters in Show Panels")]
#[when("the user selects Parameters in the list")]
#[when("the user selects Parameters in the panel list")]
#[when("the user selects Pattern")]
#[when("the user selects Simulation")]
#[when("the user selects Team Web")]
#[when("the user selects Tutorials")]
#[when("the user selects Tutorials again")]
#[when("the user selects the unchecked Parameters entry")]
fn choose_panel(world: &mut BddWorld, step: &Step) {
    let view = RibbonView::read(world).expect("accessible widgets");
    // Without an open list, the words tell about the button of the panel at the side.
    let is_button = view.list().is_none() && !view.has_context_menu();
    if is_button && step.value == "the user selects Modify" {
        return super::docked_groups::open_group(world, step);
    }
    drive::choose_panel(world, panel_in(step));
}

#[when("the user hides Modify through the direct panel selector")]
#[when("the user opens the panel selector and clears Create")]
#[when("the user opens the panel selector and clears Modify")]
#[when("the user opens the panel selector and selects Modify")]
#[when("the user opens the panel selector and selects Primitives")]
fn choose_in_selector(world: &mut BddWorld, step: &Step) {
    let view = RibbonView::read(world).expect("accessible widgets");
    if view.list().is_none() {
        drive::open_selector(world);
    }
    drive::choose_panel(world, panel_in(step));
}

#[when("the user clicks the direct panel selector")]
#[when("the user clicks the direct panel selector again")]
#[when("the user clicks the direct panel selector arrow")]
#[when("the user clicks the direct panel selector arrow again")]
#[when("the user clicks the direct panel selector at the bottom of the ribbon")]
#[when("the user clicks the panel selector at the right end of the ribbon")]
#[when("the user clicks the panel selector control")]
#[when("the user closes it with the same selector control")]
#[when("the user closes the panel selector")]
#[when("the user opens the Tools panel selector")]
#[when("the user opens the direct panel selector")]
#[when("the user opens the direct panel visibility list")]
#[when("the user opens the direct ribbon panel selector")]
#[when("the user opens the ribbon panel selector")]
fn click_selector(world: &mut BddWorld) {
    drive::click_selector(world);
}

#[when("the user opens Show Panels")]
#[when("the user opens Show Panels again")]
#[when("the user opens Show Panels from a ribbon panel title context menu")]
#[when("the user opens Show Panels from that menu")]
#[when("the user opens Show Panels from the Manage ribbon context menu")]
#[when("the user opens Show Panels from the Options panel title context menu")]
#[when("the user opens Show Panels from the Options panel title menu")]
#[when("the user opens Show Panels from the Sketch tab context menu")]
#[when("the user opens Show Panels from the Tools tab context menu")]
#[when("the user opens Show Panels from the active tab context menu")]
#[when("the user opens Show Panels from the ribbon context menu")]
#[when("the user opens Show Panels in the context menu")]
#[when("the user opens Show Panels on the Tools tab")]
#[when("the user opens Show Panels on the floating ribbon")]
#[when("the user opens Show Panels on the left-docked ribbon")]
#[when("the user opens Show Panels on the top ribbon")]
#[when("the user opens the View ribbon context menu and expand Show Panels")]
#[when("the user opens the compact ribbon context menu and expand Show Panels")]
#[when("the user opens the ribbon context menu and expand Show Panels")]
#[when("the user reopens Show Panels")]
#[when("the user reopens Show Panels from the Options panel title menu")]
#[when("the user reopens Show Panels from the Sketch tab context menu")]
#[when("the user reopens Show Panels from the active tab context menu")]
#[when("the user reopens Show Panels from the ribbon context menu")]
#[when("the user reopens Show Panels on the View ribbon")]
fn open_show_panels(world: &mut BddWorld, step: &Step) {
    let view = RibbonView::read(world).expect("accessible widgets");
    if !view.has_context_menu() {
        open_menu_at(world, &step.value);
    }
    drive::open_show_panels(world);
}

/// A step names a tab, the title of a panel, or neither of them as the place of the menu.
fn open_menu_at(world: &mut BddWorld, text: &str) {
    if text.contains("Options panel title") {
        drive::open_title_menu(world, "Options");
    } else if let (Some(tab), true) = (first_of(&TABS, text), text.contains(" tab")) {
        drive::open_tab_menu(world, tab);
    } else if text.contains("active tab") {
        let view = RibbonView::read(world).expect("accessible widgets");
        let tab = view.tab().expect("a ribbon tab in front").to_owned();
        drive::open_tab_menu(world, &tab);
    } else {
        drive::open_menu(world);
    }
}

#[when(
    regex = r"^the user right-clicks the (?:active |inactive )?(?:3D Model|Sketch|Inspect|Tools|Manage|View|Annotate|Surface)(?: ribbon)? tab$"
)]
fn right_click_tab(world: &mut BddWorld, step: &Step) {
    drive::open_tab_menu(world, tab_in(step));
}

#[when("the user right-clicks the Options panel title")]
fn right_click_title(world: &mut BddWorld, step: &Step) {
    drive::open_title_menu(world, panel_in(step));
}

#[when("the user returns to the 3D Model ribbon")]
#[when("the user returns to the 3D Model ribbon tab")]
#[when("the user switches to the View ribbon")]
#[when("the user selects the View ribbon tab")]
fn show_tab(world: &mut BddWorld, step: &Step) {
    drive::show_tab(world, tab_in(step));
}

#[when("the user switches to 3D Model and returns to Tools")]
#[when("the user switches to 3D Model and returns to View")]
fn show_other_tab_and_return(world: &mut BddWorld, step: &Step) {
    drive::show_tab(world, "3D Model");
    let back = if step.value.ends_with("Tools") {
        "Tools"
    } else {
        "View"
    };
    drive::show_tab(world, back);
}

/// A click on the tab in front opens or closes the commands of a minimized ribbon.
#[when("the user clicks the 3D Model tab")]
#[when("the user clicks the 3D Model tab once")]
fn click_tab(world: &mut BddWorld, step: &Step) {
    click(world, "tab", tab_in(step));
}

#[when("the user double-clicks the 3D Model tab")]
fn double_click_tab(world: &mut BddWorld, step: &Step) {
    crate::steps::shell::shared::double_click_control(world, tab_in(step));
}

#[when("the user opens the Modify additional command area")]
#[when("the user opens the Options additional command area")]
#[when("the user opens the Simplification additional command area")]
#[when("the user clicks the Options panel title")]
fn open_area(world: &mut BddWorld, step: &Step) {
    if step.value.ends_with("title") {
        return click(world, "label", &format!("{} panel", panel_in(step)));
    }
    drive::open_area(world, panel_in(step));
}

#[when("the user unpins the Modify additional command area")]
#[when("the user clicks its pin control")]
#[when("the user unpins the additional area")]
fn click_pin(world: &mut BddWorld) {
    drive::click_pin(world);
}

/// The strip has the pin first, and the title of the panel behind it.
#[when("the user clicks the remaining Modify title strip")]
fn click_strip(world: &mut BddWorld) {
    let strip = eventually("title strip", || {
        let view = RibbonView::read(world)?;
        let strip = view.below(Some("Modify"), "title strip").cloned();
        strip.ok_or_else(|| "expected the title strip of Modify".to_owned())
    });
    let [x, y, width, height] = strip.bounds.expect("a strip with an area");
    let title = [x + width * 3 / 4, y + height / 2];
    world.click_at(title).expect("click the title of the strip");
}

#[when("the user clicks an empty area of the viewport")]
fn click_free_space(world: &mut BddWorld) {
    drive::click_free_space(world);
}

#[when("the user docks the ribbon on the left")]
#[when("the user docks the floating ribbon at the left")]
fn dock_left(world: &mut BddWorld) {
    drive::set_dock(world, Dock::Left);
}

#[when("the user docks the ribbon at the top")]
fn dock_top(world: &mut BddWorld) {
    drive::set_dock(world, Dock::Top);
}

#[when("the user undocks the ribbon")]
fn undock(world: &mut BddWorld) {
    drive::set_dock(world, Dock::Floating);
}

#[when("the user clicks the ribbon display control")]
#[when("the user clicks the ribbon display control again")]
#[when("the user activates the ribbon display control")]
#[when("the user activates the ribbon display control once")]
#[when("the user activates the ribbon display control again")]
fn click_display_control(world: &mut BddWorld) {
    change_layout(world);
    click(world, "button", "Ribbon Display");
}

#[when("the user returns the ribbon to its expanded display")]
fn show_full_ribbon(world: &mut BddWorld) {
    drive::set_display(world, Display::Full);
}

#[when("the user opens the ribbon display policy menu")]
#[when("the user opens the ribbon display menu")]
#[when("the user opens the ribbon display menu again")]
#[when("the user opens the ribbon display-mode menu")]
#[when("the user opens the ribbon display control menu")]
fn open_display_menu(world: &mut BddWorld) {
    click(world, "button", "Ribbon Display Options");
}
