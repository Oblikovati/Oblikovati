// SPDX-License-Identifier: GPL-2.0-only
//! Browser rows of work planes as the plane of a new sketch (#4432).
use crate::{GuiBrowserChoice, GuiCommandState, GuiShellAction};

/// Change the press on a plane row into the start of a sketch there, and tell if there was one.
/// Example: `plane_rows::take(state, &mut actions)`.
pub(super) fn take(state: &GuiCommandState, actions: &mut [GuiShellAction]) -> bool {
    let mut actions = actions.iter_mut();
    let found = actions.find_map(|action| Some((datum_plane(state, action)?, action)));
    let Some((plane, action)) = found else {
        return false;
    };
    *action = GuiShellAction::StartSketchOnDatum(plane);
    true
}

fn datum_plane(state: &GuiCommandState, action: &GuiShellAction) -> Option<String> {
    match action {
        GuiShellAction::BrowserChoice {
            choice: GuiBrowserChoice::UcsItem { feature, item },
            ..
        } => {
            let item = item.reference().strip_prefix("origin/")?;
            let is_plane = item.starts_with("plane/");
            is_plane.then(|| format!("ucs/{}/{item}", feature.0))
        }
        GuiShellAction::SelectBrowserFeature { feature, .. } => {
            let mut features = state.browser.as_ref()?.features.iter();
            let row = features.find(|row| row.id == *feature)?;
            let is_plane = row.kind.starts_with("Work Plane");
            is_plane.then(|| format!("plane/{}", feature.0))
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "plane_rows_tests.rs"]
mod tests;
