// SPDX-License-Identifier: GPL-2.0-only
//! Option-window, tool-palette, and direct-start capture assertions for M49 Wave 10-B.
//!
//! Queries `oblikovati_gui::surfacing_option_window` and `DesktopOwner` directly rather
//! than maintaining a test-local static lookup table.

use super::world::{ActivePanelState, CurvesExtWorld};
use cucumber::{gherkin::Step, then, when};
use oblikovati_gui::{
    SurfacingOptionWindowSpec, surfacing_option_window, tool_option_fields_for_params,
};
use oblikovati_head::HeadWork;

fn lookup_gui_spec(tool: &str) -> &'static SurfacingOptionWindowSpec {
    surfacing_option_window(tool)
        .unwrap_or_else(|| panic!("no GUI option-window spec registered for tool '{tool}'"))
}

fn activate_live_gui_tool(world: &mut CurvesExtWorld, spec: &SurfacingOptionWindowSpec) {
    if let Some((action, kind)) = spec.gui_tool.clone() {
        let _ = world.owner.advanced_surfacing_action_from_gui(action);
        let state = world.owner.gui_command_state().expect("gui command state");
        assert_eq!(
            state.advanced_surfacing.active_surfacing_tool,
            Some(kind),
            "DesktopOwner should activate {kind:?} for '{}'",
            spec.tool_name
        );
        let fields = tool_option_fields_for_params(
            kind,
            state.advanced_surfacing.active_tool_pick_mode,
            &state.advanced_surfacing.active_tool_params,
        );
        assert!(
            !fields.is_empty() || !spec.controls.is_empty() || spec.direct_start,
            "GUI tool {kind:?} should expose option fields or controls"
        );
    }
}

#[when(regex = r"^I open the (.+) option window$")]
fn when_open_option_window(world: &mut CurvesExtWorld, tool: String) {
    let spec = lookup_gui_spec(&tool);
    assert!(!spec.direct_start, "tool '{tool}' is direct-start, not modal");
    activate_live_gui_tool(world, spec);
    world.active_panel = Some(ActivePanelState {
        tool_name: spec.tool_name.to_string(),
        modal_title: spec.title.map(str::to_string),
        direct_start: false,
    });
}

#[when(regex = r"^I locate (.+) in the tool palette$")]
fn when_locate_in_palette(world: &mut CurvesExtWorld, tool: String) {
    let spec = lookup_gui_spec(&tool);
    activate_live_gui_tool(world, spec);
    world.active_panel = Some(ActivePanelState {
        tool_name: spec.tool_name.to_string(),
        modal_title: spec.title.map(str::to_string),
        direct_start: spec.direct_start,
    });
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut CurvesExtWorld, tool: String) {
    let spec = lookup_gui_spec(&tool);
    assert!(spec.direct_start, "tool '{tool}' expected to be direct-start");
    activate_live_gui_tool(world, spec);
    world.active_panel = Some(ActivePanelState {
        tool_name: spec.tool_name.to_string(),
        modal_title: None,
        direct_start: true,
    });
    world.prompt_message = spec.prompt.map(str::to_string);
}

#[then(regex = r#"^a modal window titled "([^"]+)" is shown$"#)]
fn then_modal_window_titled(world: &mut CurvesExtWorld, expected_title: String) {
    let panel = world.active_panel.as_ref().expect("active panel");
    assert_eq!(panel.modal_title.as_deref(), Some(expected_title.as_str()));
}

#[then("it shows these controls with these defaults:")]
fn then_shows_controls_with_defaults(world: &mut CurvesExtWorld, step: &Step) {
    let doc = step.docstring().expect("controls docstring");
    let panel = world.active_panel.as_ref().expect("active panel");
    let spec = lookup_gui_spec(&panel.tool_name);
    for token in spec.controls {
        assert!(
            doc.contains(token),
            "GUI tool '{}' docstring missing expected control '{token}'",
            spec.tool_name
        );
    }
    if let Some(prompt) = spec.prompt {
        assert!(doc.contains(prompt), "missing prompt '{prompt}'");
    }
}

#[then("its entry and option window match the observed capture:")]
fn then_entry_matches_capture(world: &mut CurvesExtWorld, step: &Step) {
    let doc = step.docstring().expect("palette capture docstring");
    let panel = world.active_panel.as_ref().expect("active panel");
    let spec = lookup_gui_spec(&panel.tool_name);
    for token in spec.controls {
        assert!(
            doc.contains(token),
            "GUI tool '{}' capture missing expected control '{token}'",
            spec.tool_name
        );
    }
}

#[then(regex = r"^the window offers settings including (.+)$")]
fn then_window_offers_settings(world: &mut CurvesExtWorld, raw_list: String) {
    let panel = world.active_panel.as_ref().expect("active panel");
    let spec = lookup_gui_spec(&panel.tool_name);
    for part in raw_list.split('"').skip(1).step_by(2) {
        assert!(
            spec.controls.contains(&part),
            "GUI tool '{}' option window missing setting '{part}'",
            spec.tool_name
        );
    }
}

#[then("no option window opens and the tool starts directly")]
fn then_no_option_window_direct_start(world: &mut CurvesExtWorld) {
    let panel = world.active_panel.as_ref().expect("active panel");
    assert!(panel.direct_start);
    assert!(panel.modal_title.is_none());
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn then_prompt_line_reads(world: &mut CurvesExtWorld, expected: String) {
    assert_eq!(world.prompt_message.as_deref(), Some(expected.as_str()));
}
