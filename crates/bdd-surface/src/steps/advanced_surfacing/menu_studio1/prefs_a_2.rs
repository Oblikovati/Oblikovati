// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_a) (#4304).

use crate::{
    input_actions::{KEYSYM_CONTROL_L, KEYSYM_SHIFT_L},
    steps::{
        advanced_surfacing::{
            eval::blackbox::{ensure_cv_curve, ensure_part_doc, type_ui_text},
            shared::{
                click_ui_widget, explicit_surfacing_command_id, search_live_commands,
                select_command_id, send_key, start_named_tool,
            },
            tool_windows::{choose_in_tool, fill_tool, open_tool},
        },
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SetChordArgs;
use std::time::Duration;

const CONSTRUCTION: &str = "Construction Options";
/// The key of the command that the step before chose, for "it" in the next step.
const HOTKEY_COMMAND: &str = "hotkey_command";

/// The id of the live command with the name `tool`.
fn command_of(world: &mut BddWorld, tool: &str) -> String {
    // The command that makes a Freeform Blend has the name of its result, a bridge surface.
    if tool == "Freeform Blend" {
        return "Surface.BridgeSurface".into();
    }
    if let Some(id) = explicit_surfacing_command_id(tool) {
        return id.into();
    }
    let hits = search_live_commands(world, tool);
    let id = select_command_id(tool, &hits);
    id.unwrap_or_else(|e| panic!("{e}")).to_owned()
}

/// The shortcut of `command` in the key map of the application; empty when it has none.
fn chord_of(world: &BddWorld, command: &str) -> String {
    let client = world.client().expect("wire client");
    let bindings = client.keymap().list().expect("keymap.list").bindings;
    let mut bindings = bindings.unwrap_or_default().into_iter();
    let binding = bindings.find(|binding| binding.action_id == command);
    binding.map(|binding| binding.chord).unwrap_or_default()
}

pub(super) fn assign_chord(world: &BddWorld, command: &str, chord: &str) {
    let args = SetChordArgs {
        action_id: command.into(),
        chord: chord.into(),
    };
    let reply = world
        .client()
        .expect("wire client")
        .keymap()
        .set_chord(&args);
    reply.unwrap_or_else(|e| panic!("assign {chord:?} to {command:?}: {e}"));
}

#[when("I open Customize")]
fn when_open_customize_theme(world: &mut BddWorld) {
    open_tool(world, "Customize Theme");
}

#[then("a custom copy is created and the built-in theme is unchanged")]
fn then_custom_copy_created_builtin_unchanged(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let themes = client.theme().list().expect("theme.list").themes;
    let themes = themes.unwrap_or_default();
    let kind_of = |name: &str| {
        let theme = themes.iter().find(|theme| theme.name == name);
        theme.map(|theme| theme.kind.as_str())
    };
    let kinds = ["Dark Gray Color (Custom)", "Dark Gray Color"].map(kind_of);
    assert_eq!(kinds, [Some("custom"), Some("dark")], "got {themes:?}");
}

#[given("default construction options")]
fn given_default_construction_options(world: &mut BddWorld) {
    open_tool(world, CONSTRUCTION);
    click_ui_widget(world, "Reset");
    click_ui_widget(world, "OK");
}

#[when(
    regex = r"^I set positional tolerance to ([0-9.]+) mm and tangent tolerance to ([0-9.]+) degrees$"
)]
fn when_set_construction_tolerances(world: &mut BddWorld, pos_mm: f64, tan_deg: f64) {
    let [position, angle] = [pos_mm, tan_deg].map(|value| value.to_string());
    let values = [
        ("Positional Tolerance", &*position),
        ("Tangent Tolerance", &*angle),
    ];
    fill_tool(world, CONSTRUCTION, &values);
}

#[then("continuity checks and tools use those tolerances")]
fn then_continuity_uses_tolerances(world: &mut BddWorld) {
    open_tool(world, "Surface Continuity");
    expect::field_value(world, "Positional Tolerance", "0.001 mm");
    expect::field_value(world, "Tangent Tolerance", "0.05");
}

#[given(regex = r"^Curve Fit Distance ([0-9.]+) mm$")]
fn given_curve_fit_distance_mm(world: &mut BddWorld, dist_mm: f64) {
    let distance = format!("{dist_mm} mm");
    fill_tool(world, CONSTRUCTION, &[("Curve Fit Distance", &distance)]);
}

