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

fn label_rects(nodes: &[A11yNode]) -> Vec<(&str, i16, i16)> {
    nodes
        .iter()
        .filter(|n| n.role == "label")
        .filter_map(|n| n.bounds.map(|[x, y, _, _]| (n.name.trim(), x, y)))
        .collect()
}

fn find_stacked_pair(
    labels: &[(&str, i16, i16)],
    upper: &impl Fn(&str) -> bool,
    lower: &impl Fn(&str) -> bool,
) -> Option<(i16, i16, i16)> {
    labels.iter().find_map(|&(u_name, ux, uy)| {
        if !upper(u_name) {
            return None;
        }
        labels
            .iter()
            .find(|&&(l_name, lx, ly)| lower(l_name) && (ux - lx).abs() <= 4 && ly > uy)
            .map(|&(_, _, ly)| (ux, uy, ly))
    })
}

/// True when `nodes` contains two vertically stacked static-text labels matching `upper` and `lower`.
pub(crate) fn has_stacked_labels(
    nodes: &[A11yNode],
    upper: impl Fn(&str) -> bool,
    lower: impl Fn(&str) -> bool,
) -> bool {
    find_stacked_pair(&label_rects(nodes), &upper, &lower).is_some()
}

/// True when a stacked `(upper, lower)` pair is enclosed by rendered `"("` and `")"` labels.
pub(crate) fn has_parenthesized_stacked_labels(
    nodes: &[A11yNode],
    upper: impl Fn(&str) -> bool,
    lower: impl Fn(&str) -> bool,
) -> bool {
    let labels = label_rects(nodes);
    let Some((ux, uy, ly)) = find_stacked_pair(&labels, &upper, &lower) else {
        return false;
    };
    let in_band = |y: i16| y >= uy - 8 && y <= ly + 8;
    let has_open = labels
        .iter()
        .any(|&(n, x, y)| n == "(" && x < ux && ux - x <= 24 && in_band(y));
    let has_close = labels
        .iter()
        .any(|&(n, x, y)| n == ")" && x > ux && in_band(y));
    has_open && has_close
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
