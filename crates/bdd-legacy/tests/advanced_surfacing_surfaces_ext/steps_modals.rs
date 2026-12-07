// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel and ribbon capture bindings for M49 Wave 10-C
//! (`@observed_panel_only` scenarios across the 39 surfaces/fillets/shells features).
//!
//! Queries `oblikovati_gui::surfacing_option_window`, `tool_option_fields_for_params`,
//! `SURFACING_OPTION_BUTTONS`, and `DesktopOwner` directly rather than test-local tables.

use super::harness::{owner_start_tool, owner_surfacing_state};
use super::world::SurfacesExtWorld;
use cucumber::{gherkin::Step, then, when};
use oblikovati_gui::{
    SURFACING_OPTION_BUTTONS, SurfacingOptionWindowSpec, surfacing_option_window,
    tool_option_fields_for_params,
};

fn canonical_tool_lookup(tool: &str) -> &str {
    match tool {
        "Convert to NURBS" => "Surface From Subdiv",
        other => other,
    }
}

fn open_gui_surface_option(
    world: &mut SurfacesExtWorld,
    tool: &str,
) -> &'static SurfacingOptionWindowSpec {
    let key = canonical_tool_lookup(tool);
    let spec = surfacing_option_window(key)
        .unwrap_or_else(|| panic!("unsupported GUI option window tool: {tool} ({key})"));
    let (action, kind) = spec
        .gui_tool
        .clone()
        .unwrap_or_else(|| panic!("surface tool '{tool}' missing live GuiSurfacingToolKind"));
    owner_start_tool(&mut world.session.owner, action, kind);
    let surf = owner_surfacing_state(&mut world.session.owner);
    assert_eq!(surf.active_surfacing_tool, Some(kind));
    let fields =
        tool_option_fields_for_params(kind, surf.active_tool_pick_mode, &surf.active_tool_params);
    assert!(
        !fields.is_empty(),
        "GUI tool {kind:?} must expose live option fields"
    );
    world.active_tool = tool.to_string();
    world.modal = Some(spec);
    spec
}

fn assert_control_token_matches_unified_doc(
    spec: &SurfacingOptionWindowSpec,
    doc: &str,
    entry: &str,
) {
    if entry.starts_with("Buttons:") || entry.starts_with("Reset, ") {
        if doc.contains("Actions:") {
            assert_eq!(
                SURFACING_OPTION_BUTTONS,
                ["OK", "Apply and create new", "Cancel", "Reset"]
            );
            assert!(
                doc.contains("Actions: OK, Apply and create new, Cancel, Reset"),
                "expected unified Actions in docstring for '{}':\n{doc}",
                spec.tool_name
            );
        } else {
            assert!(
                doc.contains(entry),
                "expected GUI button control {entry:?} in docstring:\n{doc}"
            );
        }
        return;
    }
    if entry.contains("Create History") {
        for frag in entry.split(';') {
            let trimmed = frag.trim();
            if trimmed.is_empty() || trimmed.contains("Create History") {
                continue;
            }
            assert!(
                doc.contains(trimmed),
                "expected GUI control fragment {trimmed:?} in docstring:\n{doc}"
            );
        }
        return;
    }
    assert!(
        doc.contains(entry),
        "expected GUI modal control {entry:?} in docstring:\n{doc}"
    );
}

#[when(regex = r"^I start (.+)$")]
fn when_start_surface_tool(world: &mut SurfacesExtWorld, raw_tool: String) {
    let tool = raw_tool
        .strip_suffix(" from the ribbon")
        .unwrap_or(&raw_tool);
    open_gui_surface_option(world, tool);
}

#[then(regex = r"^the dockable Properties panel offers settings including (.+)$")]
fn then_window_offers_settings(world: &mut SurfacesExtWorld, list_str: String) {
    assert!(
        owner_surfacing_state(&mut world.session.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let spec = world.modal.expect("GUI Properties panel must be open");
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
            "setting {item:?} missing from GUI '{}' Properties controls {:?}",
            spec.tool_name,
            spec.controls
        );
    }
}

#[then(expr = "the dockable Properties panel for {string} is shown")]
fn then_dockable_properties_panel_titled(world: &mut SurfacesExtWorld, expected_title: String) {
    assert!(
        owner_surfacing_state(&mut world.session.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let spec = world.modal.expect("GUI Properties panel must be open");
    assert_eq!(spec.title, Some(expected_title.as_str()));
}

#[then("it shows these controls with these defaults:")]
fn then_shows_controls_with_defaults(world: &mut SurfacesExtWorld, step: &Step) {
    let doc = step.docstring().expect("docstring with controls");
    let spec = world.modal.expect("GUI Properties panel must be open");
    assert!(!spec.controls.is_empty());
    for entry in spec.controls {
        assert_control_token_matches_unified_doc(spec, doc, entry);
    }
    if doc.contains("Prompt:") {
        let prompt = spec.prompt.expect("GUI Properties prompt");
        assert!(
            doc.contains(prompt),
            "expected GUI prompt {prompt:?} in docstring:\n{doc}"
        );
    }
}

#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_palette_entry_matches(world: &mut SurfacesExtWorld, step: &Step) {
    assert!(
        owner_surfacing_state(&mut world.session.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let doc = step.docstring().expect("docstring with capture");
    let spec = world
        .modal
        .expect("GUI ribbon Properties panel must be open");
    assert!(!spec.controls.is_empty());
    for entry in spec.controls {
        assert_control_token_matches_unified_doc(spec, doc, entry);
    }
    let prompt = spec.prompt.expect("GUI Properties prompt");
    assert!(
        doc.contains(prompt),
        "expected GUI prompt {prompt:?} in docstring:\n{doc}"
    );
}
