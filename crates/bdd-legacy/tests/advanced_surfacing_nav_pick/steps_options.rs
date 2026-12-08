// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for option windows, direct-start tools, and prompt assertions
//! in M49 Wave 10-A (#4248, #4260, #4261).
//!
//! Queries `oblikovati_gui::surfacing_option_window` directly rather than test-local lookup tables.

use super::world::NavPickWorld;
use cucumber::{gherkin::Step, then, when};
use oblikovati_gui::{SurfacingOptionWindowSpec, surfacing_option_window};
use oblikovati_model::surfacing::studio::CameraBookmark;

fn verify_spec_docstring(spec: &SurfacingOptionWindowSpec, doc: &str) {
    assert!(
        !spec.buttons.is_empty(),
        "GUI Properties panel '{}' must declare footer buttons",
        spec.tool_name
    );
    assert!(
        !doc.contains("Create History"),
        "unified Properties panel docstring for '{}' must not expose Create History",
        spec.tool_name
    );
    assert!(
        !doc.contains("Use Demo Defaults"),
        "unified Properties panel docstring for '{}' must not expose Use Demo Defaults",
        spec.tool_name
    );
    for fragment in spec.controls {
        if *fragment == "Reset, Cancel, Go"
            || fragment.starts_with("Buttons: Reset, Cancel, Go")
            || fragment.starts_with("Buttons: Reset, Update, Undo All, Next")
        {
            assert!(
                doc.contains("Actions: OK, Apply and create new, Cancel, Reset")
                    || doc.contains(fragment),
                "GUI Properties panel '{}' expected unified Actions footer or {:?}, got:\n{}",
                spec.title.unwrap_or(spec.tool_name),
                fragment,
                doc
            );
            continue;
        }
        for part in fragment.split(';') {
            let clause = part.trim();
            if clause.is_empty() || clause.contains("Create History") {
                continue;
            }
            assert!(
                doc.contains(clause),
                "GUI Properties panel '{}' expected docstring to contain {:?}, got:\n{}",
                spec.title.unwrap_or(spec.tool_name),
                clause,
                doc
            );
        }
    }
}

#[when(regex = r"^I start (.+?)( from the ribbon)?$")]
fn when_start_tool(world: &mut NavPickWorld, name: String, from_ribbon: String) {
    let spec = surfacing_option_window(&name)
        .unwrap_or_else(|| panic!("unknown GUI Properties panel '{name}'"));
    if from_ribbon.is_empty() {
        assert!(
            !spec.direct_start,
            "GUI tool '{name}' is direct-start, not a Properties panel"
        );
    }
    if let Some(prompt) = spec.prompt {
        world.prompt_line = prompt.to_string();
    }
    world.active_modal = Some(spec);
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut NavPickWorld, tool_name: String) {
    let spec = surfacing_option_window(&tool_name)
        .unwrap_or_else(|| panic!("unknown GUI direct-start tool '{tool_name}'"));
    assert!(
        spec.direct_start,
        "GUI tool '{tool_name}' expected to be direct-start"
    );
    let prompt = spec
        .prompt
        .unwrap_or_else(|| panic!("GUI direct-start tool '{tool_name}' missing prompt"));
    world.active_modal = None;
    world.active_tool = Some(tool_name.clone());
    world.prompt_line = prompt.to_string();
    if tool_name == "New Camera" {
        let cam_state = world.owner.studio_camera().camera;
        let cam = CameraBookmark::with_projection(
            "Camera#2",
            cam_state.eye,
            cam_state.target,
            cam_state.up,
            cam_state.fov.to_degrees(),
            cam_state.projection,
        )
        .expect("valid camera bookmark");
        world
            .owner
            .studio_shell_mut()
            .bookmarks
            .save(cam.clone())
            .expect("save camera");
        world.created_cameras.push(cam);
    }
}

#[then(regex = r#"^the dockable Properties panel for "([^"]+)" is shown$"#)]
fn then_modal_window_shown(world: &mut NavPickWorld, title: String) {
    let spec = world
        .active_modal
        .expect("expected GUI Properties panel to be open");
    assert_eq!(spec.title, Some(title.as_str()));
}

#[then("it shows these controls with these defaults:")]
fn then_modal_shows_controls(world: &mut NavPickWorld, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let spec = world
        .active_modal
        .expect("expected GUI Properties panel to be open");
    verify_spec_docstring(spec, doc);
}

#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_entry_matches_observed_capture(world: &mut NavPickWorld, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let spec = world
        .active_modal
        .expect("expected GUI ribbon Properties panel to be open");
    verify_spec_docstring(spec, doc);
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
            let cam = world.owner.studio_camera().camera;
            assert_eq!(cam.eye, world.original_camera.eye);
            assert_eq!(cam.target, world.original_camera.target);
        }
        "orthographic only" => {
            assert!(prompt_lower.contains("orthographic"));
        }
        other => panic!("unexpected prompt phrase: {other}"),
    }
}

#[then(
    regex = r#"^the dockable Properties panel offers settings including "Box-select with click-drag", "Selecting with click-release", "Filter unpickable layers", "Filter Off", "Filter Enabled", "Toggle", "Add", "Unpick"$"#
)]
fn then_pick_object_window_offers_settings(world: &mut NavPickWorld) {
    let spec = world
        .active_modal
        .expect("Pick Object Options GUI modal open");
    assert_eq!(spec.title, Some("Pick Object Options"));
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
            spec.controls.contains(&setting),
            "missing Pick Object setting {setting}"
        );
    }
}

#[then("Go is disabled")]
fn then_go_is_disabled(world: &mut NavPickWorld) {
    assert!(!world.go_enabled, "expected Go button to be disabled");
}
