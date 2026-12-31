// SPDX-License-Identifier: GPL-2.0-only
//! What a user does in the window of a tool, and what the window then shows. A step that keeps the
//! result itself, for example in a parameter, proves nothing (review of #4453).

use super::{
    audit::collections::body_box,
    edit_panel::set_open_choice,
    geometry_probe::Point3,
    shared::{click_ui_widget, send_key, start_named_tool},
};
use crate::{
    a11y::A11yNode,
    steps::{drawing::panel_fields::enter_text, expect},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const SETTLE: Duration = Duration::from_secs(3);

/// Start `tool` and wait for its window.
///
/// # Example
/// `open_tool(world, "Error Log");`
pub(crate) fn open_tool(world: &mut BddWorld, tool: &str) {
    start_named_tool(world, tool);
    expect::panel_open(world, &[tool], true);
}

/// Replace the text of `field` with `value`, and leave the window open. The Enter key would accept
/// the panel of a tool.
///
/// # Example
/// `fill_field(world, "Radius", "5 mm");`
pub(crate) fn fill_field(world: &mut BddWorld, field: &str, value: &str) {
    // A double click selects one word, and the rest of a value such as "0.2 cm" would stay.
    enter_text(world, field, value);
}

/// As `fill_field`, and press the Enter key, because some windows use a value only then.
///
/// # Example
/// `enter(world, "Start Frame", "10");`
pub(crate) fn enter(world: &mut BddWorld, field: &str, value: &str) {
    fill_field(world, field, value);
    send_key(world, "Return");
}

/// Open `tool`, enter the `values` of its fields, and accept it.
///
/// # Example
/// `fill_tool(world, "Playback Options", &[("Start Frame", "10")]);`
pub(crate) fn fill_tool(world: &mut BddWorld, tool: &str, values: &[(&str, &str)]) {
    open_tool(world, tool);
    for (field, value) in values {
        fill_field(world, field, value);
    }
    click_ui_widget(world, "OK");
}

/// Click the check box `option` if it has the other state.
///
/// # Example
/// `set_checked(world, "Hulls", true);`
pub(crate) fn set_checked(world: &mut BddWorld, option: &str, is_on: bool) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let found = nodes.iter().find(|node| node.name == option);
    let found = found.unwrap_or_else(|| panic!("expected the check box {option:?}"));
    if found.checked != is_on {
        click_ui_widget(world, option);
    }
    expect::widget_checked(world, &[option], is_on);
}

/// Open `tool`, choose `option` in its list `field`, and accept it.
///
/// # Example
/// `choose_in_tool(world, "Menu Set", "Menus", "Short");`
pub(crate) fn choose_in_tool(world: &mut BddWorld, tool: &str, field: &str, option: &str) {
    open_tool(world, tool);
    set_open_choice(world, field, option);
    click_ui_widget(world, "OK");
}

/// One window has all of `words` in its title.
///
/// # Example
/// `window_opens(world, &["Help", "Round"]);`
pub(crate) fn window_opens(world: &BddWorld, words: &[&str]) {
    let mut titles = Vec::new();
    let found = wait_for(SETTLE, || {
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        titles = titles_of(&nodes);
        let has_all = |title: &String| words.iter().all(|word| title.contains(word));
        titles.iter().any(has_all).then_some(())
    });
    assert!(
        found.is_some(),
        "expected a window with {words:?} in its title, got {titles:?}"
    );
}

fn titles_of(nodes: &[A11yNode]) -> Vec<String> {
    let windows = nodes.iter().filter(|node| node.role == "dialog");
    windows.map(|node| node.name.clone()).collect()
}

/// The animation editor lists each of `shown`, and none of `absent`.
///
/// # Example
/// `assert_channels(world, &["Rotate X"], &["Translate X"]);`
pub(crate) fn assert_channels(world: &mut BddWorld, shown: &[&str], absent: &[&str]) {
    open_tool(world, "Animation Editor");
    expect::text_shown(world, shown);
    if !absent.is_empty() {
        expect::text_absent(world, absent);
    }
}

/// The animation runs from `start` to `end` only, and it moves.
///
/// # Example
/// `assert_playback_range(world, 10.0, 20.0);`
pub(crate) fn assert_playback_range(world: &mut BddWorld, start: f64, end: f64) {
    click_ui_widget(world, "Play");
    let mut frames = Vec::new();
    for _ in 0..20 {
        frames.push(expect::number_in_field(world, "Current Frame"));
        std::thread::sleep(Duration::from_millis(50));
    }
    let inside = frames.iter().all(|frame| (start..=end).contains(frame));
    let moved = frames.iter().any(|frame| *frame != frames[0]);
    assert!(
        inside && moved,
        "expected frames that change from {start} to {end}, got {frames:?}"
    );
}

/// The centre in cm of the feature `name` when the animation is at `frame`.
///
/// # Example
/// `let start = centre_at_frame(world, "MotionObj", 1);`
pub(crate) fn centre_at_frame(world: &mut BddWorld, name: &str, frame: i32) -> Point3 {
    enter(world, "Current Frame", &frame.to_string());
    let [low, high] = body_box(world, name);
    std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0)
}
