// SPDX-License-Identifier: GPL-2.0-only
//! The windows for appearances, and the commands that open and close them.

use super::{form::part_of, pictures};
use crate::{
    a11y::A11yNode,
    steps::shell::{
        browser_tree::docking::right_target,
        live_controls::{await_control, click, click_node, eventually, nodes},
        shared::ensure_live_part,
    },
    world::BddWorld,
};

pub(super) const BROWSER: &str = "Appearance Browser";
pub(super) const EDITOR: &str = "Appearance Editor";
/// The pointer can hold an edge some points beside it.
const EDGE: i16 = 4;
pub(crate) const MATERIAL_EDITOR: &str = "Material Editor";
pub(super) const TEXTURE: &str = "Texture Editor";
pub(crate) const CHOOSER: &str = "Select Image File";
pub(super) const QUESTION: &str = "Save Edits";
pub(super) const KINDS: [&str; 14] = [
    "Generic",
    "Ceramic",
    "Concrete",
    "Glazing",
    "Masonry",
    "Metallic Paint",
    "Metal",
    "Mirror",
    "Plastic",
    "Solid Glass",
    "Stone",
    "Wall Paint",
    "Water",
    "Wood",
];

/// The kind in the text of a step; the text can have it in lower case.
pub(super) fn kind_in(text: &str) -> Option<&'static str> {
    let text = text.to_lowercase();
    let mut kinds = KINDS.into_iter();
    kinds.find(|kind| text.contains(&kind.to_lowercase()))
}

pub(super) fn window(world: &BddWorld, title: &str) -> Option<A11yNode> {
    let nodes = nodes(world);
    let is_it = |node: &&A11yNode| node.role == "dialog" && node.name.starts_with(title);
    nodes.iter().rfind(is_it).cloned()
}

pub(super) fn await_window(world: &BddWorld, title: &str) -> A11yNode {
    eventually("open window", || {
        window(world, title).ok_or_else(|| format!("window {title:?}: expected it open"))
    })
}

pub(super) fn await_closed(world: &BddWorld, title: &str) {
    eventually("closed window", || match window(world, title) {
        Some(node) => Err(format!("window {:?}: expected it closed", node.name)),
        None => Ok(()),
    });
}

/// The close button is a sign in the title bar without a name, thus the corner gives its place.
pub(super) fn close(world: &mut BddWorld, title: &str) {
    let [x, y, width, _] = await_window(world, title).bounds.expect("a window area");
    world
        .click_at([x + width - 14, y + 11])
        .expect("press the close button");
}

/// The left edge of the form near its lower end: it has no control.
pub(super) fn blank_place(world: &BddWorld, title: &str) -> [i16; 2] {
    let [x, y, _, height] = await_window(world, title).bounds.expect("a window area");
    [x + 12, y + height - 70]
}

/// A control of one window.
pub(super) fn control(world: &BddWorld, title: &str, role: &str, name: &str) -> A11yNode {
    eventually("control of a window", || {
        let part = part_of(&nodes(world), title);
        let is_it = |node: &&A11yNode| node.role.contains(role) && node.name == name;
        let found = part.iter().find(is_it).cloned();
        found.ok_or_else(|| format!("{title}: expected {role} {name:?}"))
    })
}

pub(super) fn press(world: &mut BddWorld, title: &str, name: &str) {
    super::lists::dismiss(world);
    let node = eventually("button with an area", || {
        let node = control(world, title, "button", name);
        let is_drawn = node.bounds.is_some();
        is_drawn
            .then_some(node)
            .ok_or_else(|| format!("{name}: expected it drawn"))
    });
    click_node(world, &node);
}

pub(crate) fn open_browser(world: &mut BddWorld) {
    ensure_live_part(world);
    if window(world, BROWSER).is_none() {
        click(world, "button", BROWSER);
    }
    await_window(world, BROWSER);
}

