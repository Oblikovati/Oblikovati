// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for option windows, direct-start tools, and prompt assertions
//! in M49 Wave 10-A (#4248, #4260, #4261).

use super::options_data::{ToolOptionModal, direct_start_prompt};
use super::world::NavPickWorld;
use cucumber::{gherkin::Step, then, when};
use oblikovati_model::surfacing::studio::CameraBookmark;

#[when(regex = r"^I open the (.+) option window$")]
fn when_open_option_window(world: &mut NavPickWorld, name: String) {
    let modal = ToolOptionModal::open_by_name(&name)
        .unwrap_or_else(|| panic!("unknown option window '{name}'"));
    if let Some(prompt) = modal.prompt {
        world.prompt_line = prompt.to_string();
    }
    world.active_modal = Some(modal);
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut NavPickWorld, tool_name: String) {
    let prompt = direct_start_prompt(&tool_name)
        .unwrap_or_else(|| panic!("unknown direct-start tool '{tool_name}'"));
    world.active_modal = None;
    world.active_tool = Some(tool_name.clone());
    world.prompt_line = prompt.to_string();
    if tool_name == "New Camera" {
        let cam = CameraBookmark::with_projection(
            "Camera#2",
            world.camera.eye,
            world.camera.target,
            world.camera.up,
            world.camera.fov.to_degrees(),
            world.camera.projection,
        )
        .expect("valid camera bookmark");
        world.bookmarks.save(cam.clone()).expect("save camera");
        world.created_cameras.push(cam);
    }
}

#[when("I locate Calibrate 1:1 in the tool palette")]
fn when_locate_calibrate_palette(world: &mut NavPickWorld) {
    let modal = ToolOptionModal::open_by_name("Calibrate 1:1").expect("calibrate modal");
    if let Some(prompt) = modal.prompt {
        world.prompt_line = prompt.to_string();
    }
    world.active_modal = Some(modal);
}

#[then(regex = r#"^a modal window titled "([^"]+)" is shown$"#)]
fn then_modal_window_shown(world: &mut NavPickWorld, title: String) {
    let modal = world
        .active_modal
        .as_ref()
        .expect("expected modal window to be open");
    assert_eq!(modal.title, title);
}

#[then("it shows these controls with these defaults:")]
fn then_modal_shows_controls(world: &mut NavPickWorld, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let modal = world
        .active_modal
        .as_ref()
        .expect("expected modal window to be open");
    modal.verify_docstring(doc);
}

#[then("its entry and option window match the observed capture:")]
fn then_entry_matches_observed_capture(world: &mut NavPickWorld, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let modal = world
        .active_modal
        .as_ref()
        .expect("expected palette entry modal to be open");
    modal.verify_docstring(doc);
}

#[then("no option window opens and the tool starts directly")]
fn then_no_option_window_starts_directly(world: &mut NavPickWorld) {
    assert!(
        world.active_modal.is_none(),
        "expected no option window, found {:?}",
        world.active_modal
    );
    assert!(
        world.active_tool.is_some(),
        "expected tool to start directly"
    );
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn then_prompt_line_reads(world: &mut NavPickWorld, expected: String) {
    assert_eq!(world.prompt_line, expected);
}

#[then(regex = r#"^the prompt reads "([^"]+)"$"#)]
fn then_prompt_reads(world: &mut NavPickWorld, expected: String) {
    assert_eq!(world.prompt_line, expected);
}

#[then(regex = r"^the prompt says (.+)$")]
fn then_prompt_says(world: &mut NavPickWorld, expected_phrase: String) {
    let prompt_lower = world.prompt_line.to_lowercase();
    match expected_phrase.as_str() {
        "no scale set" => assert!(prompt_lower.contains("no") && prompt_lower.contains("scale")),
        "not available in orthographic window" => {
            assert!(prompt_lower.contains("orthographic"));
        }
        "nothing to frame and the camera is unchanged" => {
            assert!(prompt_lower.contains("nothing to frame"));
            assert_eq!(world.camera.eye, world.view.original_eye);
            assert_eq!(world.camera.target, world.view.original_target);
        }
        "orthographic only" => {
            assert!(prompt_lower.contains("orthographic"));
        }
        other => panic!("unexpected prompt phrase: {other}"),
    }
}

#[then(
    regex = r#"^the window offers settings including "Box-select with click-drag", "Selecting with click-release", "Filter unpickable layers", "Filter Off", "Filter Enabled", "Toggle", "Add", "Unpick"$"#
)]
fn then_pick_object_window_offers_settings(world: &mut NavPickWorld) {
    let modal = world
        .active_modal
        .as_ref()
        .expect("Pick Object Options modal open");
    assert_eq!(modal.title, "Pick Object Options");
    for setting in [
        "Box-select with click-drag",
        "Selecting with click-release",
        "Filter unpickable layers",
        "Filter Off",
        "Filter Enabled",
        "Toggle",
        "Add",
        "Unpick",
    ] {
        assert!(
            modal.expected_fragments.contains(&setting),
            "missing Pick Object setting {setting}"
        );
    }
}

#[then("Go is disabled")]
fn then_go_is_disabled(world: &mut NavPickWorld) {
    assert!(!world.go_enabled, "expected Go button to be disabled");
}
