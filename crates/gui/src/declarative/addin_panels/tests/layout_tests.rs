// SPDX-License-Identifier: GPL-2.0-only
//! The parts of the panels that need no window: the grid, the chart axes, and the values.

use super::{
    super::{
        canvas::scalar_cells,
        grid_layout::{place_cells, track_widths},
        inputs::{on_step, outside_range, stepped_value},
        plot::tick_text,
        plot_scale::{plot_csv, plot_scales, thin_line},
        readouts::filled_part,
        text_drafts::TextDrafts,
    },
    panel_window::control,
};
use std::boxed::Box;

use oblikovati_api::{
    types::*,
    wire::{PanelCanvas2DSpec, PanelControlSpec, PanelPlotSpec, PlotSeriesSpec},
};
use oblikovati_command_core::AddInControlId;

fn track(kind: GridTrackKind, value: f64) -> GridTrack {
    GridTrack {
        kind,
        value,
        ..Default::default()
    }
}

#[test]
fn a_grid_gives_the_rest_of_the_width_to_the_fractions() {
    let mut tracks = [
        track(GRID_TRACK_FIXED, 50.),
        track(GRID_TRACK_AUTO, 0.),
        track(GRID_TRACK_FRACTION, 1.),
        track(GRID_TRACK_FRACTION, 3.),
    ];
    let texts = [0., 30., 0., 0.];
    let widths = track_widths(&tracks, &texts, 330., 10.);
    assert_eq!(widths, [50., 30., 55., 165.]);
    tracks[3].max_px = 100.;
    tracks[0].min_px = 60.;
    let widths = track_widths(&tracks, &texts, 330., 10.);
    assert_eq!((widths[0], widths[3]), (60., 100.));
    assert_eq!(track_widths(&[], &[0.], 330., 10.), [330.]);
}

fn at(col: i64, row: i64, col_span: i64) -> Option<Box<GridCell>> {
    Some(Box::new(GridCell {
        col,
        row,
        col_span,
        ..Default::default()
    }))
}

#[test]
fn a_child_without_a_cell_goes_into_the_next_free_cell() {
    let mut children = vec![control(PANEL_LABEL, "", ""); 5];
    children[0].cell = at(1, 0, 1);
    children[1].cell = at(0, 1, 2);
    children[4].visible = Some(Box::new(false));
    let cells = place_cells(&children, 2);
    let places: Vec<_> = cells
        .iter()
        .map(|one| (one.child, one.row, one.column))
        .collect();
    assert_eq!(places, [(2, 0, 0), (0, 0, 1), (1, 1, 0), (3, 2, 0)]);
    assert_eq!(cells[2].columns, 2);
    // A cell outside of the grid stays in the last column.
    children[0].cell = at(9, 0, 9);
    assert_eq!(place_cells(&children, 2)[1].columns, 1);
}

fn series(kind: PlotSeriesKind, x: &[f64], y: &[f64]) -> PlotSeriesSpec {
    PlotSeriesSpec {
        id: "s".into(),
        kind,
        x: Some(x.to_vec()),
        y: Some(y.to_vec()),
        ..Default::default()
    }
}

#[test]
fn the_axes_hold_the_data_and_the_declared_limits() {
    let mut plot = PanelPlotSpec {
        series: Some(vec![series(PLOT_SERIES_BAR, &[1., 3.], &[20., 40.])]),
        ..Default::default()
    };
    let [x, y] = plot_scales(&plot);
    assert_eq!((x.low, x.high), (1., 3.));
    assert_eq!((y.low, y.high), (0., 40.), "a bar starts at zero");
    assert_eq!(y.ticks(5), [0., 10., 20., 30., 40.]);
    plot.y_axis.scale = PLOT_SCALE_LOG10;
    plot.y_axis.min = Some(Box::new(1.));
    plot.y_axis.max = Some(Box::new(1000.));
    let [_, y] = plot_scales(&plot);
    assert_eq!(y.part(0.), None, "zero has no logarithm");
    assert!((y.part(10.).unwrap() - 1. / 3.).abs() < 1e-6);
    assert_eq!(y.ticks(5).len(), 4);
}

