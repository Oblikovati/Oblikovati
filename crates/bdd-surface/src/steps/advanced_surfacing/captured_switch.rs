// SPDX-License-Identifier: GPL-2.0-only
//! A captured sentence about controls that wait for a switch, such as "Flip and Offset. All of these
//! are greyed until Clip is turned on." (#4405).

use super::{captured_panel::state, shared::click_ui_widget};
use crate::{a11y::A11yNode, steps::shell::live_controls::nodes, wait::wait_for, world::BddWorld};
use std::time::Duration;

const FRAMES: Duration = Duration::from_secs(3);
const INSIDE: &str = " is exposed inside the ";
const WINDOW: &str = " Control window";
const WAITS: &str = ". All of these are greyed until ";
const TURNED_ON: &str = " is turned on";

/// The facts of the sentence.
#[derive(Debug, PartialEq)]
pub(super) struct SwitchedControls {
    /// The title of the window with the controls.
    window: String,
    switch: String,
    /// The controls that the user cannot change until the switch is on.
    waiting: Vec<String>,
}

/// Read the sentence; `None` for a text of another form.
pub(super) fn read_switched(text: &str) -> Option<SwitchedControls> {
    let (names, end) = text.trim().trim_end_matches('.').split_once(WAITS)?;
    let switch = end.strip_suffix(TURNED_ON)?;
    let (head, names) = names.split_once(": ")?;
    let (_, window) = head.split_once(INSIDE)?;
    let (window, _) = window.split_once(WINDOW)?;
    let names = names.replace(" and ", ", ");
    let names = names
        .split(", ")
        .map(|name| name.trim_end_matches(" toggle"));
    let (own, waiting): (Vec<&str>, Vec<&str>) = names.partition(|name| *name == switch);
    let is_complete = own.len() == 1 && !waiting.is_empty();
    is_complete.then(|| SwitchedControls {
        window: window.into(),
        switch: switch.into(),
        waiting: waiting.into_iter().map(str::to_owned).collect(),
    })
}

impl SwitchedControls {
    /// The window has the controls, they wait for the switch, and the switch enables them.
    pub(super) fn assert_live(&self, world: &mut BddWorld) {
        self.await_state(world, false);
        click_ui_widget(world, &self.switch);
        self.await_state(world, true);
    }

    fn await_state(&self, world: &BddWorld, is_on: bool) {
        let is_same = || self.differences(&nodes(world), is_on).is_empty();
        let reached = wait_for(FRAMES, || is_same().then_some(()));
        let last = self.differences(&nodes(world), is_on);
        assert!(
            reached.is_some(),
            "with {:?} = {is_on}: {last:?}",
            self.switch
        );
    }

    fn differences(&self, shown: &[A11yNode], is_on: bool) -> Vec<String> {
        let mut wrong = Vec::new();
        // The button of the ribbon has the same name as the window.
        let is_window = |node: &A11yNode| node.role != "button" && node.name == self.window;
        if !shown.iter().any(is_window) {
            wrong.push(format!("no window {:?}", self.window));
        }
        let switch = control(shown, &self.switch);
        if switch.is_none_or(|node| !node.enabled || node.checked != is_on) {
            wrong.push(format!("{:?}: expected on = {is_on}", self.switch));
        }
        let other = |name: &&String| control(shown, name).is_none_or(|node| node.enabled != is_on);
        let others = self.waiting.iter().filter(other);
        wrong.extend(others.map(|name| format!("{name:?}: expected enabled = {is_on}")));
        wrong
    }
}

/// The control `name`; its caption is a label.
fn control<'a>(shown: &'a [A11yNode], name: &str) -> Option<&'a A11yNode> {
    let mut controls = shown.iter().filter(|node| node.role != "label");
    controls.find(|node| node.name.trim_end_matches(':') == name)
}

/// The switch `name` is absent or has the other state. Its number can have the same name.
///
/// # Example
/// `let wrong = switch_difference(&nodes(world), "Short Edges", true);`
pub(super) fn switch_difference(shown: &[A11yNode], name: &str, is_on: bool) -> Option<String> {
    let is_switch = |node: &&A11yNode| node.role != "text";
    let switches: Vec<A11yNode> = shown.iter().filter(is_switch).cloned().collect();
    state(&switches, name, is_on, "on", |node| node.checked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const TEXT: &str = "Clipping is exposed inside the Section Control window (see it): Clip toggle, Flip and Offset. All of these are greyed until Clip is turned on.";

    #[test]
    fn the_sentence_gives_the_window_and_the_waiting_controls() {
        let expected = SwitchedControls {
            window: "Section".into(),
            switch: "Clip".into(),
            waiting: ["Flip", "Offset"].map(str::to_owned).into(),
        };
        assert_eq!(read_switched(TEXT), Some(expected));
        assert_eq!(read_switched("Clip toggle, Flip and Offset."), None);
        let absent = TEXT.replace("Clip toggle, ", "");
        assert_eq!(
            read_switched(&absent),
            None,
            "the switch is not in the list"
        );
    }

    #[test]
    fn a_control_with_the_wrong_state_is_a_difference() {
        let node = |name: &str, enabled: bool, checked: bool| -> A11yNode {
            let role = if name == "Section" {
                "panel"
            } else {
                "check box"
            };
            let node =
                json!({ "name": name, "role": role, "enabled": enabled, "checked": checked });
            serde_json::from_value(node).unwrap()
        };
        let text = read_switched(TEXT).unwrap();
        let shown = [
            node("Section", true, false),
            node("Clip", true, false),
            node("Flip", false, false),
            node("Offset", true, false),
        ];
        assert_eq!(text.differences(&shown, false).len(), 1);
        assert_eq!(text.differences(&shown[1..], true).len(), 3);
    }

    #[test]
    fn a_number_with_the_name_of_its_switch_is_no_switch() {
        let node = |role: &str, checked: bool, value: &str| -> A11yNode {
            let node = json!({ "name": "Short", "role": role, "checked": checked, "value": value });
            serde_json::from_value(node).unwrap()
        };
        let shown = [node("check box", true, ""), node("text", false, "0.1 mm")];
        assert_eq!(switch_difference(&shown, "Short", true), None);
        assert!(switch_difference(&shown, "Short", false).is_some());
        assert!(switch_difference(&shown[1..], "Short", true).is_some());
    }
}
