// SPDX-License-Identifier: GPL-2.0-only
//! Domain-specific black-box wire and AccessKit verification helpers for `steps/shell/` (#4429).

use crate::world::BddWorld;

/// Assert the wire selection count equals `expected`.
pub fn selection_count(world: &BddWorld, expected: i64) {
    crate::steps::shell::live_controls::eventually("model.selection count", || {
        let sel = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .model()
            .selection()
            .map_err(|e| format!("model.selection: {e:?}"))?;
        if sel.count == expected {
            Ok(())
        } else {
            Err(format!(
                "model.selection: expected {expected} selected item(s), got {sel:?}"
            ))
        }
    });
}
