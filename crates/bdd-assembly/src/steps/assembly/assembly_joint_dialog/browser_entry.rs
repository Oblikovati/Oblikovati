// SPDX-License-Identifier: GPL-2.0-only
//! The row of a joint in the Model Browser: its name, its gap, its limit mark, and whether it is
//! muted (#4378).

use crate::a11y::{A11yNode, find_widget_by_name};

const JOINT_NAMES: [&str; 7] = [
    "Capture Cylindrical",
    "Rigid",
    "Rotational",
    "Slider",
    "Cylindrical",
    "Planar",
    "Ball",
];
const LIMIT_MARK: &str = "(+/-)";
const WINDOWS: [&str; 2] = ["Place Joint", "Edit Joint"];

/// What a step text tells about the row.
#[derive(Debug, PartialEq)]
pub(super) struct WantedEntry {
    /// The start of the name; a joint without a name in the text has the one of the last joint.
    pub(super) name: String,
    gap: Option<&'static str>,
    has_limits: bool,
    /// A suppressed joint has a muted row.
    is_muted: Option<bool>,
    closes_windows: bool,
}

impl WantedEntry {
    /// Example: `WantedEntry::of("the browser entry displays a 5 mm gap", "Rigid:1")`.
    pub(super) fn of(text: &str, last_joint: &str) -> Self {
        let name = JOINT_NAMES.into_iter().find(|name| text.contains(name));
        Self {
            name: name.unwrap_or(last_joint).to_owned(),
            gap: shown_gap(text),
            has_limits: text.contains("limit marker"),
            is_muted: muted_state(text),
            closes_windows: text.contains("closes"),
        }
    }

    /// The first thing that is different from the text of the step.
    pub(super) fn check(&self, nodes: &[A11yNode]) -> Result<(), String> {
        let is_open = |name: &&str| find_widget_by_name(nodes, name).is_some();
        if let Some(open) = WINDOWS
            .iter()
            .find(|name| self.closes_windows && is_open(name))
        {
            return Err(format!("expected {open} to be closed"));
        }
        let of_joint =
            |node: &&A11yNode| node.role == "tree item" && node.name.trim().starts_with(&self.name);
        let rows: Vec<&A11yNode> = nodes.iter().filter(of_joint).collect();
        if rows.iter().any(|row| self.is_shown_by(row)) {
            return Ok(());
        }
        let found: Vec<_> = rows
            .iter()
            .map(|row| (&row.name, &row.value, row.enabled))
            .collect();
        Err(format!("browser row: expected {self:?}, got {found:?}"))
    }

    fn is_shown_by(&self, row: &A11yNode) -> bool {
        let has_gap = self.gap.is_none_or(|gap| row.value.starts_with(gap));
        let has_limits = !self.has_limits || row.value.contains(LIMIT_MARK);
        let has_state = self.is_muted.is_none_or(|muted| row.enabled != muted);
        has_gap && has_limits && has_state
    }
}

/// The row starts its value with the gap; a joint without a gap has none there.
fn shown_gap(text: &str) -> Option<&'static str> {
    if text.contains("minus 5 mm") {
        return Some("-5.000 mm");
    }
    text.contains("5 mm").then_some("5.000 mm")
}

/// A suppressed joint keeps its row, thus "no longer shows" is a muted row.
fn muted_state(text: &str) -> Option<bool> {
    let any = |phrases: &[&str]| phrases.iter().any(|phrase| text.contains(phrase));
    if any(&["no longer muted", "again shows", "unsuppressed"]) {
        return Some(false);
    }
    any(&["muted", "no longer shows"]).then_some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(value: &str, enabled: bool) -> A11yNode {
        A11yNode {
            name: "Rigid:1".into(),
            role: "tree item".into(),
            bounds: Some([0, 0, 10, 10]),
            enabled,
            checked: false,
            focused: false,
            value: value.into(),
            modal: false,
        }
    }

    #[test]
    fn the_text_gives_the_gap_and_the_state_of_the_row() {
        let text =
            "the original occurrence again shows the Rigid joint entry with a minus 5 mm gap";
        let wanted = WantedEntry::of(text, "Ball:1");
        assert_eq!(wanted.name, "Rigid");
        assert_eq!(wanted.check(&[row("-5.000 mm", true)]), Ok(()));
        assert!(wanted.check(&[row("-5.000 mm", false)]).is_err());
        assert!(wanted.check(&[row("5.000 mm", true)]).is_err());
        let wanted = WantedEntry::of("the joint browser entry displays a limit marker", "Rigid:1");
        assert_eq!(wanted.check(&[row("5.000 mm (+/-)", true)]), Ok(()));
        assert!(wanted.check(&[row("5.000 mm", true)]).is_err());
    }

    #[test]
    fn an_open_window_is_not_a_closed_one() {
        let text = "the dialog closes and the browser entry identifies a Slider joint";
        let mut window = row("", true);
        (window.name, window.role) = ("Edit Joint".into(), "dialog".into());
        let mut slider = row("", true);
        slider.name = "Slider:1".into();
        let wanted = WantedEntry::of(text, "Rigid:1");
        assert_eq!(wanted.check(&[slider.clone()]), Ok(()));
        let refused = wanted.check(&[window, slider]).unwrap_err();
        assert!(refused.contains("Edit Joint"), "{refused}");
    }
}
