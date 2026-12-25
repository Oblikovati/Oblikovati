// SPDX-License-Identifier: GPL-2.0-only
//! A client of `--automation-listen` on the real window.
use crate::{app_command::desktop_command, compiler::WorkflowCompiler};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    path::Path,
    process::{Child, Stdio},
    time::{Duration, Instant},
};

/// The running application; it stops with the test.
pub(crate) struct Window {
    process: Child,
    pub(crate) lines: BufReader<TcpStream>,
    /// The events that came before the answer of a call.
    events: Vec<Value>,
    _profile: tempfile::TempDir,
}

impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

impl Window {
    pub(crate) fn open() -> Self {
        Self::with_addins(Path::new("/absent-add-ins"))
    }

    fn with_addins(directory: &Path) -> Self {
        let profile = tempfile::tempdir().unwrap();
        let mut process = desktop_command(profile.path())
            .args(["--automation-listen", "127.0.0.1:0"])
            .env("OBK_ADDINS_DIR", directory)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut first = String::new();
        let output = process.stdout.take().unwrap();
        BufReader::new(output).read_line(&mut first).unwrap();
        let address = first.trim().strip_prefix("OBK_AUTOMATION_ADDR=").unwrap();
        let lines = BufReader::new(TcpStream::connect(address).unwrap());
        Self {
            process,
            lines,
            events: Vec::new(),
            _profile: profile,
        }
    }

    pub(crate) fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let request = json!({"id": 7, "method": method, "params": params});
        writeln!(self.lines.get_mut(), "{request}").unwrap();
        let mut reply = self.next_line();
        while !reply["event"].is_null() {
            self.events.push(reply["event"].take());
            reply = self.next_line();
        }
        match reply["error"].as_str() {
            Some(cause) => Err(cause.to_owned()),
            None => Ok(reply["ok"].take()),
        }
    }

    fn next_line(&mut self) -> Value {
        let mut line = String::new();
        self.lines.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }
}

