// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for all 20 Drawing BDD suites (`oblikovati-api` + AccessKit + native input).

use crate::a11y::A11yNode;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

pub const WIDGET_WAIT_TIMEOUT: Duration = Duration::from_secs(3);

pub fn wait_for_widget(world: &BddWorld, query: &str) -> A11yNode {
    wait_for(WIDGET_WAIT_TIMEOUT, || world.find_widget(query).ok()).unwrap_or_else(|| {
        panic!(
            "accessible widget {query:?} did not appear within {WIDGET_WAIT_TIMEOUT:?} (nodes: {})",
            super::canvas_coords::visible_widget_summary(world)
        )
    })
}

pub fn find_bounds(nodes: &[A11yNode], pred: impl Fn(&A11yNode) -> bool) -> Option<[i16; 4]> {
    nodes.iter().find(|n| pred(n)).and_then(|n| n.bounds)
}
