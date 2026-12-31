// SPDX-License-Identifier: GPL-2.0-only
//! The arrow keys move the pick of a tool for CVs to the next CV (#4405).

use super::cv_net::is_cv;
use crate::runtime::DesktopRuntime;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};
use oblikovati_workspace::DocumentFiles;

/// The direction of the net and the way along it: left and right go along U.
fn step_of(event: &ViewportEvent) -> Option<(usize, bool)> {
    let ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        pressed: true,
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    let is_free = !(modifiers.control || modifiers.shift || modifiers.super_key);
    arrow_step(*key).filter(|_| is_free)
}

fn arrow_step(key: ViewportPhysicalKey) -> Option<(usize, bool)> {
    Some(match key {
        ViewportPhysicalKey::RightArrow => (0, true),
        ViewportPhysicalKey::LeftArrow => (0, false),
        ViewportPhysicalKey::UpArrow => (1, true),
        ViewportPhysicalKey::DownArrow => (1, false),
        _ => return None,
    })
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// True when the key moved the pick, thus it does not turn the view.
    pub(super) fn try_step_picks(&mut self, event: &ViewportEvent) -> bool {
        let Some((axis, forward)) = step_of(event).filter(|_| self.shows_hulls()) else {
            return false;
        };
        let frame = &self.frame;
        let gui_has_keys = frame.want_text_input || frame.popup_open || frame.browser_has_arrows;
        let has_cv = self.selected_model_items().iter().any(|item| is_cv(item));
        if gui_has_keys || !has_cv {
            return false;
        }
        if let Err(reason) = self.step_picks(axis, forward) {
            self.status_message = reason;
        }
        true
    }

    /// At an end of the net the pick stays. A step along a direction with one CV does the same.
    fn step_picks(&mut self, axis: usize, forward: bool) -> Result<(), String> {
        let nets = self.cv_nets()?;
        let stepped = |item: &String| {
            let mut found = nets.iter().filter_map(|net| {
                let cell = net.cell_of(item)?;
                Some(net.item(net.step(cell, axis, forward)?))
            });
            found.next().unwrap_or_else(|| item.clone())
        };
        let items = self.selected_model_items().iter().map(stepped).collect();
        self.show_picked(items);
        Ok(())
    }
}
