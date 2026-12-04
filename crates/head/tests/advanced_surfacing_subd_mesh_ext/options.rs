// SPDX-License-Identifier: GPL-2.0-only
//! Option-window, palette-entry, and direct-start BDD bindings for all 45 SubD & Hybrid Mesh
//! extended features (M49 Wave 10-D; Refs #4257, #4258, #4261).
//!
//! Queries `oblikovati_gui::surfacing_option_window`, `tool_option_fields_for_params`,
//! and `DesktopOwner` directly rather than test-local lookup tables.

use super::SubdMeshExtWorld;
use super::harness::{owner_start_tool, owner_surfacing_state};
use cucumber::{then, when};
use oblikovati_gui::{
    SurfacingOptionWindowSpec, surfacing_option_window, tool_option_fields_for_params,
};

fn activate_gui_subd_mesh_tool(
    world: &mut SubdMeshExtWorld,
    tool_name: &str,
) -> &'static SurfacingOptionWindowSpec {
    let spec = surfacing_option_window(tool_name)
        .unwrap_or_else(|| panic!("unknown GUI option-window tool: {tool_name}"));
    let (action, kind) = spec
        .gui_tool
        .clone()
        .unwrap_or_else(|| panic!("SubD/Mesh tool '{tool_name}' missing live GuiSurfacingToolKind"));
    owner_start_tool(&mut world.owner, action, kind);
    let surf = owner_surfacing_state(&mut world.owner);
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
    world.active_tool_spec = Some(spec);
    spec
}

#[when(regex = r"^I open the (.+) option window$")]
fn when_open_option_window(world: &mut SubdMeshExtWorld, tool_name: String) {
    let spec = activate_gui_subd_mesh_tool(world, &tool_name);
    assert!(
        !spec.direct_start,
        "GUI tool '{tool_name}' is direct-start, not an option window"
    );
}

#[when(regex = r"^I locate (.+) in the tool palette$")]
fn when_locate_in_palette(world: &mut SubdMeshExtWorld, tool_name: String) {
    let _ = activate_gui_subd_mesh_tool(world, &tool_name);
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut SubdMeshExtWorld, tool_name: String) {
    let spec = activate_gui_subd_mesh_tool(world, &tool_name);
    assert!(
        spec.direct_start,
        "GUI tool '{tool_name}' expected to be direct-start"
    );
}

#[then(expr = "a modal window titled {string} is shown")]
fn then_modal_titled(world: &mut SubdMeshExtWorld, expected: String) {
    assert!(
        owner_surfacing_state(&mut world.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let spec = world.active_tool_spec.expect("active GUI option spec");
    assert!(
        !spec.direct_start,
        "expected modal window, not direct start"
    );
    assert_eq!(spec.title, Some(expected.as_str()));
}

#[then("it shows these controls with these defaults:")]
fn then_modal_controls(world: &mut SubdMeshExtWorld, step: &cucumber::gherkin::Step) {
    let doc = step.docstring.as_deref().expect("controls docstring");
    let spec = world.active_tool_spec.expect("active GUI option spec");
    for token in spec.controls {
        assert!(
            doc.contains(token),
            "GUI modal {} docstring missing token `{token}`",
            spec.tool_name
        );
    }
    if let Some(prompt) = spec.prompt {
        assert!(
            doc.contains(prompt),
            "GUI modal {} docstring missing prompt `{prompt}`",
            spec.tool_name
        );
    }
}

#[then("its entry and option window match the observed capture:")]
fn then_palette_capture(world: &mut SubdMeshExtWorld, step: &cucumber::gherkin::Step) {
    assert!(
        owner_surfacing_state(&mut world.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let doc = step.docstring.as_deref().expect("capture docstring");
    let spec = world.active_tool_spec.expect("active GUI palette spec");
    for token in spec.controls {
        assert!(
            doc.contains(token),
            "GUI palette {} capture missing token `{token}`",
            spec.tool_name
        );
    }
    if let Some(prompt) = spec.prompt {
        assert!(
            doc.contains(prompt),
            "GUI palette {} capture missing prompt `{prompt}`",
            spec.tool_name
        );
    }
}

#[then("no option window opens and the tool starts directly")]
fn then_direct_start(world: &mut SubdMeshExtWorld) {
    assert!(
        owner_surfacing_state(&mut world.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let spec = world.active_tool_spec.expect("active GUI direct spec");
    assert!(spec.direct_start);
    assert!(spec.title.is_none());
}

#[then(expr = "the prompt line reads {string}")]
fn then_prompt_line_reads(world: &mut SubdMeshExtWorld, expected: String) {
    let spec = world.active_tool_spec.expect("active GUI tool spec");
    assert_eq!(spec.prompt, Some(expected.as_str()));
}
