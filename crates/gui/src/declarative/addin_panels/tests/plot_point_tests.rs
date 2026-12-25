// SPDX-License-Identifier: GPL-2.0-only
//! Select the points of a chart (#4412).

use super::panel_window::{PanelWindow, control, value_of, window_specs};
use oblikovati_api::{
    types::{PANEL_PLOT, PLOT_SERIES_BAR, PLOT_SERIES_SCATTER, PlotSeriesKind},
    wire::{PanelControlSpec, PanelPlotSpec, PlotSeriesSpec},
};

fn series(id: &str, kind: PlotSeriesKind, y: [f64; 3], keys: [&str; 3]) -> PlotSeriesSpec {
    PlotSeriesSpec {
        id: id.into(),
        kind,
        x: Some(vec![1., 2., 3.]),
        y: Some(y.to_vec()),
        keys: Some(keys.map(String::from).to_vec()),
        ..Default::default()
    }
}

fn plot_of(value: &str, series: Vec<PlotSeriesSpec>) -> PanelControlSpec {
    let mut plot = control(PANEL_PLOT, "plot", "Designs");
    plot.value = value.into();
    plot.plot = Some(Box::new(PanelPlotSpec {
        series: Some(series),
        ..Default::default()
    }));
    plot
}

fn two_series(value: &str) -> PanelControlSpec {
    let first = series("mass", PLOT_SERIES_SCATTER, [1., 4., 9.], ["d1", "d2", ""]);
    let second = series(
        "cost",
        PLOT_SERIES_SCATTER,
        [8., 2., 5.],
        ["d1", "d3", "d4"],
    );
    plot_of(value, vec![first, second])
}

fn middle([left, top, right, bottom]: [f32; 4]) -> [f32; 2] {
    [(left + right) / 2., (top + bottom) / 2.]
}

#[test]
fn a_click_on_a_point_sends_its_key() {
    let mut window = PanelWindow::with_controls(vec![two_series("")]);
    let second = middle(window.widget("mass d2 (2, 4)").bounds);
    assert_eq!(window.click_at(second), [value_of("plot", "d2")]);
    let other = middle(window.widget("cost d3 (2, 2)").bounds);
    assert_eq!(window.click_at(other), [value_of("plot", "d3")]);
}

#[test]
fn an_empty_area_and_a_point_without_a_key_send_nothing() {
    let mut window = PanelWindow::with_controls(vec![two_series("")]);
    assert!(!window.has("mass  (3, 9)"));
    let [x, y] = middle(window.widget("mass d2 (2, 4)").bounds);
    assert_eq!(window.click_at([x + 40., y]), []);
}

#[test]
fn the_same_key_is_selected_in_each_series() {
    let mut window = PanelWindow::with_controls(vec![two_series("")]);
    let before = window.corners();
    window.show(window_specs(vec![two_series("d1")]));
    for (name, wanted) in [
        ("mass d1 (1, 1)", true),
        ("cost d1 (1, 8)", true),
        ("cost d4 (3, 5)", false),
    ] {
        assert_eq!(window.widget(name).checked, Some(wanted), "{name}");
    }
    assert!(
        window.corners() > before,
        "expected marks on the selected points"
    );
}

#[test]
fn a_click_in_the_middle_of_a_bar_selects_it() {
    let bars = series("modes", PLOT_SERIES_BAR, [4., 6., 8.], ["m1", "m2", "m3"]);
    let mut window = PanelWindow::with_controls(vec![plot_of("", vec![bars])]);
    let bar = window.widget("modes m3 (3, 8)").bounds;
    assert!(bar[3] - bar[1] > 40., "expected the full bar, got {bar:?}");
    assert_eq!(window.click_at(middle(bar)), [value_of("plot", "m3")]);
}
