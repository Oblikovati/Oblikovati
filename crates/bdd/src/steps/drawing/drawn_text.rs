// SPDX-License-Identifier: GPL-2.0-only
//! Text painted on the drawing sheet (dimension values, live previews), read back as AccessKit
//! labels so steps assert what the sheet shows (#4301).

use crate::{a11y::A11yNode, steps::drawing::state_polling::poll_state, world::BddWorld};

/// Names of every static-text label in `nodes`, in tree order.
pub(crate) fn label_names(nodes: &[A11yNode]) -> Vec<String> {
    nodes
        .iter()
        .filter(|n| n.role == "label")
        .map(|n| n.name.trim().to_owned())
        .collect()
}

fn live_label_names(world: &BddWorld) -> Vec<String> {
    label_names(&world.query_widgets().unwrap_or_default())
}

/// Poll until a label reads exactly `text`; panic with every label seen when it never does.
/// Returns the labels of the final read for follow-up assertions.
pub(crate) fn wait_for_drawn_label(world: &BddWorld, text: &str) -> Vec<String> {
    let labels = poll_state(world, live_label_names, |l| l.iter().any(|n| n == text));
    assert!(
        labels.iter().any(|n| n == text),
        "expected a drawn label reading exactly {text:?}, got labels {labels:?}"
    );
    labels
}
