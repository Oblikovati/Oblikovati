// SPDX-License-Identifier: GPL-2.0-only
//! Width decisions follow Go head/ui/ribbon_collapse.go; commands keep authored order.

/// Keep leading panels expanded; example: `expanded_panel_count(&[100.,200.], 10.,50.,160.)`.
pub(crate) fn expanded_panel_count(
    widths: &[f32],
    separator: f32,
    collapsed: f32,
    available: f32,
) -> usize {
    expanded_panel_count_reserving(widths, separator, collapsed, available, None)
}

pub(crate) fn expanded_panel_count_reserving(
    widths: &[f32],
    separator: f32,
    collapsed: f32,
    available: f32,
    required: Option<usize>,
) -> usize {
    (1..=widths.len())
        .rev()
        .find(|expanded| {
            let reserved = required
                .filter(|index| *index >= *expanded)
                .and_then(|index| widths.get(index))
                .map_or(0., |width| width - collapsed);
            ribbon_row_width(widths, *expanded, separator, collapsed) + reserved <= available
        })
        .unwrap_or(0)
}

pub(crate) fn expanded_panel_count_with_collapsed(
    widths: &[f32],
    collapsed: &[f32],
    separator: f32,
    available: f32,
) -> usize {
    let gaps = separator * widths.len().saturating_sub(1) as f32;
    (1..=widths.len())
        .rev()
        .find(|&expanded| row_width_with_collapsed(widths, collapsed, expanded) + gaps <= available)
        .unwrap_or(0)
}

/// More free room than this must show the commands of one more panel (#4429).
pub(crate) const FREE_ROOM: f32 = 120.;

/// Show panels behind the first button that fit in the room at the end of the row. A wide panel in
/// the middle made buttons of all panels behind it, and the end of the row stayed empty (#4429).
/// `sizes` has the full and the button width of each panel.
///
/// Example: `fill_free_room(&mut [true, false, false], &[(90., 60.), (500., 60.), (200., 60.)], 8., 480., 120.)`
/// shows the last panel.
pub(crate) fn fill_free_room(
    shown: &mut [bool],
    sizes: &[(f32, f32)],
    separator: f32,
    available: f32,
    allowed: f32,
) {
    let mut free = available - mixed_row_width(shown, sizes, separator);
    for (shown, (full, button)) in shown.iter_mut().zip(sizes) {
        let more = full - button;
        if !*shown && free > allowed && more <= free {
            *shown = true;
            free -= more;
        }
    }
}

/// The width of a row in which each panel shows its commands or is a button.
fn mixed_row_width(shown: &[bool], sizes: &[(f32, f32)], separator: f32) -> f32 {
    let width = |(shown, size): (&bool, &(f32, f32))| if *shown { size.0 } else { size.1 };
    let panels: f32 = shown.iter().zip(sizes).map(width).sum();
    panels + separator * sizes.len().saturating_sub(1) as f32
}

fn row_width_with_collapsed(widths: &[f32], collapsed: &[f32], expanded: usize) -> f32 {
    widths
        .iter()
        .enumerate()
        .map(|(i, &w)| {
            if i < expanded {
                w
            } else {
                collapsed.get(i).copied().unwrap_or(0.)
            }
        })
        .sum()
}

fn ribbon_row_width(widths: &[f32], expanded: usize, separator: f32, collapsed: f32) -> f32 {
    let panels: f32 = widths
        .iter()
        .enumerate()
        .map(|(index, width)| if index < expanded { *width } else { collapsed })
        .sum();
    panels + separator * widths.len().saturating_sub(1) as f32
}

#[cfg(test)]
#[path = "ribbon_fit/tests.rs"]
mod tests;
