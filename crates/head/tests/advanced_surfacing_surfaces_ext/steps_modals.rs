// SPDX-License-Identifier: GPL-2.0-only
//! Option window and tool palette capture bindings for M49 Wave 10-C
//! (`@observed_panel_only` scenarios across the 39 surfaces/fillets/shells features).
//!
//! Queries `oblikovati_gui::surfacing_option_window`, `tool_option_fields_for_params`,
//! and `DesktopOwner` directly rather than test-local lookup tables.

use super::harness::{owner_start_tool, owner_surfacing_state};
use super::world::SurfacesExtWorld;
use cucumber::{gherkin::Step, then, when};
use oblikovati_gui::{
    SurfacingOptionWindowSpec, surfacing_option_window, tool_option_fields_for_params,
};

fn open_gui_surface_option(
    world: &mut SurfacesExtWorld,
    tool: &str,
) -> &'static SurfacingOptionWindowSpec {
    let spec = surfacing_option_window(tool)
        .unwrap_or_else(|| panic!("unsupported GUI option window tool: {tool}"));
    let (action, kind) = spec
        .gui_tool
        .clone()
        .unwrap_or_else(|| panic!("surface tool '{tool}' missing live GuiSurfacingToolKind"));
    owner_start_tool(&mut world.session.owner, action, kind);
    let surf = owner_surfacing_state(&mut world.session.owner);
    assert_eq!(surf.active_surfacing_tool, Some(kind));
    let fields = tool_option_fields_for_params(
        kind,
        surf.active_tool_pick_mode,
        &surf.active_tool_params,
    );
    assert!(
        !fields.is_empty(),
        "GUI tool {kind:?} must expose live option fields"
    );
    world.active_tool = tool.to_string();
    world.modal = Some(spec);
    spec
}

#[when(regex = r"^I open the (.+) option window$")]
fn when_open_option_window(world: &mut SurfacesExtWorld, tool: String) {
    open_gui_surface_option(world, &tool);
}

#[when(regex = r"^I locate (.+) in the tool palette$")]
fn when_locate_in_palette(world: &mut SurfacesExtWorld, tool: String) {
    open_gui_surface_option(world, &tool);
}

#[then(regex = r"^the window offers settings including (.+)$")]
fn then_window_offers_settings(world: &mut SurfacesExtWorld, list_str: String) {
    assert!(
        owner_surfacing_state(&mut world.session.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let spec = world.modal.expect("GUI option window must be open");
    let mut expected = Vec::new();
    let mut in_quote = false;
    let mut cur = String::new();
    for ch in list_str.chars() {
        if ch == '"' {
            if in_quote {
                expected.push(std::mem::take(&mut cur));
                in_quote = false;
            } else {
                in_quote = true;
            }
        } else if in_quote {
            cur.push(ch);
        }
    }
    assert!(
        !expected.is_empty(),
        "expected quoted settings in {list_str}"
    );
    for item in &expected {
        assert!(
            spec.controls.iter().any(|s| s == item),
            "setting {item:?} missing from GUI '{}' window controls {:?}",
            spec.tool_name,
            spec.controls
        );
    }
}

#[then(expr = "a modal window titled {string} is shown")]
fn then_modal_window_titled(world: &mut SurfacesExtWorld, expected_title: String) {
    assert!(
        owner_surfacing_state(&mut world.session.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let spec = world.modal.expect("GUI modal window must be open");
    assert_eq!(spec.title, Some(expected_title.as_str()));
}

#[then("it shows these controls with these defaults:")]
fn then_shows_controls_with_defaults(world: &mut SurfacesExtWorld, step: &Step) {
    let doc = step.docstring().expect("docstring with controls");
    let spec = world.modal.expect("GUI modal window must be open");
    assert!(!spec.controls.is_empty());
    for entry in spec.controls {
        assert!(
            doc.contains(entry),
            "expected GUI modal control {entry:?} in docstring:\n{doc}"
        );
    }
    if doc.contains("Prompt:") {
        let prompt = spec.prompt.expect("GUI modal prompt");
        assert!(
            doc.contains(prompt),
            "expected GUI prompt {prompt:?} in docstring:\n{doc}"
        );
    }
}

#[then("its entry and option window match the observed capture:")]
fn then_palette_entry_matches(world: &mut SurfacesExtWorld, step: &Step) {
    assert!(
        owner_surfacing_state(&mut world.session.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let doc = step.docstring().expect("docstring with capture");
    let spec = world.modal.expect("GUI palette modal must be open");
    assert!(!spec.controls.is_empty());
    for entry in spec.controls {
        assert!(
            doc.contains(entry),
            "expected GUI palette control {entry:?} in docstring:\n{doc}"
        );
    }
    let prompt = spec.prompt.expect("GUI palette prompt");
    assert!(
        doc.contains(prompt),
        "expected GUI prompt {prompt:?} in docstring:\n{doc}"
    );
}
