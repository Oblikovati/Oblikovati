// SPDX-License-Identifier: GPL-2.0-only
//! Open, apply, and close the Customize dialog.

use super::{
    drive::{self, close, open_from, press, show_ribbon_tab, wait_closed, wait_open},
    setup::ensure_open,
    view::{CustomizeView, dialog_button},
};
use crate::{
    a11y::A11yNode,
    steps::shell::{
        live_controls::{click_node, control, eventually},
        shared as ops,
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, when};

#[when(
    regex = r"^the user (?:re)?opens (?:ribbon customization|Ribbon customization|customization|Customize)\b.*$"
)]
fn open(world: &mut BddWorld, step: &Step) {
    if step.value.contains("Tools") || step.value.contains("Options panel") {
        open_from(world, "Tools");
    } else if step.value.contains("panel title context menu") {
        open_from(world, "Sketch");
    } else if step.value.contains("Windows panel context menu") {
        open_from_windows_panel(world);
    } else {
        ensure_open(world);
    }
    if step.value.contains("Marking Menu tab") {
        crate::steps::shell::live_controls::click(world, "tab", "Marking Menu");
    }
}

fn open_from_windows_panel(world: &mut BddWorld) {
    show_ribbon_tab(world, "View");
    drive::open_panel_menu(world, "Windows panel");
    ops::click_control(world, "Customize User Commands");
    wait_open(world);
}

#[when(regex = r#"^the user clicks "Customize" in the Options panel$"#)]
fn open_from_options(world: &mut BddWorld) {
    open_from(world, "Tools");
}

#[when("the user right-clicks a ribbon panel title")]
#[when("the user opens the context menu on the Windows panel title")]
#[when("the user opens the Options panel title context menu")]
#[when("the user opens the Create panel title context menu")]
#[when("the user right-clicks the User Commands panel title")]
fn open_title_menu(world: &mut BddWorld, step: &Step) {
    let named = ["Windows", "Options", "User Commands", "Create"];
    let panel = named.into_iter().find(|name| step.value.contains(name));
    drive::open_panel_menu(world, format!("{} panel", panel.unwrap_or("Sketch")));
}

#[when(regex = r#"^the user (?:chooses|selects) "?Customize User Commands"?$"#)]
fn choose_customize(world: &mut BddWorld) {
    ops::click_control(world, "Customize User Commands");
    wait_open(world);
}

#[when("the user cancels customization")]
#[when("the user cancels customization and reopens it for Part Tools")]
#[when("the user cancels ribbon customization")]
#[when("the user cancels the customization dialog")]
#[when("the user closes customization")]
#[when("the user closes customization and reopens it from Tools in the same session")]
#[when("the user closes customization with \"Cancel\"")]
#[when("the user closes customization without changes")]
#[when("the user closes customization without editing any commands")]
#[when("the user closes customization without making an edit and reopens it from Tools")]
#[when("the user closes customization without making changes")]
#[when("the user closes the customization dialog")]
#[when("the user closes the customization dialog without making changes")]
#[when("the user closes the dialog without changing settings")]
#[when("the user closes the dialog without making changes")]
#[when(regex = r"^the user closes and reopens Ribbon customization$")]
fn close_dialog(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let cancel = text.contains("cancels") || text.contains("\"Cancel\"");
    let can_cancel = dialog_button(world, "Cancel").is_ok_and(|button| button.enabled);
    if cancel && can_cancel {
        press(world, "Cancel");
        wait_closed(world);
    } else {
        close(world);
    }
    if text.contains("reopens") {
        open_from(world, "Tools");
    }
}

#[when("the user confirms the customization")]
fn confirm(world: &mut BddWorld) {
    press(world, "OK");
    wait_closed(world);
}

#[when("the user clicks \"OK\"")]
fn click_ok(world: &mut BddWorld) {
    press(world, "OK");
}

#[when("the user clicks \"Cancel\"")]
fn click_quoted_cancel(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

/// A 3D sketch panel has its own button with this name.
#[when("the user clicks Apply")]
#[when("the user clicks \"Apply\"")]
fn click_apply(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_click_apply_btn(world);
    }
    // The panel of a feature behind the dialog has a button with this name too (#4429).
    if CustomizeView::read(world).is_ok() {
        return press(world, "Apply");
    }
    ops::click_control(world, "Apply");
}

/// "Close" is also a control of the window frame and of a document tab.
#[when("the user clicks Close")]
#[when("the user clicks Close again")]
#[when("the user clicks \"Close\"")]
fn click_close(world: &mut BddWorld) {
    press(world, "Close");
}

/// The first click can close an open list only, thus the dialog can stay open.
#[when("the user clicks Cancel in the customization dialog")]
#[when("the user clicks Cancel without applying the changes")]
fn click_cancel(world: &mut BddWorld) {
    press(world, "Cancel");
    wait_closed(world);
}

/// Dear ImGui draws the close mark in the right corner of the title bar.
#[when("the user clicks the title-bar close control")]
fn click_close_mark(world: &mut BddWorld) {
    let dialog = eventually("Customize dialog", || control(world, "dialog", "Customize"));
    click_node(world, &close_mark(&dialog));
}

fn close_mark(dialog: &A11yNode) -> A11yNode {
    const TITLE_BAR: i16 = 22;
    let [x, y, width, _] = dialog.bounds.expect("a dialog on the screen");
    A11yNode {
        bounds: Some([x + width - TITLE_BAR, y, TITLE_BAR, TITLE_BAR]),
        ..dialog.clone()
    }
}