#[test]
fn a_chart_without_a_range_still_has_axes() {
    let mut plot = PanelPlotSpec::default();
    assert_eq!(plot_scales(&plot)[0].part(0.5), Some(0.5));
    plot.series = Some(vec![series(PLOT_SERIES_LINE, &[7.], &[7.])]);
    assert_eq!(plot_scales(&plot)[1].part(7.), Some(0.5));
}

#[test]
fn a_long_line_keeps_its_peaks() {
    let mut points: Vec<_> = (0..10_000).map(|at| [at as f32 / 100., 5.]).collect();
    points[4_321][1] = 90.;
    let thin = thin_line(points, 100);
    assert!(thin.len() <= 400, "{}", thin.len());
    assert!(thin.iter().any(|point| point[1] == 90.));
    let short = vec![[0., 1.], [1., 2.]];
    assert_eq!(thin_line(short.clone(), 100), short);
}

#[test]
fn the_copied_data_has_one_row_for_each_point() {
    let mut line = series(PLOT_SERIES_LINE, &[1., 2.], &[3.5, 4.]);
    line.label = "Load \"A\"".into();
    let plot = PanelPlotSpec {
        series: Some(vec![line]),
        ..Default::default()
    };
    let rows = "\"Load \"\"A\"\"\",1,3.5,,\n\"Load \"\"A\"\"\",2,4,,\n";
    assert_eq!(plot_csv(&plot), format!("series,x,y,yLow,yHigh\n{rows}"));
}

fn stepper(value: &str) -> PanelControlSpec {
    PanelControlSpec {
        min: 0.,
        max: 1.,
        step: 0.1,
        value: value.into(),
        ..Default::default()
    }
}

#[test]
fn a_step_keeps_the_unit_and_the_range() {
    assert_eq!(stepped_value(&stepper("0.2 mm"), 1.).unwrap(), "0.3 mm");
    assert_eq!(stepped_value(&stepper("0.95"), 1.).unwrap(), "1");
    assert_eq!(stepped_value(&stepper("d0 * 2"), 1.), None);
    assert_eq!(on_step(&stepper(""), 0.3301), 0.3);
    assert!(outside_range(&stepper(""), "2"));
    assert!(!outside_range(&stepper(""), "d0 * 2"));
    assert!(!outside_range(&PanelControlSpec::default(), "2"));
}

#[test]
fn a_progress_bar_without_an_end_moves() {
    assert_eq!(filled_part(0.25, 9.), [0., 0.25]);
    assert_eq!(filled_part(3., 9.), [0., 1.]);
    assert_ne!(filled_part(-1., 0.5), filled_part(-1., 0.8));
}

#[test]
fn an_axis_number_is_short() {
    let texts = [0.30000000000000004, 1500., 2.5e7, 0.].map(tick_text);
    assert_eq!(texts, ["0.3", "1500", "2.5e7", "0"]);
}

#[test]
fn a_draft_stays_until_the_addin_changes_the_value() {
    let at = AddInControlId {
        panel: "win".into(),
        control: "name".into(),
    };
    let mut drafts = TextDrafts::default();
    drafts.text(&at, "old").push('!');
    assert_eq!(drafts.text(&at, "old"), "old!");
    assert_eq!(drafts.text(&at, "new"), "new");
    drafts.text(&at, "new").push('!');
    drafts.keep_panels(|_| false);
    assert_eq!(drafts.text(&at, "new"), "new");
}

#[test]
fn a_large_picture_shows_samples_of_all_its_parts() {
    let scalars = (0..200 * 2).map(|at| if at % 200 < 100 { 0. } else { 1. });
    let canvas = PanelCanvas2DSpec {
        width: 200,
        height: 2,
        scalars: Some(scalars.collect()),
        ..Default::default()
    };
    let cells = scalar_cells(&canvas, (0., 1.));
    assert_eq!((cells.columns, cells.colors.len()), (96, 192));
    assert_ne!(cells.colors[0], cells.colors[95]);
}
