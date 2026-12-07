// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel, ribbon, and direct-start capture assertions for M49 Wave 10-B.
//!
//! Queries `oblikovati_gui::surfacing_option_window`, `SURFACING_OPTION_BUTTONS`, and
//! `DesktopOwner` directly rather than maintaining a test-local static lookup table.

use super::steps_curve_edit_a::check_add_points_closed_curve;
use super::world::{ActivePanelState, CurvesExtWorld};
use cucumber::{gherkin::Step, then, when};
use oblikovati_gui::{
    SURFACING_OPTION_BUTTONS, SurfacingOptionWindowSpec, surfacing_option_window,
    tool_option_fields_for_params,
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

fn assert_control_token_matches_unified_doc(
    spec: &SurfacingOptionWindowSpec,
    doc: &str,
    token: &str,
) {
    if token.starts_with("Buttons:") || token.starts_with("Reset, ") {
        if doc.contains("Actions:") {
            assert_eq!(
                SURFACING_OPTION_BUTTONS,
                ["OK", "Apply and create new", "Cancel", "Reset"]
            );
            assert!(
                doc.contains("Actions: OK, Apply and create new, Cancel, Reset"),
                "GUI tool '{}' docstring missing unified Actions line:\n{doc}",
                spec.tool_name
            );
        } else {
            assert!(
                doc.contains(token),
                "GUI tool '{}' docstring missing expected button token '{token}':\n{doc}",
                spec.tool_name
            );
        }
        return;
    }
    if token.contains("Create History") {
        // Unified parametric history is always on; verify remaining non-history fragments match.
        for frag in token.split(';') {
            let trimmed = frag.trim();
            if trimmed.is_empty() || trimmed.contains("Create History") {
                continue;
            }
            assert!(
                doc.contains(trimmed),
                "GUI tool '{}' docstring missing control fragment '{trimmed}':\n{doc}",
                spec.tool_name
            );
        }
        return;
    }
    assert!(
        doc.contains(token),
        "GUI tool '{}' docstring missing expected control '{token}':\n{doc}",
        spec.tool_name
    );
}

#[when(regex = r"^I start (.+)$")]
fn when_start_tool(world: &mut CurvesExtWorld, raw_tool: String) {
    if let Some(ribbon_tool) = raw_tool.strip_suffix(" from the ribbon") {
        let spec = lookup_gui_spec(ribbon_tool);
        activate_live_gui_tool(world, spec);
        world.active_panel = Some(ActivePanelState {
            tool_name: spec.tool_name.to_string(),
            modal_title: spec.title.map(str::to_string),
            direct_start: spec.direct_start,
        });
        return;
    }
    if raw_tool == "Add Points" && !world.curves.is_empty() {
        check_add_points_closed_curve(world);
        return;
    }
    let spec = lookup_gui_spec(&raw_tool);
    assert!(
        !spec.direct_start,
        "tool '{raw_tool}' is direct-start, not Properties panel"
    );
    activate_live_gui_tool(world, spec);
    world.active_panel = Some(ActivePanelState {
        tool_name: spec.tool_name.to_string(),
        modal_title: spec.title.map(str::to_string),
        direct_start: false,
    });
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut CurvesExtWorld, tool: String) {
    let spec = lookup_gui_spec(&tool);
    assert!(
        spec.direct_start,
        "tool '{tool}' expected to be direct-start"
    );
    activate_live_gui_tool(world, spec);
    world.active_panel = Some(ActivePanelState {
        tool_name: spec.tool_name.to_string(),
        modal_title: None,
        direct_start: true,
    });
    world.prompt_message = spec.prompt.map(str::to_string);
}

#[then(regex = r#"^the dockable Properties panel for "([^"]+)" is shown$"#)]
fn then_dockable_properties_panel_titled(world: &mut CurvesExtWorld, expected_title: String) {
    let panel = world.active_panel.as_ref().expect("active panel");
    assert_eq!(panel.modal_title.as_deref(), Some(expected_title.as_str()));
}

#[then("it shows these controls with these defaults:")]
fn then_shows_controls_with_defaults(world: &mut CurvesExtWorld, step: &Step) {
    let doc = step.docstring().expect("controls docstring");
    let panel = world.active_panel.as_ref().expect("active panel");
    let spec = lookup_gui_spec(&panel.tool_name);
    for token in spec.controls {
        assert_control_token_matches_unified_doc(spec, doc, token);
    }
    if let Some(prompt) = spec.prompt {
        assert!(doc.contains(prompt), "missing prompt '{prompt}'");
    }
}

#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_entry_matches_capture(world: &mut CurvesExtWorld, step: &Step) {
    let doc = step.docstring().expect("ribbon capture docstring");
    let panel = world.active_panel.as_ref().expect("active panel");
    let spec = lookup_gui_spec(&panel.tool_name);
    for token in spec.controls {
        assert_control_token_matches_unified_doc(spec, doc, token);
    }
}

#[then(regex = r"^the dockable Properties panel offers settings including (.+)$")]
fn then_window_offers_settings(world: &mut CurvesExtWorld, raw_list: String) {
    let panel = world.active_panel.as_ref().expect("active panel");
    let spec = lookup_gui_spec(&panel.tool_name);
    for part in raw_list.split('"').skip(1).step_by(2) {
        assert!(
            spec.controls.contains(&part),
            "GUI tool '{}' Properties panel missing setting '{part}'",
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
