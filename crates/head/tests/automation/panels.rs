// SPDX-License-Identifier: GPL-2.0-only
//! The table and the plot of an add-in in the real window (#4411).
use super::{
    ADDIN, STARTUP_LIMIT, Window,
    pictures::{Area, Pictures},
    wait_until_active,
};
use crate::compiler::WorkflowCompiler;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

fn rows(changed: &str) -> Value {
    let rows = (1..=6).map(|at| {
        let hertz = if at == 4 { changed } else { "42" };
        json!({"key": format!("m{at}"), "cells": [format!("Mode {at}"), hertz]})
    });
    rows.collect()
}

/// The two directions have the same limits, thus only the curve is different and not the axes.
fn chart(reversed: bool) -> Value {
    let x: Vec<f64> = (0..60).map(f64::from).collect();
    let mut y: Vec<f64> = x.iter().map(|at| (at / 8.).sin() * 10.).collect();
    if reversed {
        y.reverse();
    }
    json!({"title": "Response", "xAxis": {"label": "Time", "unit": "s"},
        "yAxis": {"label": "Force", "unit": "N"}, "allowExport": true,
        "series": [{"id": "a", "label": "Load", "kind": "line", "x": x, "y": y}]})
}

fn show_study(window: &mut Window) {
    let controls = json!([
        {"id": "note", "kind": 17, "title": "Solved", "text": "The study has 6 modes.", "calloutSeverity": 1},
        {"id": "modes", "kind": 14, "tableColumns": ["Mode", "Hz"], "tableRows": rows("42")},
        {"id": "chart", "kind": 19, "plot": chart(false)},
    ]);
    let panel = json!({"id": "fea", "title": "Study results", "visible": true, "dock": 2,
        "controls": controls});
    let args = json!({"window": panel});
    window.call("dockableWindows.set", args).unwrap();
}

/// The part of the picture that shows `control`: only this part can change with the control.
fn place_of(window: &mut Window, pictures: &Pictures, control: Value) -> Area {
    let before = pictures.take(window, "before.png");
    let args = json!({"windowId": "fea", "controls": [control]});
    window.call("dockableWindows.patchControls", args).unwrap();
    let after = pictures.take(window, "after.png");
    pictures.changed(&before, &after)
}

fn heard_values(window: &mut Window) -> Vec<Value> {
    let ask = json!({"id": ADDIN, "method": "events"});
    let mut heard = window.call("addins.callAutomation", ask).unwrap();
    let mut events = std::mem::take(heard["result"].as_array_mut().unwrap());
    events.retain(|event| event["type"] == "panel.valueChanged");
    events
}

fn wait_for_value(window: &mut Window) -> Value {
    let limit = Instant::now() + STARTUP_LIMIT;
    loop {
        if let Some(event) = heard_values(window).pop() {
            return event;
        }
        assert!(Instant::now() < limit, "no event of the click on the row");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn window_with_addin(folder: &std::path::Path) -> Window {
    let selected = folder.join("addins");
    std::fs::create_dir(&selected).unwrap();
    let compiler = WorkflowCompiler::new();
    let library = compiler.rust_workflow(&folder.join("workflow.opd"), false);
    std::fs::copy(library, selected.join("workflow.so")).unwrap();
    let mut window = Window::with_addins(&selected);
    wait_until_active(&mut window);
    window
}

#[test]
fn the_window_shows_the_table_and_the_plot_and_a_row_tells_its_key() {
    let folder = tempfile::tempdir().unwrap();
    let mut window = window_with_addin(folder.path());
    let pictures = Pictures::new(&mut window, folder.path());
    show_study(&mut window);
    let cell = place_of(
        &mut window,
        &pictures,
        json!({"id": "modes", "tableRows": rows("9876")}),
    );
    let plot = place_of(
        &mut window,
        &pictures,
        json!({"id": "chart", "plot": chart(true)}),
    );
    let [wide, high] = [plot[2] - plot[0], plot[3] - plot[1]];
    assert!(cell[3] - cell[1] < 20, "one cell of the table: {cell:?}");
    assert!(wide > 150 && high > 80, "the curve of the plot: {plot:?}");
    assert!(cell[3] < plot[1], "the table {cell:?} is above {plot:?}");
    assert!(
        plot[0] > pictures.width / 2,
        "docked at the right: {plot:?}"
    );
    if let Some(target) = std::env::var_os("OBK_PANEL_CAPTURE") {
        std::fs::copy(folder.path().join("after.png"), target).unwrap();
    }

    assert_eq!(heard_values(&mut window), [json!(null); 0]);
    let [x, y] = [(cell[0] + cell[2]) / 2, (cell[1] + cell[3]) / 2];
    let click = json!({"x": x, "y": y, "button": "left"});
    window.call("viewport.click", click).unwrap();
    let event = wait_for_value(&mut window);
    let named = ["windowId", "controlId", "value"].map(|name| event[name].as_str().unwrap());
    assert_eq!(named, ["fea", "modes", "m4"], "{event}");
}