#[when(regex = r"^I change Main Units to (\w+)$")]
fn when_change_main_units(world: &mut BddWorld, unit: String) {
    choose_in_tool(world, CONSTRUCTION, "Main Units", &unit);
}

#[then(regex = r"^Curve Fit Distance shows ([0-9.]+) (\w+)$")]
fn then_curve_fit_distance_shows(world: &mut BddWorld, expected: f64, unit: String) {
    open_tool(world, CONSTRUCTION);
    expect::field_value(world, "Curve Fit Distance", &format!("{expected} {unit}"));
}

#[given("default preferences")]
fn given_default_preferences(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I change autosave interval to (\d+) minutes$")]
fn when_change_autosave_interval(world: &mut BddWorld, mins: u32) {
    let interval = mins.to_string();
    fill_tool(
        world,
        "General Preferences",
        &[("Autosave Interval", &interval)],
    );
}

#[then(regex = r"^the scene is autosaved every (\d+) minutes$")]
fn then_scene_autosaved_every_minutes(world: &mut BddWorld, mins: u32) {
    open_tool(world, "General Preferences");
    expect::field_value(world, "Autosave Interval", &mins.to_string());
    expect::text_shown(world, &[&format!("Next autosave in {mins} min")]);
}

#[given("autosave is due while I am dragging a CV")]
fn given_autosave_due_while_dragging_cv(world: &mut BddWorld) {
    ensure_cv_curve(world, "DraggedCurve");
    fill_tool(world, "General Preferences", &[("Autosave Interval", "1")]);
    expect::text_shown(world, &["Autosave waits for the drag"]);
}

#[when("I release the drag")]
fn when_release_drag(world: &mut BddWorld) {
    send_key(world, "Return");
}

#[then("the autosave is written after the release")]
fn then_autosave_written_after_release(world: &mut BddWorld) {
    expect::text_shown(world, &["Autosaved"]);
}

#[given(regex = r"^(.+) has no hotkey$")]
fn given_tool_has_no_hotkey(world: &mut BddWorld, tool: String) {
    let command = command_of(world, &tool);
    assert_eq!(chord_of(world, &command), "", "shortcut of {tool:?}");
    world.sketch.kv.insert(HOTKEY_COMMAND.into(), command);
}

#[when("I assign a hotkey to it")]
fn when_assign_hotkey_to_freeform_blend(world: &mut BddWorld) {
    let command = world.sketch.kv.get(HOTKEY_COMMAND);
    let command = command.expect("the tool of the step before").clone();
    assign_chord(world, &command, "Ctrl+Shift+B");
}

#[then(regex = r"^pressing the key invokes (.+)$")]
fn then_pressing_key_invokes_tool(world: &mut BddWorld, tool: String) {
    let keys = [KEYSYM_CONTROL_L, KEYSYM_SHIFT_L];
    world
        .key_combo(&keys, u32::from(b'b'))
        .expect("press Ctrl+Shift+B");
    let command = command_of(world, &tool);
    let mut active = String::new();
    let started = wait_for(Duration::from_secs(3), || {
        let client = world.client().expect("wire client");
        active = client
            .interaction()
            .state()
            .expect("interaction.state")
            .active_command;
        (active == command).then_some(())
    });
    assert!(
        started.is_some(),
        "expected the command {command:?}, got {active:?}"
    );
}

#[given(regex = r#"^"([^"]+)" is bound to (\w+)$"#)]
fn given_key_bound_to_tool(world: &mut BddWorld, key: String, tool: String) {
    let command = command_of(world, &tool);
    assign_chord(world, &command, &key);
    assert_eq!(chord_of(world, &command), key, "shortcut of {tool:?}");
}

#[when(regex = r#"^I type "([^"]+)" into a numeric field$"#)]
fn when_type_key_into_numeric_field(world: &mut BddWorld, key: String) {
    start_named_tool(world, "Surface Offset");
    let field = world.double_click_widget("Distance");
    field.expect("numeric field Distance");
    type_ui_text(world, &key);
}

#[then(regex = r"^(\w+) does not start$")]
fn then_tool_does_not_start(world: &mut BddWorld, tool: String) {
    expect::panel_open(world, &[tool.as_str()], false);
}