/// Two captures of one program must show the state at their own time (#4308).
#[test]
fn a_program_captures_each_change_of_the_window() {
    let folder = tempfile::tempdir().unwrap();
    let [empty, block] = ["empty.png", "block.png"].map(|name| folder.path().join(name));
    let source = format!(
        r#"
        oblikovati.call("documents.create", {{type = "part", name = "Captured"}})
        oblikovati.call("viewport.capture", {{path = {empty:?}}})
        oblikovati.call("brep.createPrimitive", {{kind = "block", min = {{0,0,0}}, max = {{4,4,4}}}})
        oblikovati.call("viewport.capture", {{path = {block:?}}})
        print(#oblikovati.call("addins.list", {{}}).addIns)
        "#
    );
    let mut window = Window::open();
    let reply = window.call("scripts.run", json!({"source": source, "wallMs": 60000}));
    let reply = reply.unwrap();
    assert!(reply["error"].is_null(), "{reply}");
    assert_ne!(std::fs::read(empty).unwrap(), std::fs::read(block).unwrap());
}

/// The pixels of one capture of the real window.
pub(crate) fn capture(window: &mut Window, path: &Path) -> Vec<u8> {
    let ask = json!({"path": path});
    window.call("viewport.capture", ask).unwrap();
    let file = std::fs::File::open(path).unwrap();
    let mut picture = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .unwrap();
    let mut bytes = vec![0; picture.output_buffer_size().unwrap()];
    let size = picture.next_frame(&mut bytes).unwrap().buffer_size();
    bytes.truncate(size);
    bytes
}

/// A window of an add-in with a table and a chart is a part of the picture (#4411).
#[test]
fn the_window_draws_the_panel_of_an_addin() {
    let folder = tempfile::tempdir().unwrap();
    let mut window = Window::open();
    let before = capture(&mut window, &folder.path().join("before.png"));
    let rows: Vec<_> = (1..=6)
        .map(|at| json!({"key": format!("m{at}"), "cells": [format!("Mode {at}"), format!("{}", at * 42)]}))
        .collect();
    let x: Vec<f64> = (0..60).map(f64::from).collect();
    let y: Vec<f64> = x.iter().map(|at| (at / 8.).sin() * 10.).collect();
    let chart = json!({"title": "Response", "xAxis": {"label": "Time", "unit": "s"},
        "yAxis": {"label": "Force", "unit": "N"}, "allowExport": true,
        "series": [{"id": "a", "label": "Load", "kind": "line", "x": x, "y": y}]});
    let controls = json!([
        {"id": "note", "kind": 17, "title": "Solved", "text": "The study has 6 modes.", "calloutSeverity": 1},
        {"id": "modes", "kind": 14, "tableColumns": ["Mode", "Hz"], "tableRows": rows},
        {"id": "chart", "kind": 19, "plot": chart},
    ]);
    let panel = json!({"id": "fea", "title": "Study results", "visible": true, "dock": 2, "controls": controls});
    window
        .call("dockableWindows.set", json!({"window": panel}))
        .unwrap();
    let target = std::env::var_os("OBK_PANEL_CAPTURE").map(std::path::PathBuf::from);
    let after = target.unwrap_or_else(|| folder.path().join("after.png"));
    capture(&mut window, &after);
    let after = capture(&mut window, &after);
    let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    let part = before.len() / 20;
    assert!(
        changed > part,
        "{changed} changed bytes, expected more than {part}"
    );
}

/// A result mesh with its legend is a part of the picture, and a pick finds it (#4389).
#[test]
fn the_window_draws_and_picks_client_graphics() {
    let folder = tempfile::tempdir().unwrap();
    let mut window = Window::open();
    let part = json!({"type": "part", "name": "Study"});
    window.call("documents.create", part).unwrap();
    let before = capture(&mut window, &folder.path().join("before.png"));
    let corners = [-4, -3, 0, 4, -3, 0, 4, 3, 0, -4, 3, 0];
    let mesh = json!({"kind": "triangles", "coordinates": corners, "indices": [0, 1, 2, 0, 2, 3],
        "scalars": [0, 80, 250, 120], "mapperName": "stress"});
    let legend = json!({"id": "s", "title": "Stress", "unit": "MPa", "min": 0, "max": 250,
        "mapperName": "stress", "showPeak": true, "peakValue": 250});
    let mapper = json!({"values": [0, 250], "colors": [0, 0, 1, 1, 1, 0, 0, 1]});
    let view = json!({"eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5});
    let nodes = json!([{"id": "mesh", "selectable": true, "primitives": [mesh]}]);
    let calls = [
        (
            "clientGraphics.registerColorMapper",
            json!({"name": "stress", "mapper": mapper}),
        ),
        (
            "clientGraphics.set",
            json!({"clientId": "fea", "nodes": nodes}),
        ),
        ("clientGraphics.setLegend", json!({"legend": legend})),
        ("view.setCamera", view),
    ];
    for (method, request) in calls {
        window.call(method, request).unwrap();
    }
    let listed = window.call("clientGraphics.list", json!({})).unwrap();
    assert!(listed.to_string().contains("fea"), "{listed}");
    let target = std::env::var_os("OBK_GRAPHICS_CAPTURE").map(std::path::PathBuf::from);
    let after = target.unwrap_or_else(|| folder.path().join("after.png"));
    capture(&mut window, &after);
    let after = capture(&mut window, &after);
    let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    let part = before.len() / 20;
    assert!(
        changed > part,
        "{changed} changed bytes, expected more than {part}"
    );
    pick_the_mesh(&mut window);
}

fn pick_the_mesh(window: &mut Window) {
    let pick = json!({"pickId": "probe", "accepts": ["clientGraphics"]});
    window.call("interaction.beginPick", pick).unwrap();
    let click = json!({"x": 700, "y": 450, "button": "left"});
    window.call("viewport.click", click).unwrap();
    let mut line = String::new();
    window.lines.read_line(&mut line).unwrap();
    for text in ["viewport.picked", "probe", "fea", "mesh"] {
        assert!(line.contains(text), "{text}: {line}");
    }
}

/// Each display mode, light, and shadow of the API changes the picture (#4423).
#[test]
fn the_window_shows_the_display_modes_and_the_shadows() {
    let folder = tempfile::tempdir().unwrap();
    let target = std::env::var_os("OBK_LOOK_CAPTURE").map(std::path::PathBuf::from);
    let folder = target.as_deref().unwrap_or(folder.path());
    let mut window = Window::open();
    let part = json!({"type": "part", "name": "Look"});
    window.call("documents.create", part).unwrap();
    for (min, max) in [([-5, -5, -1], [5, 5, 0]), ([-1, -1, 2], [1, 1, 4])] {
        let block = json!({"kind": "block", "min": min, "max": max});
        let handle = window.call("brep.createPrimitive", block).unwrap()["handle"].take();
        let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
        window.call("features.add", base).unwrap();
    }
    let view = json!({"eye": [14, -16, 18], "target": [0, 0, 1], "up": [0, 0, 1], "fov": 0.7});
    window.call("view.setCamera", view).unwrap();
    let modes = window.call("view.listDisplayModes", json!({})).unwrap();
    let mut pictures = Vec::new();
    for mode in modes["modes"].as_array().unwrap() {
        let set = json!({"mode": mode["mode"]});
        window.call("view.setDisplayMode", set).unwrap();
        let name = mode["name"].as_str().unwrap().replace(' ', "_");
        capture(&mut window, &folder.join("settle.png"));
        pictures.push((
            name.clone(),
            capture(&mut window, &folder.join(name + ".png")),
        ));
    }
    let sun = json!({"name": "Sun"});
    window.call("lighting.setStyle", sun).unwrap();
    capture(&mut window, &folder.join("settle.png"));
    pictures.push(("Sun".into(), capture(&mut window, &folder.join("Sun.png"))));
    for (at, (name, picture)) in pictures.iter().enumerate() {
        let same = pictures[..at].iter().find(|(_, other)| other == picture);
        assert!(
            same.is_none(),
            "{name} looks like {:?}",
            same.map(|it| &it.0)
        );
    }
}

const ADDIN: &str = "typed-rust-fixture";
/// The load and the activation save and open documents.
const STARTUP_LIMIT: Duration = Duration::from_secs(60);

/// The entry of the fixture in the catalog, when the window has loaded it.
fn fixture(window: &mut Window) -> Option<Value> {
    let listed = window.call("addins.list", json!({})).unwrap();
    let entries = listed["addIns"].as_array().unwrap();
    entries.iter().find(|entry| entry["id"] == ADDIN).cloned()
}

fn wait_until_active(window: &mut Window) {
    let limit = Instant::now() + STARTUP_LIMIT;
    while fixture(window).is_none_or(|entry| entry["activated"] != true) {
        assert!(Instant::now() < limit, "the add-in did not become active");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The activation of the fixture calls the desktop, thus the window must serve these calls while
/// the client waits (#4308).
#[test]
fn a_client_controls_a_native_addin() {
    let folder = tempfile::tempdir().unwrap();
    let selected = folder.path().join("addins");
    std::fs::create_dir(&selected).unwrap();
    let saved = folder.path().join("workflow.opd");
    let compiler = WorkflowCompiler::new();
    let library = compiler.rust_workflow(&saved, false);
    std::fs::copy(library, selected.join("workflow.so")).unwrap();
    let mut window = Window::with_addins(&selected);
    wait_until_active(&mut window);
    // A client that connects before the end of the startup hears it too.
    window.events.clear();

    let this = || json!({"id": ADDIN});
    let ask = json!({"id": ADDIN, "method": "report"});
    let report = window.call("addins.callAutomation", ask).unwrap();
    assert!(
        report["result"]["created"].is_object() || report["result"]["created"].is_number(),
        "{report}"
    );

    hear_a_command(&mut window);

    let source = format!(
        r#"
        local reply = oblikovati.call("addins.callAutomation", {{id = "{ADDIN}", method = "parameter"}})
        print(reply.result ~= nil)
        "#
    );
    let program = window.call("scripts.run", json!({"source": source}));
    let program = program.unwrap();
    assert_eq!(program["output"], "true\n", "{program}");

    let ask = json!({"id": ADDIN, "method": "window"});
    window.call("addins.callAutomation", ask).unwrap();
    assert_eq!(windows_of(&mut window), ["own"]);
    assert_eq!(
        window.call("addins.deactivate", this()).unwrap()["ok"],
        true
    );
    let told =
        |activated: bool| json!({"type": "addins.changed", "id": ADDIN, "activated": activated});
    assert_eq!(window.events.pop(), Some(told(false)));
    let left = windows_of(&mut window);
    assert_eq!(left, [""; 0], "the window goes away with its add-in");
    assert_eq!(fixture(&mut window).unwrap()["activated"], false);
    std::fs::remove_file(&saved).unwrap();
    assert_eq!(window.call("addins.activate", this()).unwrap()["ok"], true);
    assert!(saved.is_file(), "the activation runs the add-in again");
    assert_eq!(window.events.pop(), Some(told(true)));

    let demand = json!({"id": ADDIN, "loadBehavior": 1});
    window.call("addins.setLoadBehavior", demand).unwrap();
    assert_eq!(fixture(&mut window).unwrap()["loadBehavior"], 1);
    refuse_wrong_controls(&mut window);
}

fn windows_of(window: &mut Window) -> Vec<String> {
    let listed = window.call("dockableWindows.list", json!({})).unwrap();
    let windows = listed["windows"].as_array().cloned().unwrap_or_default();
    let ids = windows
        .iter()
        .map(|one| one["id"].as_str().unwrap().to_owned());
    ids.collect()
}

/// An add-in does its work when its command starts, thus it must get the event (#4387).
fn hear_a_command(window: &mut Window) {
    let command = json!({"id": "Acme.Hole", "displayName": "Acme Hole", "enabled": true});
    window.call("commands.create", command).unwrap();
    let run = json!({"id": "Acme.Hole"});
    window.call("commands.execute", run).unwrap();
    let limit = Instant::now() + STARTUP_LIMIT;
    let started = json!({"type": "command.started", "command": "Acme.Hole"});
    loop {
        let ask = json!({"id": ADDIN, "method": "events"});
        let heard = window.call("addins.callAutomation", ask).unwrap();
        let heard = heard["result"].as_array().unwrap().clone();
        if heard.contains(&started) {
            return;
        }
        assert!(Instant::now() < limit, "no {started} in {heard:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn refuse_wrong_controls(window: &mut Window) {
    let absent = window
        .call("addins.activate", json!({"id": "absent"}))
        .unwrap_err();
    assert_eq!(
        window.events,
        [json!(null); 0],
        "a failed start has no event"
    );
    assert!(absent.contains("absent"), "{absent}");
    let wrong = json!({"id": ADDIN, "loadBehavior": 99});
    let wrong = window.call("addins.setLoadBehavior", wrong).unwrap_err();
    assert!(wrong.contains("99"), "{wrong}");
    // A program sees the state after its own control, not the state at its start.
    let source = format!(
        r#"
        oblikovati.call("addins.deactivate", {{id = "{ADDIN}"}})
        print(oblikovati.call("addins.get", {{id = "{ADDIN}"}}).activated)
        "#
    );
    let program = window.call("scripts.run", json!({"source": source}));
    assert_eq!(program.unwrap()["output"], "false\n");
}
