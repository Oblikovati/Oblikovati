// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_a) (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::notes::start_not_made,
            eval::blackbox::{ensure_part_doc, set_viewport_orientation},
            shared::{click_ui_widget, send_key, start_named_tool},
            tool_windows::{choose_in_tool, enter, open_tool, window_opens},
        },
        drawing::frame_probe::pictures_at,
        expect,
        shell::live_controls::{eventually, nodes},
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{types::DEFAULT_VIEW_ORIENTATION, wire::ListViewsArgs};
use std::time::Duration;

const NEW_TUMBLE_KEYS: &str = "Ctrl+Alt+LMB";

fn view_names(world: &BddWorld) -> Vec<String> {
    let client = world.client().expect("wire client");
    let reply = client.views().list(&ListViewsArgs::default());
    let views = reply.expect("views.list").views.unwrap_or_default();
    views.into_iter().map(|view| view.name).collect()
}

/// Choose `theme` in the list of themes on the View tab, as a user does.
pub(super) fn choose_ui_theme(world: &mut BddWorld, theme: &str) {
    ensure_part_doc(world);
    for label in ["View", "Theme", theme] {
        click_ui_widget(world, label);
    }
    let changed = wait_for(Duration::from_secs(3), || {
        (active_theme(world) == theme).then_some(())
    });
    assert!(
        changed.is_some(),
        "expected the theme {theme:?}, got {:?}",
        active_theme(world)
    );
}

pub(super) fn active_theme(world: &BddWorld) -> String {
    let client = world.client().expect("wire client");
    client.theme().active().expect("theme.active").name
}

/// The mean brightness, from 0 to 1, of the Model Browser on the screen.
fn chrome_brightness(world: &mut BddWorld) -> f64 {
    let node = world.find_widget("Model Browser").expect("Model Browser");
    let place = node.bounds.expect("place of the Model Browser");
    let colors = pictures_at(world, &[place], 12).concat();
    let sum: f64 = colors.iter().flatten().map(|part| f64::from(*part)).sum();
    sum / (colors.len() * 3 * 255) as f64
}

#[when("I open help")]
fn when_open_help(world: &mut BddWorld) {
    start_named_tool(world, "Help");
}

#[then("the help documentation opens")]
fn then_help_documentation_opens(world: &mut BddWorld) {
    window_opens(world, &["Help"]);
}

#[given(regex = r"^the (\w+) option window is open$")]
fn given_option_window_open(world: &mut BddWorld, tool: String) {
    start_named_tool(world, &tool);
    expect::dialog_open(world, true);
}

#[when("I press F1")]
fn when_press_f1(world: &mut BddWorld) {
    send_key(world, "F1");
}

#[then(regex = r"^the help page for (\w+) opens$")]
fn then_help_page_for_tool_opens(world: &mut BddWorld, tool: String) {
    window_opens(world, &["Help", &tool]);
}

#[given("a single perspective window")]
fn given_single_perspective_window(world: &mut BddWorld) {
    ensure_part_doc(world);
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
    let names = view_names(world);
    assert_eq!(names.len(), 1, "expected one view, got {names:?}");
}

#[when(regex = r"^I choose (?:a four-view|the Four View) layout$")]
fn when_choose_four_view_layout(world: &mut BddWorld) {
    start_named_tool(world, "Four View");
}

#[then("top, front, side and perspective windows are displayed")]
fn then_four_windows_displayed(world: &mut BddWorld) {
    assert_four_view_layout_live(world);
}

#[then("Top, Front, Right and Perspective windows are shown in a 2 x 2 split")]
fn then_four_view_2x2_split(world: &mut BddWorld) {
    assert_four_view_layout_live(world);
}

fn assert_four_view_layout_live(world: &BddWorld) {
    let names = view_names(world);
    let has = |side: &&str| names.iter().any(|name| name.contains(*side));
    let sides = ["Top", "Front", "Right", "Perspective"];
    assert!(
        names.len() == sides.len() && sides.iter().all(has),
        "expected one view for each of {sides:?}, got {names:?}"
    );
    eventually("places of the four windows", || {
        let [top, front, right, perspective] = sides.map(|side| title_bar_place(world, side));
        let (top, front, right, perspective) = (top?, front?, right?, perspective?);
        let is_grid = top[0] == front[0]
            && right[0] == perspective[0]
            && top[1] == perspective[1]
            && front[1] == right[1]
            && top[0] < right[0]
            && top[1] < front[1];
        let places = [top, front, right, perspective];
        let message = || format!("expected two rows of {sides:?}, got {places:?}");
        is_grid.then_some(()).ok_or_else(message)
    });
}

