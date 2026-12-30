// SPDX-License-Identifier: GPL-2.0-only
//! The Parameters window: its rows, its tools, and the model that follows its values (#4429).

mod creation;
mod editors;
mod files;
mod model;
mod row_edits;
pub(super) mod rows;
mod tools;
mod update;

pub(super) use update::turn_immediate_update;

use crate::steps::shell::live_controls;
use crate::world::BddWorld;

/// Replace the text of a field that has the focus, and leave the field.
fn write_focused(world: &mut BddWorld, text: &str) {
    super::shared::press_live_combo(world, "Control", "a");
    world.tap_key("BackSpace").expect("clear the field");
    if !text.is_empty() {
        super::shared::type_live_text(world, text);
    }
}

fn write_field(world: &mut BddWorld, field: &str, text: &str) {
    let node = live_controls::await_control(world, "text", field);
    live_controls::click_node(world, &node);
    write_focused(world, text);
    live_controls::eventually("text of the field", || {
        let shown = live_controls::control(world, "text", field)?.value;
        let message = || format!("{field}: expected {text:?}, got {shown:?}");
        (shown == text).then_some(()).ok_or_else(message)
    });
}

/// Choose a row of a list; the list shows its choice as its value.
fn choose(world: &mut BddWorld, list: &str, row: &str) {
    let shown = live_controls::await_control(world, "list item", list).value;
    if shown == row {
        return;
    }
    live_controls::click(world, "list item", list);
    live_controls::click_menu_row(world, row);
}
