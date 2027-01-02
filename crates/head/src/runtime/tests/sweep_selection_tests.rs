// SPDX-License-Identifier: GPL-2.0-only
//! "Optimize for Single Selection" of Sweep decides if a picked profile activates Path (#4430).

use super::part_panel_picks_tests::{change, click_at, frame, runtime_over_box};
use oblikovati_command_core::PanelValue;

/// The field that takes the next click after the user picked the profile.
fn active_after_profile(optimize: bool) -> Option<String> {
    let mut rt = runtime_over_box();
    rt.start_command("Create.Sweep").expect("the Sweep panel");
    frame(&mut rt);
    change(
        &mut rt,
        "optimize_single_selection",
        PanelValue::Toggle(optimize),
    );
    click_at(&mut rt, [0.5, 0.5]);
    let tool = rt.workspace().repl().active_tool().expect("the panel");
    let picked = tool.commit_values().get("profile").cloned();
    let Some(PanelValue::Selection(items)) = picked else {
        panic!("a selection of profiles, got {picked:?}");
    };
    assert_eq!(items.len(), 1, "{items:?}");
    let active = rt.shell().property_panel().active_selector();
    active.map(str::to_owned)
}

#[test]
fn a_picked_profile_activates_the_path_only_with_the_option_on() {
    let _lease = crate::test_context::acquire();
    assert_eq!(active_after_profile(true).as_deref(), Some("path"));
    assert_eq!(active_after_profile(false).as_deref(), Some("profile"));
}
