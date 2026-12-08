// SPDX-License-Identifier: GPL-2.0-only
//! Option-window, floating rig toolbox, and direct-start tool Cucumber steps
//! for M49 Wave 10-E Transform, Pivot, Symmetry & Deform BDD scenarios.
//!
//! Queries `oblikovati_gui::surfacing_option_window`, `BendRigToolbox`,
//! `tool_option_fields_for_params`, and `DesktopOwner` directly.

use super::TransformSymDeformWorld;
use cucumber::{gherkin::Step, then, when};
use oblikovati_gui::{
    BendRigToolbox, GuiAdvancedSurfacingAction, SurfacingOptionWindowSpec, surfacing_option_window,
    tool_option_fields_for_params,
};
use oblikovati_head::HeadWork;

#[derive(Clone, Debug)]
pub(super) struct DirectStartToolState {
    pub tool_name: String,
    pub prompt: Option<String>,
}

fn lookup_gui_spec(tool: &str) -> &'static SurfacingOptionWindowSpec {
    surfacing_option_window(tool)
        .unwrap_or_else(|| panic!("unrecognized GUI option window tool: {tool}"))
}

#[when(regex = r#"^I start (.+)$"#)]
fn when_open_option_window(world: &mut TransformSymDeformWorld, tool: String) {
    let spec = lookup_gui_spec(&tool);
    assert!(
        !spec.direct_start,
        "tool '{tool}' is direct-start, not a Properties panel"
    );
    if let Some((action, kind)) = spec.gui_tool.clone() {
        let _ = world.owner.advanced_surfacing_action_from_gui(action);
        let state = world.owner.gui_command_state().expect("gui command state");
        assert_eq!(state.advanced_surfacing.active_surfacing_tool, Some(kind));
        let fields = tool_option_fields_for_params(
            kind,
            state.advanced_surfacing.active_tool_pick_mode,
            &state.advanced_surfacing.active_tool_params,
        );
        assert!(
            !fields.is_empty(),
            "GUI tool {kind:?} must expose live option fields"
        );
    }
    if spec.stays_floating
        && let Some(title) = spec.title
    {
        world.open_floating_toolboxes.push(title.to_string());
    }
    world.active_panel = Some(spec);
    world.direct_tool = None;
}

#[when(regex = r#"^I double-click the (.+) tool icon$"#)]
fn when_double_click_tool_icon(world: &mut TransformSymDeformWorld, tool: String) {
    let spec = lookup_gui_spec(&tool);
    assert!(spec.direct_start, "unexpected direct-start tool: {tool}");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection for direct tool start");
    world.active_panel = None;
    world.direct_tool = Some(DirectStartToolState {
        tool_name: spec.tool_name.to_string(),
        prompt: spec.prompt.map(ToString::to_string),
    });
}

#[then(regex = r#"^the dockable Properties panel for "([^"]+)" is shown$"#)]
fn then_window_titled_shown(world: &mut TransformSymDeformWorld, title: String) {
    let spec = world
        .active_panel
        .expect("GUI Properties panel must be open");
    assert_eq!(spec.title, Some(title.as_str()));
}

#[then("it shows these controls with these defaults:")]
fn then_window_shows_controls(world: &mut TransformSymDeformWorld, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let spec = world
        .active_panel
        .expect("GUI Properties panel must be open");
    assert!(!spec.buttons.is_empty(), "GUI panel must declare buttons");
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
                "GUI panel '{}' docstring missing unified Actions footer or '{token}'",
                spec.title.unwrap_or(spec.tool_name)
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
                "GUI panel '{}' docstring missing expected control clause '{clause}'",
                spec.title.unwrap_or(spec.tool_name)
            );
        }
    }
    if !spec.enabled_before_rig.is_empty() {
        assert_eq!(spec.enabled_before_rig.len(), 2);
        assert!(spec.enabled_before_rig.contains(&"pmask"));
        if spec.stays_floating {
            let companion = BendRigToolbox::open_default();
            assert!(companion.open && companion.stays_open_floating);
            if let Some(title) = spec.title {
                assert!(world.open_floating_toolboxes.contains(&title.to_string()));
            }
        }
    }
}

#[then(
    regex = r#"^the dockable Properties panel offers settings including "([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)"$"#
)]
fn then_window_offers_four_settings(
    world: &mut TransformSymDeformWorld,
    s1: String,
    s2: String,
    s3: String,
    s4: String,
) {
    let spec = world.active_panel.expect("GUI option window must be open");
    for setting in [&s1, &s2, &s3, &s4] {
        assert!(
            spec.controls.iter().any(|t| t == setting),
            "GUI panel '{}' missing expected setting '{setting}'",
            spec.title.unwrap_or(spec.tool_name)
        );
    }
}

#[then("no option window opens and the tool starts directly")]
fn then_no_option_window_direct_start(world: &mut TransformSymDeformWorld) {
    assert!(
        world.active_panel.is_none(),
        "expected no option window to open"
    );
    let direct = world
        .direct_tool
        .as_ref()
        .expect("direct tool must be active");
    assert!(!direct.tool_name.is_empty());
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn then_prompt_line_reads(world: &mut TransformSymDeformWorld, expected: String) {
    let actual = world
        .direct_tool
        .as_ref()
        .and_then(|d| d.prompt.as_deref())
        .or_else(|| world.active_panel.and_then(|p| p.prompt))
        .expect("active tool must expose a prompt line");
    assert_eq!(actual, expected);
}
