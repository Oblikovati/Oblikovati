// SPDX-License-Identifier: GPL-2.0-only
//! Drawing sheet screen-rectangle resolution and polled canvas-click helpers (#4301).

use crate::a11y::A11yNode;
use crate::world::BddWorld;

/// Retry `action` up to `max_attempts` times until `is_ready` returns true.
pub fn retry_with_state<T>(
    state: &mut T,
    max_attempts: usize,
    mut action: impl FnMut(&mut T),
    mut is_ready: impl FnMut(&T) -> bool,
) -> bool {
    for _ in 0..max_attempts {
        action(state);
        if is_ready(state) {
            return true;
        }
    }
    false
}

/// Format up to 25 `role:name` summaries of accessible widgets for diagnostics.
pub fn format_widget_summary(nodes: &[A11yNode]) -> String {
    nodes
        .iter()
        .take(25)
        .map(|n| format!("{}:{}", n.role, n.name))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Return up to 25 `role:name` summaries of currently visible accessible widgets for diagnostics.
pub fn visible_widget_summary(world: &BddWorld) -> String {
    match world.query_widgets() {
        Ok(nodes) => format_widget_summary(&nodes),
        Err(err) => format!("<query_widgets error: {err}>"),
    }
}
