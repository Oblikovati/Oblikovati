// SPDX-License-Identifier: GPL-2.0-only
//! Text painted on the drawing sheet (dimension values, live previews), read back as AccessKit
//! labels so steps assert what the sheet shows (#4301).

use crate::a11y::A11yNode;

/// Names of every static-text label in `nodes`, in tree order.
pub fn label_names(nodes: &[A11yNode]) -> Vec<String> {
    nodes
        .iter()
        .filter(|n| n.role == "label")
        .map(|n| n.name.trim().to_owned())
        .collect()
}

pub fn label_rects(nodes: &[A11yNode]) -> Vec<(&str, i16, i16)> {
    nodes
        .iter()
        .filter(|n| n.role == "label")
        .filter_map(|n| n.bounds.map(|[x, y, _, _]| (n.name.trim(), x, y)))
        .collect()
}

pub fn find_stacked_pair(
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
pub fn has_stacked_labels(
    nodes: &[A11yNode],
    upper: impl Fn(&str) -> bool,
    lower: impl Fn(&str) -> bool,
) -> bool {
    find_stacked_pair(&label_rects(nodes), &upper, &lower).is_some()
}

/// True when a stacked `(upper, lower)` pair is enclosed by rendered `"("` and `")"` labels.
pub fn has_parenthesized_stacked_labels(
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
