// SPDX-License-Identifier: GPL-2.0-only
//! Each kind of control is in the window, and a click on it tells the add-in.

use super::panel_window::{PanelWindow, control, value_of};
use crate::DeclarativeGuiEvent;
use oblikovati_api::{types::*, wire::*};
use oblikovati_command_core::{AddInControlId, AddInPanelEvent};
use std::boxed::Box;

fn with_options(kind: PanelControlKind, id: &str, text: &str) -> PanelControlSpec {
    PanelControlSpec {
        options: Some(vec!["Steel".into(), "Brass".into()]),
        value: "Steel".into(),
        ..control(kind, id, text)
    }
}

#[test]
fn a_button_starts_its_command_and_a_check_box_sends_its_state() {
    let mut run = control(PANEL_BUTTON, "run", "Run study");
    run.command_id = "Acme.Run".into();
    let mut window = PanelWindow::with_controls(vec![run, control(PANEL_CHECK_BOX, "on", "Fine")]);
    let started = DeclarativeGuiEvent::ExecuteCommand("Acme.Run".into());
    assert_eq!(window.click("Run study"), [started]);
    assert_eq!(window.click("Fine"), [value_of("on", "true")]);
}

#[test]
fn a_disabled_control_does_nothing_and_a_hidden_one_is_not_there() {
    let mut off = control(PANEL_CHECK_BOX, "off", "Off");
    off.enabled = Some(Box::new(false));
    let mut hidden = control(PANEL_CHECK_BOX, "hidden", "Hidden");
    hidden.visible = Some(Box::new(false));
    let mut window = PanelWindow::with_controls(vec![off, hidden]);
    assert_eq!(window.click("Off"), []);
    assert!(!window.has("Hidden"));
}

#[test]
fn typed_text_goes_to_the_addin() {
    let mut window = PanelWindow::with_controls(vec![control(PANEL_TEXT_BOX, "name", "Name")]);
    window.click("Name");
    assert_eq!(window.type_text("A7"), [value_of("name", "A7")]);
}

#[test]
fn a_number_outside_the_range_stays_in_the_window() {
    let mut load = control(PANEL_VALUE_EDITOR, "load", "Load");
    (load.max, load.unit) = (50., "N".into());
    let mut window = PanelWindow::with_controls(vec![load]);
    assert!(window.has("Load [N]"));
    window.click("Load");
    assert_eq!(window.type_text("99"), []);
    assert!(window.has("Expected a value from 0 to 50."));
}

#[test]
fn a_step_button_changes_the_number() {
    let mut count = control(PANEL_VALUE_EDITOR, "count", "Count");
    (count.value, count.step) = ("4".into(), 2.);
    let mut window = PanelWindow::with_controls(vec![count]);
    assert_eq!(window.click("+"), [value_of("count", "6")]);
}

#[test]
fn each_list_of_options_sends_the_chosen_one() {
    let kinds = [
        (PANEL_SEGMENTED, "Brass"),
        (PANEL_DROPDOWN, "Material"),
        (PANEL_COMBO_BOX, "Material list"),
    ];
    for (kind, field) in kinds {
        let options = with_options(kind, "material", "Material");
        let mut window = PanelWindow::with_controls(vec![options]);
        let mut sent = window.click(field);
        if kind != PANEL_SEGMENTED {
            assert_eq!(sent, [], "{field} only opens its list");
            sent = window.click("Brass");
        }
        assert_eq!(sent, [value_of("material", "Brass")], "{field}");
    }
}

#[test]
fn a_slider_sends_a_value_on_its_step() {
    let mut size = control(PANEL_SLIDER, "size", "Size");
    (size.max, size.step, size.value) = (10., 5., "0".into());
    let mut window = PanelWindow::with_controls(vec![size]);
    let sent = window.click("Size");
    assert_eq!(sent.first(), Some(&value_of("size", "5")), "{sent:?}");
}

fn row(key: &str, cells: [&str; 2]) -> TableRow {
    TableRow {
        key: key.into(),
        cells: Some(cells.map(String::from).to_vec()),
    }
}

#[test]
fn a_table_shows_its_cells_and_sends_the_key_of_a_row() {
    let mut table = control(PANEL_TABLE, "modes", "");
    table.table_columns = Some(vec!["Mode".into(), "Hz".into()]);
    let rows = (0..5000).map(|at| row(&format!("m{at}"), [&format!("Mode {at}"), "50"]));
    table.table_rows = Some(rows.collect());
    let mut window = PanelWindow::with_controls(vec![table]);
    // The middle of the row is the border of the columns, thus the click goes to its start.
    let [left, top, ..] = window.widget("Mode 2").bounds;
    let sent = window.click_at([left + 10., top + 6.]);
    assert_eq!(sent, [value_of("modes", "m2")]);
    assert!(window.has("50"));
    assert!(!window.has("Mode 4999"), "only the visible rows are drawn");
}

