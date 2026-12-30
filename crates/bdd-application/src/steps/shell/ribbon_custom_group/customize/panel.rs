// SPDX-License-Identifier: GPL-2.0-only
//! The "User Commands" panel that the applied rows make in the ribbon.

use super::{drive, view::CustomizeView};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::live_controls::{control, eventually},
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, then};

const PANEL: &str = "User Commands panel";

pub(super) fn expect_panel(world: &BddWorld, shown: bool) {
    eventually("User Commands panel", || {
        let nodes = world.query_widgets()?;
        let found = nodes
            .iter()
            .any(|node| node.name == PANEL && node.bounds.is_some());
        let right = (found == shown).then_some(());
        right.ok_or_else(|| format!("{PANEL:?}: expected shown = {shown}, got {found}"))
    });
}

#[then(regex = r#"^[Aa] User Commands panel is visible on Tools$"#)]
#[then(regex = r#"^the "?User Commands"? panel (?:appears|remains visible|is visible)(?: .*)?$"#)]
#[then("the Tools ribbon displays a User Commands panel")]
fn panel_shown(world: &mut BddWorld, step: &Step) {
    if step.value.contains("Tools") {
        expect_front(world, "Tools");
    }
    expect_panel(world, true);
    if step.value.contains("without") || step.value.contains("no visible label") {
        expect_command(world, false, false);
    }
}

#[then(
    regex = r#"^the "?User Commands"? panel is (?:no longer visible|not yet visible|removed).*$"#
)]
#[then(regex = r"^[Nn]o (?:User Commands|custom) panel (?:appears|is displayed|is visible).*$")]
fn panel_gone(world: &mut BddWorld) {
    expect_panel(world, false);
}

pub(super) fn expect_front(world: &BddWorld, tab: &str) {
    eventually("ribbon tab", || {
        let front = control(world, "tab", tab)?.checked.then_some(());
        front.ok_or_else(|| format!("tab {tab:?}: expected it in front"))
    });
}

/// The button of the custom command stands above the title of its panel.
fn custom_command(world: &BddWorld, name: &str) -> Result<A11yNode, String> {
    let nodes = world.query_widgets()?;
    let title = nodes.iter().position(|node| node.name == PANEL);
    let title = title.ok_or_else(|| format!("{PANEL:?}: expected it in the ribbon"))?;
    let button = nodes[..title]
        .iter()
        .rfind(|node| node.name == name && node.role == "button");
    button
        .cloned()
        .ok_or_else(|| format!("{name:?}: expected it in the {PANEL}"))
}

/// A large command is higher than it is for one row; text beside a small icon makes it wide.
fn expect_command(world: &BddWorld, large: bool, text: bool) {
    eventually("custom command", || {
        let node = custom_command(world, "2D Sketches")?;
        let [_, _, width, height] = node.bounds.ok_or("expected the command on the screen")?;
        let shown = (height > 40, large || width > 2 * height);
        let right = (shown == (large, large || text)).then_some(());
        right.ok_or_else(|| format!("large {large}, text {text}: got {width} x {height} pixels"))
    });
}

#[then(
    regex = r#"^the (?:"User Commands" )?panel shows a (?:small|large|larger) command icon .*$"#
)]
fn command_form(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let large = text.contains("a large");
    expect_command(world, large, !text.contains("without"));
}

#[then("the \"User Commands\" panel displays the two small command icons")]
#[then("a vertical divider appears between the icons")]
fn two_icons(world: &mut BddWorld) {
    eventually("custom commands", || {
        let [left, right] = ["2D Sketches", "3D Annotations"].map(|it| custom_command(world, it));
        let [left, right] = [left?, right?].map(|it| it.bounds.unwrap_or_default());
        // The divider takes 8 pixels between two spaces of the layout.
        let gap = right[0] - left[0] - left[2];
        let small = left[2] < 40 && right[2] < 40;
        let good = (small && gap >= 16).then_some(());
        good.ok_or_else(|| format!("expected a divider between {left:?} and {right:?}"))
    });
}

#[then(regex = r#"^the (?:ribbon )?customization dialog closes(?: .*)?$"#)]
#[then("the ribbon customization dialog closes")]
#[then("the dialog closes")]
#[then("the dialog closes and both loops remain visible")]
#[then("the dialog closes and the Tools ribbon remains visible")]
#[then("the dialog closes and the browser contains Loft1 and Solid Bodies(1)")]
#[then("the dialog closes and the full 3D Model ribbon remains visible")]
#[then("the dialog closes and the part is displayed again")]
#[then("the dialog closes and the part remains active")]
#[then("the dialog closes without applying the move")]
#[then("the dialog closes without applying the staged command")]
#[then("the dialog closes without creating a block")]
#[then("the customization is closed")]
fn dialog_closed(world: &mut BddWorld, step: &Step) {
    drive::wait_closed(world);
    let text = &step.value;
    if text.contains("Tools ribbon remains visible") {
        expect_front(world, "Tools");
    }
    if text.contains("the part remains active") {
        expect::active_document(world, "part");
    }
    if text.contains("without appl") || text.contains("without adding") {
        expect_panel(world, false);
    }
}

#[then("the Tools ribbon remains visible")]
#[then("the View ribbon remains visible")]
fn ribbon_remains(world: &mut BddWorld, step: &Step) {
    let tab = if step.value.contains("View") {
        "View"
    } else {
        "Tools"
    };
    expect_front(world, tab);
}

#[then(
    regex = r#"^the (?:[Rr]ibbon )?(?:customization|Customize) dialog opens(?: on .*| with .*)?$"#
)]
fn dialog_opened(world: &mut BddWorld, step: &Step) {
    let pages = ["Keyboard", "Marking Menu", "Ribbon"];
    let named = pages.into_iter().find(|page| {
        step.value.contains(&format!("{page} tab")) || step.value.contains(&format!("\"{page}\""))
    });
    drive::wait_open(world);
    expect_front(world, named.unwrap_or("Ribbon"));
    if step.value.contains("Part Tools") {
        let shown = CustomizeView::read(world).map(|view| view.target);
        assert_eq!(
            shown.as_deref(),
            Ok("Part | Tools"),
            "custom panel of the dialog"
        );
    }
}

#[then(
    "the context menu offers Ribbon Appearance, Show Panels, Customize User Commands, Undock Ribbon, and Docking Positions"
)]
fn panel_menu_rows(world: &mut BddWorld) {
    let rows = [
        "Ribbon Appearance",
        "Show Panels",
        "Customize User Commands",
        "Undock Ribbon",
        "Docking Positions",
    ];
    expect::text_shown(world, &rows);
}
