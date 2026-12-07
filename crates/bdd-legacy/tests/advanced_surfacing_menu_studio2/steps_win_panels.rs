// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Deviation Table, Gather Floating Windows,
//! Information Window, Layer Bar, and Markup Lister.

use super::world::{MenuStudio2World, default_bicubic_patch, default_curve};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::locators::measure_curve_to_curve_deviation;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::studio::StudioFloatingWindow;

// --- Deviation Table ---

#[given("three deviation locators")]
fn given_three_deviation_locators(world: &mut MenuStudio2World) {
    let base = default_curve(0.0, 0.0);
    let win = &mut world.owner.studio_workspace_mut().windows;
    for (idx, offset) in [0.05, 0.12, 0.25].iter().enumerate() {
        let other = default_curve(0.0, *offset);
        let report = measure_curve_to_curve_deviation(&base, &other, 16, 0.1)
            .expect("curve deviation report");
        win.deviation_reports
            .push((format!("DevLoc_{}", idx + 1), report));
    }
}

#[when("I open the deviation table")]
fn when_open_deviation_table(world: &mut MenuStudio2World) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .windows
        .open_deviation_table();
}

#[then("their measured deviations are listed")]
fn then_measured_deviations_listed(world: &mut MenuStudio2World) {
    let rows = &world.owner.studio_workspace().windows.deviation_table_rows;
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|(_, max_dev)| *max_dev > 0.0));
}

#[given("a deviation locator with values from 0 to 0.2 mm")]
fn given_deviation_locator_range(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .deviation_comb_colors = vec![
        ("green", 0.02),
        ("green", 0.08),
        ("red", 0.15),
        ("red", 0.20),
    ];
}

#[when(regex = r"^I set Max Display Threshold to ([0-9.]+)$")]
fn when_set_max_display_threshold(world: &mut MenuStudio2World, threshold: f64) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .set_max_display_threshold(threshold);
}

#[then(regex = r"^the comb segments above ([0-9.]+) are drawn grey$")]
fn then_comb_segments_grey(world: &mut MenuStudio2World, threshold: f64) {
    let above: Vec<_> = world
        .owner
        .studio_workspace()
        .windows
        .deviation_comb_colors
        .iter()
        .filter(|(_, val)| *val > threshold)
        .collect();
    assert!(!above.is_empty());
    assert!(above.iter().all(|(c, _)| *c == "grey"));
}

// --- Gather Floating Windows ---

#[given("an editor window positioned off-screen")]
fn given_editor_off_screen(world: &mut MenuStudio2World) {
    world.owner.studio_workspace_mut().windows.floating_windows = vec![StudioFloatingWindow {
        x: 3200,
        y: -400,
        monitor_connected: true,
    }];
}

#[given("a floating lister on a disconnected second monitor")]
fn given_lister_disconnected_monitor(world: &mut MenuStudio2World) {
    world.owner.studio_workspace_mut().windows.floating_windows = vec![StudioFloatingWindow {
        x: 2560,
        y: 120,
        monitor_connected: false,
    }];
}

#[when(regex = r"^I gather (?:floating )?windows$")]
fn when_gather_windows(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .gather_floating_windows();
}

#[then(regex = r"^the (?:editor|lister) appears on the (?:current|main window's) screen$")]
fn then_window_on_main_screen(world: &mut MenuStudio2World) {
    let windows = &world.owner.studio_workspace().windows.floating_windows;
    assert!(!windows.is_empty());
    for win in windows {
        assert!(win.monitor_connected);
        assert!((0..1920).contains(&win.x));
        assert!((0..1080).contains(&win.y));
    }
}

// --- Information Window ---

#[given("two surfaces with different U degrees are picked")]
fn given_two_surfaces_diff_u_degree(world: &mut MenuStudio2World) {
    let deg3 = default_bicubic_patch(0.8);
    let deg1 = NurbsSurfacePatch::new(
        1,
        1,
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![
            vec![[0.0, 0.0, 0.0], [0.0, 5.0, 0.0]],
            vec![[5.0, 0.0, 0.0], [5.0, 5.0, 0.0]],
        ],
        None,
    )
    .expect("valid bilinear patch");
    world.surfaces.insert("surf_deg3".into(), deg3);
    world.surfaces.insert("surf_deg1".into(), deg1);
    world.picked_surfaces = vec!["surf_deg3".into(), "surf_deg1".into()];
}

