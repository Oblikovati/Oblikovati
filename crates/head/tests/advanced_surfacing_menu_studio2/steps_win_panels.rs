// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Deviation Table, Gather Floating Windows,
//! Information Window, Layer Bar, and Markup Lister.

use super::world::{FloatingWindowState, MenuStudio2World, default_bicubic_patch, default_curve};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::locators::measure_curve_to_curve_deviation;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;

// --- Deviation Table ---

#[given("three deviation locators")]
fn given_three_deviation_locators(world: &mut MenuStudio2World) {
    let base = default_curve(0.0, 0.0);
    for (idx, offset) in [0.05, 0.12, 0.25].iter().enumerate() {
        let other = default_curve(0.0, *offset);
        let report = measure_curve_to_curve_deviation(&base, &other, 16, 0.1)
            .expect("curve deviation report");
        world
            .deviation_reports
            .push((format!("DevLoc_{}", idx + 1), report));
    }
}

#[when("I open the deviation table")]
fn when_open_deviation_table(world: &mut MenuStudio2World) {
    world.deviation_table_rows = world
        .deviation_reports
        .iter()
        .map(|(name, rep)| (name.clone(), rep.max_distance))
        .collect();
}

#[then("their measured deviations are listed")]
fn then_measured_deviations_listed(world: &mut MenuStudio2World) {
    assert_eq!(world.deviation_table_rows.len(), 3);
    assert!(
        world
            .deviation_table_rows
            .iter()
            .all(|(_, max_dev)| *max_dev > 0.0)
    );
}

#[given("a deviation locator with values from 0 to 0.2 mm")]
fn given_deviation_locator_range(world: &mut MenuStudio2World) {
    world.deviation_comb_colors = vec![
        ("green", 0.02),
        ("green", 0.08),
        ("red", 0.15),
        ("red", 0.20),
    ];
}

#[when(regex = r"^I set Max Display Threshold to ([0-9.]+)$")]
fn when_set_max_display_threshold(world: &mut MenuStudio2World, threshold: f64) {
    world.max_display_threshold_mm = Some(threshold);
    for (color, val) in &mut world.deviation_comb_colors {
        if *val > threshold {
            *color = "grey";
        }
    }
}

#[then(regex = r"^the comb segments above ([0-9.]+) are drawn grey$")]
fn then_comb_segments_grey(world: &mut MenuStudio2World, threshold: f64) {
    let above: Vec<_> = world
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
    world.floating_windows = vec![FloatingWindowState {
        x: 3200,
        y: -400,
        monitor_connected: true,
    }];
}

#[given("a floating lister on a disconnected second monitor")]
fn given_lister_disconnected_monitor(world: &mut MenuStudio2World) {
    world.floating_windows = vec![FloatingWindowState {
        x: 2560,
        y: 120,
        monitor_connected: false,
    }];
}

#[when(regex = r"^I gather (?:floating )?windows$")]
fn when_gather_windows(world: &mut MenuStudio2World) {
    for win in &mut world.floating_windows {
        if !win.monitor_connected || win.x < 0 || win.x >= 1920 || win.y < 0 || win.y >= 1080 {
            win.x = 80;
            win.y = 80;
            win.monitor_connected = true;
        }
    }
}

