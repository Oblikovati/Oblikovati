// SPDX-License-Identifier: GPL-2.0-only
//! Text painted on the drawing sheet (dimension values, live previews), read back as AccessKit
//! labels so steps assert what the sheet shows (#4301).

use crate::{a11y::A11yNode, steps::drawing::state_polling::poll_state, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::drawing::drawn_text::{
    has_parenthesized_stacked_labels, has_stacked_labels, label_names,
};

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

/// The middle of the first drawn label whose text `is_wanted`, in pixels of the window.
pub(crate) fn wait_for_label_middle(
    world: &BddWorld,
    desc: &str,
    is_wanted: impl Fn(&str) -> bool,
) -> [i16; 2] {
    let read = |world: &BddWorld| world.query_widgets().unwrap_or_default();
    let middle_of = |nodes: &[A11yNode]| {
        let mut labels = nodes.iter().filter(|node| node.role == "label");
        let label = labels.find(|node| is_wanted(node.name.trim()))?;
        let [x, y, width, height] = label.bounds?;
        Some([x + width / 2, y + height / 2])
    };
    let nodes = poll_state(world, read, |nodes| middle_of(nodes).is_some());
    let labels = label_names(&nodes);
    middle_of(&nodes).unwrap_or_else(|| panic!("expected {desc}, got labels {labels:?}"))
}

fn wait_for_label_predicate(
    world: &BddWorld,
    kind: &str,
    desc: &str,
    pred: impl Fn(&[A11yNode]) -> bool,
) -> Vec<String> {
    let nodes = poll_state(
        world,
        |w| w.query_widgets().unwrap_or_default(),
        |n| pred(n),
    );
    let labels = label_names(&nodes);
    assert!(
        pred(&nodes),
        "expected {kind} drawn labels ({desc}), got labels {labels:?}"
    );
    labels
}

/// Poll until two vertically stacked drawn labels match `upper` (above) and `lower` (below).
/// Returns the labels of the final read for follow-up assertions.
pub(crate) fn wait_for_stacked_labels(
    world: &BddWorld,
    desc: &str,
    upper: impl Fn(&str) -> bool,
    lower: impl Fn(&str) -> bool,
) -> Vec<String> {
    wait_for_label_predicate(world, "stacked", desc, |n| {
        has_stacked_labels(n, &upper, &lower)
    })
}

/// Poll until stacked `upper`/`lower` labels appear enclosed in rendered `"("` and `")"` labels.
pub(crate) fn wait_for_parenthesized_stacked_labels(
    world: &BddWorld,
    desc: &str,
    upper: impl Fn(&str) -> bool,
    lower: impl Fn(&str) -> bool,
) -> Vec<String> {
    wait_for_label_predicate(world, "parenthesized stacked", desc, |n| {
        has_parenthesized_stacked_labels(n, &upper, &lower)
    })
}
