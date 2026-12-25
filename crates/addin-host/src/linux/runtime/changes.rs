// SPDX-License-Identifier: GPL-2.0-only
//! The add-ins that a completed control started or stopped (#4440).

use oblikovati_api::wire::{AddInInfo, AddInsChangedEvent, EVENT_ADD_INS_CHANGED};

/// The differences of two catalogs. A control that failed changes nothing, thus it has no event.
pub(super) fn changes(before: &[AddInInfo], after: &[AddInInfo]) -> Vec<AddInsChangedEvent> {
    let stopped = before.iter().filter(|entry| is_new(entry, after));
    let started = after.iter().filter(|entry| is_new(entry, before));
    let stopped = stopped.map(|entry| event(&entry.id, false));
    stopped
        .chain(started.map(|entry| event(&entry.id, true)))
        .collect()
}

/// True when `entry` is active and the other catalog does not show it as active.
fn is_new(entry: &AddInInfo, other: &[AddInInfo]) -> bool {
    let same = |it: &AddInInfo| it.activated && it.id == entry.id;
    entry.activated && !other.iter().any(same)
}

fn event(id: &str, activated: bool) -> AddInsChangedEvent {
    AddInsChangedEvent {
        type_: EVENT_ADD_INS_CHANGED.into(),
        id: id.into(),
        activated,
    }
}

#[cfg(test)]
mod tests;
