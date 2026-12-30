// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for all 32 Assembly BDD suites (`oblikovati-api` + AccessKit + native input).

use crate::a11y::A11yNode;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

/// The application takes about one typed character in a frame, and a software display shows ten
/// frames in one second: a long name needs more than three seconds.
pub const WIDGET_WAIT_TIMEOUT: Duration = Duration::from_secs(10);

pub fn wait_for_widget(world: &BddWorld, query: &str) -> A11yNode {
    wait_for(WIDGET_WAIT_TIMEOUT, || world.find_widget(query).ok()).unwrap_or_else(|| {
        panic!(
            "accessible widget {query:?} did not appear within {WIDGET_WAIT_TIMEOUT:?} (nodes: {})",
            crate::steps::drawing::canvas_coords::visible_widget_summary(world)
        )
    })
}

/// Open the menu of a row of the Model Browser. The tab of a document can have the same name.
pub fn right_click_browser_row(world: &mut BddWorld, name: &str) {
    let row = || {
        let nodes = world.query_widgets().ok()?;
        let mut rows = nodes.iter().filter(|node| node.role == "tree item");
        rows.find(|node| node.name == name)?.center()
    };
    let center = wait_for(WIDGET_WAIT_TIMEOUT, row)
        .unwrap_or_else(|| panic!("browser row {name:?}: expected on the screen, found none"));
    world
        .right_click_at(center)
        .unwrap_or_else(|e| panic!("right-click browser row {name:?}: {e}"));
}

pub fn assert_widget_absent(world: &BddWorld, query: &str) {
    let absent = || world.find_widget(query).is_err().then_some(());
    wait_for(WIDGET_WAIT_TIMEOUT, absent)
        .unwrap_or_else(|| panic!("expected accessible widget {query:?} to be absent"));
}

/// Clicks the last (top-most, latest drawn) widget whose name equals `query`, or
/// failing that contains it, case-insensitively. Modal buttons such as `OK` are
/// drawn after the dialog beneath them, so the last match is the modal's own.
pub fn click_last_widget(world: &mut BddWorld, query: &str) {
    let _ = wait_for_widget(world, query);
    let nodes = world.query_widgets().expect("query accessible widgets");
    let target =
        last_widget_named(&nodes, query).unwrap_or_else(|| panic!("widget {query:?} not found"));
    let pt = target
        .center()
        .unwrap_or_else(|| panic!("widget {query:?} has no bounds"));
    world
        .click_at(pt)
        .unwrap_or_else(|e| panic!("click widget {query:?}: {e}"));
}

pub fn last_widget_named<'a>(nodes: &'a [A11yNode], query: &str) -> Option<&'a A11yNode> {
    let needle = query.trim().to_ascii_lowercase();
    let exact = nodes
        .iter()
        .rev()
        .find(|n| n.name.trim().to_ascii_lowercase() == needle);
    exact.or_else(|| {
        nodes
            .iter()
            .rev()
            .find(|n| n.name.to_ascii_lowercase().contains(&needle))
    })
}

/// Start the application with pinned files on its command line. A project is not a document, thus
/// `documents.open` cannot open it.
pub fn launch_with_files(world: &mut BddWorld, files: &[&str]) {
    let stage = |file: &&str| {
        let staged = world.copy_pinned_fixture(file);
        staged.unwrap_or_else(|e| panic!("stage fixture {file}: {e}"))
    };
    let staged: Vec<_> = files.iter().map(stage).collect();
    world
        .launch_app(&staged)
        .unwrap_or_else(|e| panic!("launch live window with {files:?}: {e}"));
}

#[cfg(test)]
mod tests {
    use super::last_widget_named;
    use crate::A11yNode;

    fn node(name: &str, x: i16) -> A11yNode {
        A11yNode {
            name: name.into(),
            role: "button".into(),
            bounds: Some([x, 0, 10, 10]),
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        }
    }

    #[test]
    fn last_widget_named_prefers_the_latest_exact_match_then_a_substring() {
        let nodes = vec![
            node("OK", 1),
            node("Cancel", 2),
            node(" ok ", 3),
            node("OK All", 4),
        ];
        assert_eq!(
            last_widget_named(&nodes, "OK").map(|n| n.bounds),
            Some(Some([3, 0, 10, 10]))
        );
        assert_eq!(
            last_widget_named(&nodes, "all").map(|n| n.name.as_str()),
            Some("OK All")
        );
        assert!(last_widget_named(&nodes, "Help").is_none());
    }
}
