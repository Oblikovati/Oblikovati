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

#[when(regex = r#"^I open the (.+) option window$"#)]
fn when_open_option_window(world: &mut EvalExt2World, tool: String) {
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

#[when(regex = r#"^I locate (.+) in the tool palette$"#)]
fn when_locate_in_tool_palette(world: &mut EvalExt2World, tool: String) {
    world.active_panel = Some(lookup_gui_spec(&tool));
}

#[then(regex = r#"^a modal window titled "([^"]+)" is shown$"#)]
fn then_modal_titled(world: &mut EvalExt2World, expected: String) {
    let spec = world
        .active_panel
        .expect("GUI option window should be active");
    assert_eq!(
        spec.title,
        Some(expected.as_str()),
        "modal title mismatch for {}",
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
    let spec = world.active_panel.expect("active GUI panel");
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
    let spec = world.active_panel.expect("active GUI panel");
    for token in spec.controls {
        assert!(
            settings_list.contains(token),
            "expected GUI setting '{token}' in '{settings_list}' for {}",
            spec.tool_name
        );
    }
}
