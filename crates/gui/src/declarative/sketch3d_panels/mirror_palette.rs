// SPDX-License-Identifier: GPL-2.0-only
//! The palette of 3D Sketch -> Mirror (#4430). It stays open after each Apply, thus Done closes it.

use super::selector;
use oblikovati_command_core::{PanelControlSpec, PanelLifecycleActions, SelectorKind};

/// The geometry to mirror and the plane.
pub(super) fn controls() -> Vec<PanelControlSpec> {
    let plane = SelectorKind::WorkPlane;
    vec![
        selector("entities", "Select", SelectorKind::SketchEntity, 1, None),
        selector("plane", "Mirror Plane", plane, 1, Some(1)),
    ]
}

/// Each copy comes with Apply, thus there is no OK and nothing to cancel.
pub(super) fn finish(actions: &mut PanelLifecycleActions) {
    actions.can_ok = false;
    actions.cancel_label = "Done";
}