#[test]
fn a_tree_sends_the_node_and_opens_the_declared_one() {
    let child = TreeNode {
        id: "a1".into(),
        label: "Child".into(),
        ..Default::default()
    };
    let mut tree = control(PANEL_TREE, "tree", "");
    tree.nodes = Some(vec![TreeNode {
        id: "a".into(),
        label: "Root".into(),
        expanded: true,
        children: Some(vec![child]),
    }]);
    let mut window = PanelWindow::with_controls(vec![tree]);
    assert_eq!(window.click("Child"), [value_of("tree", "a1")]);
}

#[test]
fn a_reference_list_adds_removes_and_clears() {
    let mut faces = control(PANEL_REFERENCE_LIST, "faces", "Faces");
    faces.rows = Some(vec![PanelReferenceRow {
        ref_: "face/1".into(),
        label: "Top".into(),
    }]);
    let mut window = PanelWindow::with_controls(vec![faces]);
    let at = || AddInControlId {
        panel: "win".into(),
        control: "faces".into(),
    };
    let reference = "face/1".into();
    let answers = [
        (
            "Remove Top",
            AddInPanelEvent::ReferenceRemoved {
                at: at(),
                reference,
            },
        ),
        (
            "Add from selection",
            AddInPanelEvent::SelectionAdded { at: at() },
        ),
        ("Clear", AddInPanelEvent::ReferencesCleared { at: at() }),
    ];
    for (label, answer) in answers {
        assert_eq!(
            window.click(label),
            [DeclarativeGuiEvent::AddInPanel(answer)]
        );
    }
}

#[test]
fn the_containers_show_their_children() {
    let mut inside = control(PANEL_GROUP, "group", "");
    inside.title = "Loads".into();
    inside.children = Some(vec![control(PANEL_LABEL, "", "In a group")]);
    let mut section = control(PANEL_ACCORDION, "section", "");
    (section.title, section.collapsed) = ("More".into(), true);
    section.children = Some(vec![control(PANEL_LABEL, "", "In a section")]);
    let mut grid = control(PANEL_GRID, "grid", "");
    grid.columns = Some(vec![GridTrack::default(); 2]);
    grid.children = Some(vec![
        control(PANEL_LABEL, "", "Left"),
        control(PANEL_LABEL, "", "Right"),
    ]);
    let mut window = PanelWindow::with_controls(vec![inside, section, grid]);
    assert!(window.has("Loads") && window.has("In a group"));
    assert!(!window.has("In a section"));
    window.click("More");
    assert!(window.has("In a section"));
    let [left, right] = ["Left", "Right"].map(|label| window.widget(label).bounds);
    assert!(
        left[0] < right[0] && left[1] == right[1],
        "{left:?} {right:?}"
    );
}

#[test]
fn a_tab_shows_its_own_page() {
    let page = |title: &str, text: &str| PanelControlSpec {
        title: title.into(),
        children: Some(vec![control(PANEL_LABEL, "", text)]),
        ..control(PANEL_GROUP, title, "")
    };
    let mut tabs = control(PANEL_TABS, "tabs", "");
    tabs.children = Some(vec![page("Mesh", "Size 2 mm"), page("Loads", "Force 5 N")]);
    let mut window = PanelWindow::with_controls(vec![tabs]);
    assert!(window.has("Size 2 mm") && !window.has("Force 5 N"));
    window.click("Loads");
    assert!(window.has("Force 5 N") && !window.has("Size 2 mm"));
}

#[test]
fn the_readouts_show_their_values() {
    let mut mass = control(PANEL_READOUT, "mass", "Mass");
    (mass.value, mass.unit) = ("12.5".into(), "kg".into());
    let mut note = control(PANEL_CALLOUT, "note", "The mesh is coarse.");
    (note.title, note.callout_severity) = ("Check".into(), CALLOUT_WARNING);
    let mut log = control(PANEL_LOG_VIEW, "log", "");
    log.log_lines = Some(vec![LogLineSpec {
        text: "Solved".into(),
        timestamp: "10:15".into(),
        severity: SEVERITY_ERROR,
    }]);
    let mut done = control(PANEL_PROGRESS_BAR, "done", "");
    done.progress = 0.4;
    let mut wrong = control(PANEL_LABEL, "", "Name");
    wrong.validation_text = "The name is empty.".into();
    let mut window = PanelWindow::with_controls(vec![mass, note, log, done, wrong]);
    for text in [
        "12.5 kg",
        "Check",
        "The mesh is coarse.",
        "10:15  Solved",
        "40 %",
    ] {
        assert!(window.has(text), "{text}");
    }
    assert!(window.has("The name is empty."));
}