/// The left and the top of the window that shows the view `side`.
fn title_bar_place(world: &BddWorld, side: &str) -> Result<[i16; 2], String> {
    let ending = format!("({side})");
    let mut shown = nodes(world).into_iter();
    let bar = shown.find(|it| it.name.starts_with("Window ") && it.name.ends_with(&ending));
    let place = bar.and_then(|it| it.bounds).map(|[x, y, ..]| [x, y]);
    place.ok_or_else(|| format!("expected a window with the view {side:?}"))
}

#[given("default clutch keys")]
fn given_default_clutch_keys(world: &mut BddWorld) {
    open_tool(world, "Clutch Keys Editor");
    click_ui_widget(world, "Reset");
}

#[when("I change the tumble clutch key")]
fn when_change_tumble_clutch_key(world: &mut BddWorld) {
    enter(world, "Tumble", NEW_TUMBLE_KEYS);
    click_ui_widget(world, "Save");
}

#[then("tumbling uses the new key combination")]
fn then_tumbling_uses_new_key(world: &mut BddWorld) {
    open_tool(world, "Clutch Keys Editor");
    expect::field_value(world, "Tumble", NEW_TUMBLE_KEYS);
}

#[given(regex = r"^(\w+) uses (\S+)$")]
fn given_action_uses_clutch_key(world: &mut BddWorld, action: String, combo: String) {
    open_tool(world, "Clutch Keys Editor");
    enter(world, &action, &combo);
    click_ui_widget(world, "Save");
}

#[when(regex = r"^I assign (\S+) to (\w+)$")]
fn when_assign_clutch_key(world: &mut BddWorld, combo: String, action: String) {
    open_tool(world, "Clutch Keys Editor");
    enter(world, &action, &combo);
}

#[then("the field is red and saving offers Swap or Cancel")]
fn then_clutch_conflict_offers_swap_or_cancel(world: &mut BddWorld) {
    expect::red_text(world, "Track");
    click_ui_widget(world, "Save");
    expect::text_shown(world, &["Swap", "Cancel"]);
}

#[given("the light theme")]
fn given_light_theme(world: &mut BddWorld) {
    choose_ui_theme(world, "Light");
    assert!(chrome_brightness(world) > 0.5, "expected light colours");
}

#[when("I choose the dark theme")]
fn when_choose_dark_theme(world: &mut BddWorld) {
    choose_ui_theme(world, "Dark");
}

#[then("the interface is drawn in dark colours")]
fn then_interface_drawn_dark(world: &mut BddWorld) {
    assert_eq!(active_theme(world), "Dark");
    let brightness = chrome_brightness(world);
    assert!(
        brightness < 0.5,
        "expected dark colours, got the brightness {brightness}"
    );
}

#[given(
    regex = r#"^(the (?:pick|Round) tool|a custom .+|.+ theme|(?:the )?(?:Surface|Surfacing|Studio|Modeling|Part|Custom|Default) workspace|.+ marking menu) is active$"#
)]
fn given_named_theme_or_workspace_active(world: &mut BddWorld, name: String) {
    let low = name.to_ascii_lowercase();
    if low.contains("marking menu") {
        return choose_in_tool(world, "Marking Menus", "Marking Menu Set", "Custom");
    }
    if let Some(workspace) = name.strip_suffix(" workspace") {
        let workspace = workspace.trim_start_matches("the ");
        return choose_in_tool(world, "Workspaces", "Workspace", workspace);
    }
    if let Some(theme) = name.strip_suffix(" theme") {
        return choose_ui_theme(world, theme.trim_start_matches("the "));
    }
    let tool = name
        .strip_prefix("the ")
        .and_then(|tool| tool.strip_suffix(" tool"));
    match tool {
        Some(tool) => start_named_tool(world, tool),
        None => start_not_made(&format!("{name} is active")),
    }
}
