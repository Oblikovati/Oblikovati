// SPDX-License-Identifier: GPL-2.0-only
//! The property panel of a part feature, used as a user does it: with the mouse and the keyboard
//! (#4432).

use crate::a11y::A11yNode;
use crate::steps::part::panel_scroll::reveal;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

/// The calculation of a preview can delay a frame of the window.
pub const CONTROL_TIME: Duration = Duration::from_secs(10);

/// Click a control of the open panel. The ribbon can have a button with the same name.
///
/// # Example
/// `panel::press(world, "Both", "radio button")`
pub fn press(world: &mut BddWorld, name: &str, role: &str) {
    reveal(world, name);
    let at = settled_place(world, name, role);
    world.click_at(at).expect("click the control");
}

/// The middle of a control that does not move: a list that opens can change its place.
pub fn settled_place(world: &BddWorld, name: &str, role: &str) -> [i16; 2] {
    let mut last = None;
    let place = wait_for(CONTROL_TIME, || {
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        let found = nodes.iter().rfind(|n| n.role == role && n.name == name);
        let now = found.and_then(A11yNode::center);
        (std::mem::replace(&mut last, now) == now).then_some(now)?
    });
    place.unwrap_or_else(|| panic!("press {name:?}: expected a {role} on the screen"))
}
