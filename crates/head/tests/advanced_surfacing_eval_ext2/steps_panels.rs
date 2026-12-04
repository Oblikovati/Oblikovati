// SPDX-License-Identifier: GPL-2.0-only
//! Option-window, direct-start, and tool-palette capture assertions for M49 Wave 11-B.
//!
//! Queries `oblikovati_gui::surfacing_option_window` directly rather than a test-local table.

use super::world::{ActivePanelState, EvalExt2World};
use cucumber::{gherkin::Step, then, when};
use oblikovati_gui::{SurfacingOptionWindowSpec, surfacing_option_window};

fn lookup_gui_spec(tool: &str) -> &'static SurfacingOptionWindowSpec {
    surfacing_option_window(tool)
        .unwrap_or_else(|| panic!("no GUI option-window spec registered for tool '{tool}'"))
}

#[when(regex = r#"^I open the (.+) option window$"#)]
fn when_open_option_window(world: &mut EvalExt2World, tool: String) {
    let spec = lookup_gui_spec(&tool);
    world.active_panel = Some(ActivePanelState {
        tool_name: spec.tool_name.to_string(),
        modal_title: spec.title.map(ToString::to_string),
        direct_start: spec.direct_start,
    });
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
    world.active_panel = Some(ActivePanelState {
        tool_name: spec.tool_name.to_string(),
        modal_title: None,
        direct_start: true,
    });
    world.prompt_message = spec.prompt.map(ToString::to_string);
}

#[when(regex = r#"^I locate (.+) in the tool palette$"#)]
fn when_locate_in_tool_palette(world: &mut EvalExt2World, tool: String) {
    let spec = lookup_gui_spec(&tool);
    world.active_panel = Some(ActivePanelState {
        tool_name: spec.tool_name.to_string(),
        modal_title: spec.title.map(ToString::to_string),
        direct_start: spec.direct_start,
    });
}

#[then(regex = r#"^a modal window titled "([^"]+)" is shown$"#)]
fn then_modal_titled(world: &mut EvalExt2World, expected: String) {
    let panel = world
        .active_panel
        .as_ref()
        .expect("GUI option window should be active");
    assert_eq!(
        panel.modal_title.as_deref(),
        Some(expected.as_str()),
        "modal title mismatch for {}",
        panel.tool_name
    );
}

#[then("no option window opens and the tool starts directly")]
fn then_direct_start(world: &mut EvalExt2World) {
    let panel = world
        .active_panel
        .as_ref()
        .expect("direct-start GUI tool should be active");
    assert!(panel.direct_start);
    assert!(panel.modal_title.is_none());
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
    let panel = world.active_panel.as_ref().expect("active GUI panel");
    let spec = lookup_gui_spec(&panel.tool_name);
    let doc = step
        .docstring
        .as_deref()
        .expect("controls docstring must be present");
    for token in spec.controls {
        assert!(
            doc.contains(token),
            "expected GUI control token '{token}' in docstring for {}",
            spec.tool_name
        );
    }
}

#[then("its entry and option window match the observed capture:")]
fn then_entry_matches_capture(world: &mut EvalExt2World, step: &Step) {
    let panel = world.active_panel.as_ref().expect("active GUI panel");
    let spec = lookup_gui_spec(&panel.tool_name);
    let doc = step
        .docstring
        .as_deref()
        .expect("capture docstring must be present");
    for token in spec.controls {
        assert!(
            doc.contains(token),
            "expected GUI capture token '{token}' in docstring for {}",
            spec.tool_name
        );
    }
}

#[then(regex = r#"^the window offers settings including (.+)$"#)]
fn then_window_offers_settings(world: &mut EvalExt2World, settings_list: String) {
    let panel = world.active_panel.as_ref().expect("active GUI panel");
    let spec = lookup_gui_spec(&panel.tool_name);
    for token in spec.controls {
        assert!(
            settings_list.contains(token),
            "expected GUI setting '{token}' in '{settings_list}' for {}",
            spec.tool_name
        );
    }
}