fn plot_of(kind: PlotSeriesKind) -> PanelControlSpec {
    let numbers = |scale: f64| Some((1..50).map(|at| f64::from(at) * scale).collect());
    let mut plot = control(PANEL_PLOT, "plot", "");
    plot.plot = Some(Box::new(PanelPlotSpec {
        title: format!("Chart of {}", kind.0),
        allow_export: true,
        series: Some(vec![PlotSeriesSpec {
            id: "s".into(),
            label: format!("Series {}", kind.0),
            kind,
            x: numbers(1.),
            y: numbers(2.),
            y_low: numbers(1.),
            y_high: numbers(3.),
            ..Default::default()
        }]),
        reference_lines: Some(vec![PlotReferenceLine {
            axis: "y".into(),
            value: 30.,
            label: "Limit".into(),
        }]),
        ..Default::default()
    }));
    plot
}

#[test]
fn each_kind_of_series_draws_its_own_picture() {
    let kinds = [
        PLOT_SERIES_LINE,
        PLOT_SERIES_SCATTER,
        PLOT_SERIES_STEP,
        PLOT_SERIES_BAR,
        PLOT_SERIES_ERROR_BAND,
    ];
    let mut window = PanelWindow::with_controls(Vec::new());
    let mut sizes = std::collections::BTreeSet::new();
    for kind in kinds.clone() {
        let name = kind.0.clone();
        window.show(super::panel_window::window_specs(vec![plot_of(kind)]));
        assert!(window.has(&format!("Chart Chart of {name}")));
        assert!(window.has(&format!("Series {name}")) && window.has("Copy data"));
        sizes.insert(window.corners());
    }
    assert_eq!(sizes.len(), kinds.len(), "{sizes:?}");
}

const DIAGRAM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50">
<rect id="bore" x="50" y="0" width="50" height="50" fill="#ff0000"/></svg>"##;

fn canvas(kind: Canvas2DKind, change: impl FnOnce(&mut PanelCanvas2DSpec)) -> PanelControlSpec {
    let mut spec = PanelCanvas2DSpec {
        kind: kind.clone(),
        ..Default::default()
    };
    change(&mut spec);
    let mut canvas = control(PANEL_CANVAS2_D, &kind.0, &kind.0);
    canvas.canvas = Some(Box::new(spec));
    canvas
}

#[test]
fn a_canvas_shows_a_raster_and_a_diagram() {
    let raster = canvas(CANVAS2_D_SCALAR_GRID, |spec| {
        (spec.width, spec.height, spec.unit) = (2, 2, "MPa".into());
        spec.scalars = Some(vec![0., 1., 2., 8.]);
    });
    let diagram = canvas(CANVAS2_D_SCHEMATIC_SVG, |spec| spec.svg = DIAGRAM.into());
    let broken = canvas(CANVAS2_D_SCHEMATIC_SVG, |spec| spec.svg = "<svg".into());
    let mut window = PanelWindow::with_controls(vec![raster, diagram]);
    assert!(window.has("0 to 8 MPa"));
    assert!(window.has(&format!("Picture {}", CANVAS2_D_SCHEMATIC_SVG.0)));
    window.show(super::panel_window::window_specs(vec![broken]));
    assert!(!window.has(&format!("Picture {}", CANVAS2_D_SCHEMATIC_SVG.0)));
}

#[test]
fn a_field_in_use_marks_its_part_of_the_diagram() {
    let part = crate::icons::raster::SvgPicture::part(DIAGRAM, "bore");
    assert_eq!(part, Some([0.5, 0., 1., 1.]));
    let mut diagram = canvas(CANVAS2_D_SCHEMATIC_SVG, |spec| spec.svg = DIAGRAM.into());
    diagram.canvas.as_mut().unwrap().hotspots = Some(vec![CanvasCalloutHotspot {
        parameter_id: "bore_size".into(),
        element_id: "bore".into(),
    }]);
    let field = control(PANEL_TEXT_BOX, "bore_size", "Bore");
    let mut window = PanelWindow::with_controls(vec![field, diagram]);
    let bore = window.widget("Bore").bounds;
    let before = window.corners();
    window.click_at([bore[0] + 5., bore[1] + 5.]);
    assert!(window.corners() > before);
}