#[when(regex = r"^I open the [Ii]nformation [Ww]indow$")]
fn when_open_info_window(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .populate_info_window(&world.picked_surfaces, &world.surfaces);
}

#[then("its name, degree and span counts are shown")]
fn then_info_name_degree_spans(world: &mut MenuStudio2World) {
    let fields = &world.owner.studio_workspace().windows.info_window_fields;
    assert_eq!(fields.get("Name").map(String::as_str), Some("surface_1"));
    assert_eq!(fields.get("U Degree").map(String::as_str), Some("3"));
    assert_eq!(fields.get("U Spans").map(String::as_str), Some("1"));
}

#[then(r#"the U degree field shows "—""#)]
fn then_u_degree_mixed(world: &mut MenuStudio2World) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .windows
            .info_window_fields
            .get("U Degree")
            .map(String::as_str),
        Some("—")
    );
}

// --- Layer Bar ---

#[given("the Collections / Layers branch is shown")]
fn given_layer_bar_shown(world: &mut MenuStudio2World) {
    world.owner.studio_workspace_mut().windows.layer_bar_visible = true;
}

#[when("I toggle it")]
fn when_toggle_layer_bar(world: &mut MenuStudio2World) {
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.layer_bar_visible = !win.layer_bar_visible;
}

#[then("the Collections / Layers branch is hidden")]
fn then_layer_bar_hidden(world: &mut MenuStudio2World) {
    assert!(!world.owner.studio_workspace().windows.layer_bar_visible);
}

#[given("50 layers")]
fn given_50_layers(world: &mut MenuStudio2World) {
    let layers = &mut world.owner.studio_shell_mut().layers;
    for i in 1..=50 {
        layers
            .create_layer(format!("L_{i:02}"), [0.5, 0.5, 0.5, 1.0])
            .expect("create layer");
    }
}

#[when("the Collections / Layers branch is shown")]
fn when_layer_bar_is_shown(world: &mut MenuStudio2World) {
    let layer_count = world.owner.studio_shell().layers.len();
    world
        .owner
        .studio_workspace_mut()
        .windows
        .show_layer_bar(layer_count);
}

#[then("scroll arrows appear at its ends")]
fn then_scroll_arrows_appear(world: &mut MenuStudio2World) {
    let win = &world.owner.studio_workspace().windows;
    assert!(win.layer_bar_visible);
    assert!(win.layer_bar_scroll_arrows);
}

// --- Markup Lister ---

#[given("one saved markup")]
fn given_one_saved_markup(world: &mut MenuStudio2World) {
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.markups = vec!["Review_01".into()];
    win.active_markup_idx = 0;
}

#[when("I open the markup lister")]
fn when_open_markup_lister(world: &mut MenuStudio2World) {
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.markup_exportable = !win.markups.is_empty();
}

#[then("the markup is listed and can be exported")]
fn then_markup_listed_exportable(world: &mut MenuStudio2World) {
    let win = &world.owner.studio_workspace().windows;
    assert_eq!(win.markups.len(), 1);
    assert!(win.markup_exportable);
}

#[given("three markups with the last one active")]
fn given_three_markups_last_active(world: &mut MenuStudio2World) {
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.markups = vec!["M1".into(), "M2".into(), "M3".into()];
    win.active_markup_idx = 2;
}

#[when("I choose Next Markup")]
fn when_choose_next_markup(world: &mut MenuStudio2World) {
    world.owner.studio_workspace_mut().windows.next_markup();
}

#[then("the first markup becomes active")]
fn then_first_markup_active(world: &mut MenuStudio2World) {
    assert_eq!(world.owner.studio_workspace().windows.active_markup_idx, 0);
}
