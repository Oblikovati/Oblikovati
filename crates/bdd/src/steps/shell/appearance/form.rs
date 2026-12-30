// SPDX-License-Identifier: GPL-2.0-only
//! Find and use the controls of the editors. A field has the name of its section and its caption.

use super::windows::{self, EDITOR, TEXTURE};
use crate::{
    a11y::A11yNode,
    steps::shell::live_controls::{click_node, eventually, nodes},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

/// More turns of the wheel than the longest form needs.
const TURNS: usize = 25;
pub(super) const REST: Duration = Duration::from_millis(60);

/// The controls of a window: they follow the window in the tree until the next window.
pub(super) fn part_of(nodes: &[A11yNode], window: &str) -> Vec<A11yNode> {
    let is_window = |node: &A11yNode| node.role == "dialog";
    let start = nodes
        .iter()
        .rposition(|node| is_window(node) && node.name.starts_with(window));
    let inside = start.map_or(&[][..], |start| &nodes[start + 1..]);
    let inside = inside.iter().take_while(|node| !is_window(node));
    inside.cloned().collect()
}

fn sections(part: &[A11yNode]) -> Vec<String> {
    let titles = part.iter().filter(|node| node.role == "tree item");
    titles.map(|node| node.name.clone()).collect()
}

/// The title of a section has the same name as a field in some editors.
fn title_in(part: &[A11yNode], label: &str) -> Option<A11yNode> {
    let is_it = |node: &&A11yNode| node.name == label && node.role == "tree item";
    part.iter().find(is_it).cloned()
}

fn find_in(part: &[A11yNode], first: Option<&str>, label: &str) -> Option<A11yNode> {
    let titles = first.map(str::to_owned).into_iter().chain(sections(part));
    let mut own = titles.map(|title| format!("{title} {label}"));
    let own = own.find_map(|name| part.iter().find(|node| node.name == name));
    // A caption has the plain name too, but the user cannot use it.
    let is_plain =
        |node: &&A11yNode| node.name == label && !["label", "tree item"].contains(&&*node.role);
    own.or_else(|| part.iter().find(is_plain)).cloned()
}

/// The field that the user means: the section in hand is first, and the front window is first.
pub(super) fn find(world: &BddWorld, label: &str) -> Result<A11yNode, String> {
    let nodes = nodes(world);
    let section = world.shell.appearance.section.as_deref();
    let parts = [TEXTURE, EDITOR].map(|window| part_of(&nodes, window));
    let field = parts.iter().find_map(|part| find_in(part, section, label));
    let found = field.or_else(|| parts.iter().find_map(|part| title_in(part, label)));
    found.ok_or_else(|| {
        let shown: Vec<_> = parts.iter().flatten().map(|node| &node.name).collect();
        format!("field {label:?}: expected it in an editor, got {shown:?}")
    })
}

pub(super) fn field(world: &BddWorld, label: &str) -> A11yNode {
    eventually("field of an editor", || find(world, label))
}

/// Turn the wheel over the empty edge of the form until the field is on the screen.
pub(super) fn show(world: &mut BddWorld, label: &str) -> A11yNode {
    super::lists::dismiss(world);
    for notches in [1, -1] {
        for _ in 0..TURNS {
            if let Some(node) = at_rest(world, label) {
                return node;
            }
            let window = window_of(world, label);
            let [x, y] = windows::blank_place(world, window);
            world.scroll_at(x, y, notches).expect("scroll the form");
        }
    }
    panic!("field {label:?}: expected it on the screen after {TURNS} turns of the wheel")
}

/// The field when it is on the screen. A new window or a turn of the wheel can still move it,
/// thus a click needs two equal places one after the other. The two waits are separate: a field
/// that comes on the screen late must not get one more turn of the wheel.
fn at_rest(world: &BddWorld, label: &str) -> Option<A11yNode> {
    let shown = || Some(field(world, label)).filter(|node| node.bounds.is_some());
    let mut before = wait_for(REST * 3, shown)?.bounds;
    wait_for(REST * 10, || {
        let node = field(world, label);
        let is_still = node.bounds.is_some() && before == node.bounds;
        before = node.bounds;
        is_still.then_some(node)
    })
}

fn window_of(world: &BddWorld, label: &str) -> &'static str {
    let section = world.shell.appearance.section.as_deref();
    let part = part_of(&nodes(world), TEXTURE);
    if find_in(&part, section, label).is_some() {
        TEXTURE
    } else {
        EDITOR
    }
}

pub(super) fn press(world: &mut BddWorld, label: &str) {
    let node = show(world, label);
    click_node(world, &node);
}

/// Type a value as a user does: the click selects the old text, and Enter accepts the new one.
pub(super) fn type_value(world: &mut BddWorld, label: &str, text: &str) {
    press(world, label);
    eventually("field in use", || {
        let is_ready = find(world, label)?.focused;
        let message = || format!("{label}: expected the keyboard in the field");
        is_ready.then_some(()).ok_or_else(message)
    });
    world.type_text(text).expect("type a value");
    world.tap_key("Enter").expect("accept a value");
}

/// Open a section; it becomes the section in hand.
pub(super) fn expand(world: &mut BddWorld, title: &str) {
    if header(world, title).value != "Expanded" {
        let node = show_header(world, title);
        click_node(world, &node);
    }
    eventually("open section", || {
        let state = header(world, title).value;
        let message = format!("section {title:?}: expected Expanded, got {state:?}");
        (state == "Expanded").then_some(()).ok_or(message)
    });
    world.shell.appearance.section = Some(title.to_owned());
}

/// The header of a section in the front window that has it.
pub(super) fn header(world: &BddWorld, title: &str) -> A11yNode {
    eventually("section of an editor", || {
        let nodes = nodes(world);
        let parts = [TEXTURE, EDITOR].map(|window| part_of(&nodes, window));
        let is_it = |node: &&A11yNode| node.role == "tree item" && node.name == title;
        let found = parts.iter().flatten().find(is_it).cloned();
        found.ok_or_else(|| format!("section {title:?}: expected it in an editor"))
    })
}

fn show_header(world: &mut BddWorld, title: &str) -> A11yNode {
    let node = header(world, title);
    if node.bounds.is_some() {
        super::lists::dismiss(world);
        return node;
    }
    show(world, title);
    header(world, title)
}

/// The check box of a section or of a field.
pub(super) fn switch(world: &BddWorld, title: &str) -> Result<A11yNode, String> {
    let nodes = nodes(world);
    let parts = [TEXTURE, EDITOR].map(|window| part_of(&nodes, window));
    let mut all = parts.iter().flatten().filter(|n| n.role == "check box");
    let is_it = |node: &&A11yNode| node.name == title || node.name.ends_with(&format!(" {title}"));
    let found = all.find(is_it).cloned();
    found.ok_or_else(|| format!("check box {title:?}: expected it in an editor"))
}

pub(super) fn set_switch(world: &mut BddWorld, title: &str, on: bool) {
    let node = eventually("check box", || switch(world, title));
    if node.checked != on {
        let node = if node.bounds.is_none() {
            show(world, title);
            switch(world, title).expect("the check box after the wheel")
        } else {
            node
        };
        click_node(world, &node);
    }
    world.shell.appearance.section = Some(title.to_owned());
}
