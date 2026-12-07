// SPDX-License-Identifier: GPL-2.0-only
//! Option-window, direct-start, and tool-palette capture assertions for M49 Wave 11-B.
//!
//! Queries `oblikovati_gui::surfacing_option_window` directly without any test-local state wrapper.

use super::world::EvalExt2World;
use cucumber::{gherkin::Step, then, when};
use oblikovati_gui::{SurfacingOptionWindowSpec, surfacing_option_window};

fn lookup_gui_spec(tool: &str) -> &'static SurfacingOptionWindowSpec {
    surfacing_option_window(tool)
        .unwrap_or_else(|| panic!("no GUI option-window spec registered for tool '{tool}'"))
}

fn assert_unified_controls_docstring(spec: &SurfacingOptionWindowSpec, doc: &str) {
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
    for token in spec.controls {
        if *token == "Reset, Cancel, Go"
            || token.starts_with("Buttons: Reset, Cancel, Go")
            || token.starts_with("Buttons: Reset, Update, Undo All, Next")
        {
            assert!(
                doc.contains("Actions: OK, Apply and create new, Cancel, Reset")
                    || doc.contains(token),
                "expected unified Actions footer or '{token}' in docstring for {}",
                spec.tool_name
            );
            continue;
        }
        for part in token.split(';') {
            let clause = part.trim();
            if clause.is_empty() || clause.contains("Create History") {
                continue;
            }
            assert!(
                doc.contains(clause),
                "expected GUI control clause '{clause}' in docstring for {}",
                spec.tool_name
            );
        }
    }
}

#[when(
    regex = r#"^I start (Horizon|Markup|Mass Properties|Measure Angle|Min/Max Curvature|Object Editor|Object to Plane|Pedestrian Protection)$"#
)]
fn when_start_panel_tool(world: &mut EvalExt2World, tool: String) {
    let spec = lookup_gui_spec(&tool);
    world.active_panel = Some(spec);
    if let Some(prompt) = spec.prompt {
        world.prompt_message = Some(prompt.to_string());
    }
}

#[when(regex = r#"^I double-click the (.+) tool icon$"#)]
fn when_double_click_tool_icon(world: &mut EvalExt2World, tool: String) {
    let spec = lookup_gui_spec(&tool);
    assert!(
        spec.direct_start,
        "GUI tool '{tool}' expected to be direct-start"
    );
    world.active_panel = Some(spec);
    world.prompt_message = spec.prompt.map(ToString::to_string);
}

#[when(regex = r#"^I start (.+) from the ribbon$"#)]
fn when_start_from_ribbon(world: &mut EvalExt2World, tool: String) {
    world.active_panel = Some(lookup_gui_spec(&tool));
}

#[then(regex = r#"^the dockable Properties panel for "([^"]+)" is shown$"#)]
fn then_properties_panel_shown(world: &mut EvalExt2World, expected: String) {
    let spec = world
        .active_panel
        .expect("GUI Properties panel should be active");
    assert_eq!(
        spec.title,
        Some(expected.as_str()),
        "Properties panel title mismatch for {}",
        spec.tool_name
    );
}

#[then("no option window opens and the tool starts directly")]
fn then_direct_start(world: &mut EvalExt2World) {
    let spec = world
        .active_panel
        .expect("direct-start GUI tool should be active");
    assert!(spec.direct_start);
    assert!(spec.title.is_none());
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn then_prompt_line_reads(world: &mut EvalExt2World, expected: String) {
    assert_eq!(
        world.prompt_message.as_deref(),
        Some(expected.as_str()),
        "prompt line mismatch"
    );
}

#[then("it shows these controls with these defaults:")]
fn then_shows_controls_docstring(world: &mut EvalExt2World, step: &Step) {
    let spec = world.active_panel.expect("active GUI panel");
    let doc = step
        .docstring
        .as_deref()
        .expect("controls docstring must be present");
    assert_unified_controls_docstring(spec, doc);
}

#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_entry_matches_capture(world: &mut EvalExt2World, step: &Step) {
    let spec = world.active_panel.expect("active GUI panel");
    let doc = step
        .docstring
        .as_deref()
        .expect("capture docstring must be present");
    assert_unified_controls_docstring(spec, doc);
}

#[then(regex = r#"^the dockable Properties panel offers settings including (.+)$"#)]
fn then_window_offers_settings(world: &mut EvalExt2World, settings_list: String) {
    let spec = world.active_panel.expect("active GUI panel");
    for token in spec.controls {
        assert!(
            settings_list.contains(token),
            "expected GUI setting '{token}' in '{settings_list}' for {}",
            spec.tool_name
        );
    }
}