/// Drag the browser by its title to the right side of the workspace.
///
/// # Example
/// `appearance::dock_browser(world)`
pub(crate) fn dock_browser(world: &mut BddWorld) {
    let [x, y, width, _] = await_window(world, BROWSER).bounds.expect("a window area");
    let to = right_target(world);
    let moved = world.drag_between([x + width / 2, y + 10], to, 24);
    moved.expect("drag the title of the browser");
    eventually("docked browser", || {
        let [left, _, full, _] = world.window_bounds()?;
        let place = await_window(world, BROWSER).bounds;
        let [x, _, width, _] = place.ok_or("expected an area")?;
        let gap = left + full - x - width;
        let message = || format!("expected it at the right side, got {place:?}");
        (gap.abs() <= 2 * EDGE).then_some(()).ok_or_else(message)
    });
}

/// The controls of the browser, which can be docked.
///
/// # Example
/// `appearance::browser_controls(world)`
pub(crate) fn browser_controls(world: &BddWorld) -> Vec<A11yNode> {
    part_of(&nodes(world), BROWSER)
}

/// Drag the edge of the browser that is beside the view until the browser has this width.
///
/// # Example
/// `appearance::narrow_browser(world, 250)`
pub(crate) fn narrow_browser(world: &mut BddWorld, wanted: i16) {
    let [x, y, width, height] = await_window(world, BROWSER).bounds.expect("a window area");
    let [left, _, full, _] = world.window_bounds().expect("main window");
    let is_at_right = x + width / 2 > left + full / 2;
    let (edge, end) = if is_at_right {
        (x, x + width - wanted)
    } else {
        (x + width - 1, x + wanted - 1)
    };
    let level = y + height / 2;
    let moved = world.drag_between([edge, level], [end, level], 8);
    moved.expect("drag the edge of the browser");
    eventually("narrow browser", || {
        let [_, _, now, _] = await_window(world, BROWSER)
            .bounds
            .ok_or("expected an area")?;
        let message = || format!("expected at most {wanted} points, got {now}");
        (now <= wanted + EDGE).then_some(()).ok_or_else(message)
    });
}

/// Create an appearance from the browser; its editor opens.
pub(super) fn create(world: &mut BddWorld, kind: &str) {
    open_browser(world);
    press(world, BROWSER, "Create Appearance");
    choose_new(world, kind);
}

pub(super) fn create_from_editor(world: &mut BddWorld, row: &str) {
    pictures::remember(world);
    press(world, EDITOR, "Create or Duplicate Appearance");
    if row.starts_with("Duplicate") {
        return click(world, "list item", row);
    }
    choose_new(world, row);
}

fn choose_new(world: &mut BddWorld, kind: &str) {
    let row = match kind {
        "Generic" => "New Generic Appearance",
        other => other,
    };
    click(world, "list item", row);
    let title = format!("{EDITOR}: Default {kind}");
    await_window(world, &title);
    world.shell.appearance.section = None;
    world.shell.appearance.edited = Some(format!("Default {kind}"));
}

pub(super) fn active_editor(world: &BddWorld) -> &'static str {
    if window(world, MATERIAL_EDITOR).is_some() {
        MATERIAL_EDITOR
    } else {
        EDITOR
    }
}

pub(super) fn answer_is_enabled(world: &BddWorld, enabled: bool) {
    let editor = active_editor(world);
    eventually("OK and Apply", || {
        for name in ["OK", "Apply"] {
            let node = control(world, editor, "button", name);
            if node.enabled != enabled {
                return Err(format!("{name}: expected enabled = {enabled}"));
            }
        }
        Ok(())
    });
}

/// The name in the title bar of the editor.
pub(super) fn edited_name(world: &BddWorld) -> String {
    let editor = active_editor(world);
    let title = await_window(world, editor).name;
    let name = title.split_once(": ").map(|(_, name)| name.to_owned());
    name.unwrap_or_else(|| panic!("title {title:?}: expected \"{editor}: name\""))
}

/// The row of the browser that the user sees.
pub(super) fn browser_row(world: &BddWorld, name: &str) -> A11yNode {
    await_control(world, "dialog", BROWSER);
    control(world, BROWSER, "list item", name)
}