#[then(regex = r"^the (?:editor|lister) appears on the (?:current|main window's) screen$")]
fn then_window_on_main_screen(world: &mut MenuStudio2World) {
    assert!(!world.floating_windows.is_empty());
    for win in &world.floating_windows {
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
    world.info_window_fields.clear();
    if world.picked_surfaces.len() == 1 {
        let name = &world.picked_surfaces[0];
        let patch = world.surfaces.get(name).expect("picked patch");
        let u_spans = patch.cv_grid.len() - patch.u_degree;
        let v_spans = patch.cv_grid[0].len() - patch.v_degree;
        world.info_window_fields.insert("Name".into(), name.clone());
        world
            .info_window_fields
            .insert("U Degree".into(), patch.u_degree.to_string());
        world
            .info_window_fields
            .insert("V Degree".into(), patch.v_degree.to_string());
        world
            .info_window_fields
            .insert("U Spans".into(), u_spans.to_string());
        world
            .info_window_fields
            .insert("V Spans".into(), v_spans.to_string());
    } else if world.picked_surfaces.len() > 1 {
        let degrees: Vec<usize> = world
            .picked_surfaces
            .iter()
            .filter_map(|n| world.surfaces.get(n).map(|p| p.u_degree))
            .collect();
        let all_same = degrees.windows(2).all(|w| w[0] == w[1]);
        world.info_window_fields.insert(
            "U Degree".into(),
            if all_same {
                degrees[0].to_string()
            } else {
                "—".into()
            },
        );
    }
}

#[then("its name, degree and span counts are shown")]
fn then_info_name_degree_spans(world: &mut MenuStudio2World) {
    assert_eq!(
        world.info_window_fields.get("Name").map(String::as_str),
        Some("surface_1")
    );
    assert_eq!(
        world.info_window_fields.get("U Degree").map(String::as_str),
        Some("3")
    );
    assert_eq!(
        world.info_window_fields.get("U Spans").map(String::as_str),
        Some("1")
    );
}

#[then(r#"the U degree field shows "—""#)]
fn then_u_degree_mixed(world: &mut MenuStudio2World) {
    assert_eq!(
        world.info_window_fields.get("U Degree").map(String::as_str),
        Some("—")
    );
}

// --- Layer Bar ---

#[given("the layer bar is shown")]
fn given_layer_bar_shown(world: &mut MenuStudio2World) {
    world.layer_bar_visible = true;
}

#[when("I toggle it")]
fn when_toggle_layer_bar(world: &mut MenuStudio2World) {
    world.layer_bar_visible = !world.layer_bar_visible;
}

#[then("the layer bar is hidden")]
fn then_layer_bar_hidden(world: &mut MenuStudio2World) {
    assert!(!world.layer_bar_visible);
}

#[given("50 layers")]
fn given_50_layers(world: &mut MenuStudio2World) {
    for i in 1..=50 {
        world
            .studio
            .layers
            .create_layer(format!("L_{i:02}"), [0.5, 0.5, 0.5, 1.0])
            .expect("create layer");
    }
}

#[when("the layer bar is shown")]
fn when_layer_bar_is_shown(world: &mut MenuStudio2World) {
    world.layer_bar_visible = true;
    world.layer_bar_scroll_arrows = world.studio.layers.len() > 12;
}

#[then("scroll arrows appear at its ends")]
fn then_scroll_arrows_appear(world: &mut MenuStudio2World) {
    assert!(world.layer_bar_visible);
    assert!(world.layer_bar_scroll_arrows);
}

// --- Markup Lister ---

#[given("one saved markup")]
fn given_one_saved_markup(world: &mut MenuStudio2World) {
    world.markups = vec!["Review_01".into()];
    world.active_markup_idx = 0;
}

#[when("I open the markup lister")]
fn when_open_markup_lister(world: &mut MenuStudio2World) {
    world.markup_exportable = !world.markups.is_empty();
}

#[then("the markup is listed and can be exported")]
fn then_markup_listed_exportable(world: &mut MenuStudio2World) {
    assert_eq!(world.markups.len(), 1);
    assert!(world.markup_exportable);
}

#[given("three markups with the last one active")]
fn given_three_markups_last_active(world: &mut MenuStudio2World) {
    world.markups = vec!["M1".into(), "M2".into(), "M3".into()];
    world.active_markup_idx = 2;
}

#[when("I choose Next Markup")]
fn when_choose_next_markup(world: &mut MenuStudio2World) {
    if !world.markups.is_empty() {
        world.active_markup_idx = (world.active_markup_idx + 1) % world.markups.len();
    }
}

#[then("the first markup becomes active")]
fn then_first_markup_active(world: &mut MenuStudio2World) {
    assert_eq!(world.active_markup_idx, 0);
}
