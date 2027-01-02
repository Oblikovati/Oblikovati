// SPDX-License-Identifier: GPL-2.0-only
//! The tables of a panel that scrolls: the list of the irregular members of a pattern (#4432).
use super::{full_test_panel_spec, *};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};

fn note(id: String, text: &str) -> PanelControlSpec {
    let text = text.into();
    PanelControlSpec::Note { id, text }
}

fn member_table(id: &str, rows: usize) -> PanelControlSpec {
    let row = |at: usize| {
        let cells = ["> 1 Member", "3 mm"];
        let cells = cells.iter().enumerate();
        let cells = cells.map(|(column, text)| note(format!("{id}/{at}/{column}"), text));
        (format!("{id}/{at}"), cells.collect())
    };
    PanelControlSpec::Table {
        id: id.into(),
        columns: vec!["Members".into(), "Value".into()],
        rows: (0..rows).map(row).collect(),
        row_actions: vec!["Edit".into(), "Remove".into()],
    }
}

/// Two sections with `above` boxes over a table each.
fn two_tables(above: usize, rows: [usize; 2]) -> PropertyPanelSpec {
    let mut spec = full_test_panel_spec();
    spec.has_small_tables = true;
    let section = |at: usize| {
        let boxes = (0..above).map(|n| PanelControlSpec::Toggle {
            id: format!("box{at}-{n}"),
            label: format!("Box {at} {n}"),
            checked: false,
        });
        PanelSection {
            id: format!("direction{at}"),
            title: format!("Direction {at}"),
            collapsed: false,
            controls: boxes
                .chain([member_table(&format!("list{at}"), rows[at])])
                .collect(),
        }
    };
    spec.sections = (0..2).map(section).collect();
    spec
}

fn draw(panel: &mut GenericPropertyPanel, ctx: &mut imgui::Context) {
    let mut events = Vec::new();
    panel.draw(ctx.frame(), None, &mut events);
    let _ = ctx.render();
}

/// A reopened panel stopped the application: "Only call EndTable() if BeginTable() returns true".
#[test]
fn a_reopened_panel_draws_its_tables_at_each_scroll_position() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1440., 900.];
    ctx.fonts().build_rgba32_texture();
    let mut panel = GenericPropertyPanel::default();
    for above in 0..14 {
        for rows in [[0, 0], [1, 0], [0, 1], [1, 1], [3, 2]] {
            panel.open(two_tables(above, rows));
            for wheel in [0., 0., -1., -1., -1., 1., -9.] {
                let window = [100., 200.];
                ctx.io_mut().mouse_pos = window;
                ctx.io_mut().mouse_wheel = wheel;
                draw(&mut panel, &mut ctx);
            }
            let changed = panel.edit_field("list0", PanelValue::Selection(Vec::new()));
            assert!(changed.is_none() || panel.is_open());
            panel.close();
            draw(&mut panel, &mut ctx);
        }
    }
}

/// A panel with one row, whose Pitch cell has the text "10 mm".
fn panel_with_a_cell(is_enabled: bool) -> GenericPropertyPanel {
    let cell = PanelControlSpec::TextInput {
        id: "row1_Pitch".into(),
        label: "Pitch".into(),
        value: "10 mm".into(),
        required: false,
    };
    let mut spec = full_test_panel_spec();
    spec.sections[0].controls = vec![PanelControlSpec::Table {
        id: "rows".into(),
        columns: vec!["Pitch".into()],
        rows: vec![("row1".into(), vec![cell])],
        row_actions: Vec::new(),
    }];
    if !is_enabled {
        spec.disabled_fields.insert("row1_Pitch".into());
    }
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    panel
}

/// A click on a title gives the table its name. A table without a sequence has only texts there.
#[test]
fn a_click_on_a_title_asks_for_a_sequence() {
    for is_sorted in [true, false] {
        let mut ctx = super::panel_tests::small_context();
        let mut panel = panel_with_a_cell(true);
        let mut spec = panel.active_spec().unwrap().clone();
        if is_sorted {
            spec.sorted_tables.insert("rows".into(), None);
        }
        panel.update_spec(spec);
        super::panel_tests::draw_once(&mut panel, &mut ctx);
        let shown = super::panel_tests::draw_once(&mut panel, &mut ctx);
        let title = shown
            .iter()
            .find(|it| it.label == "Pitch" && it.value.is_none());
        assert_eq!(title.is_some(), is_sorted);
        let Some([left, top, right, bottom]) = title.map(|it| it.bounds) else {
            continue;
        };
        ctx.io_mut().mouse_pos = [(left + right) / 2., (top + bottom) / 2.];
        let mut events = Vec::new();
        for is_down in [false, true, false] {
            ctx.io_mut().mouse_down[0] = is_down;
            panel.draw(ctx.frame(), None, &mut events);
            let _ = ctx.render();
        }
        let wanted = PropertyPanelEvent::FieldChanged {
            field_id: "rows".into(),
            value: PanelValue::Choice("Pitch".into()),
        };
        assert_eq!(events, [wanted]);
    }
}

/// A cell that the command does not use looked like the others (#4405).
#[test]
fn a_disabled_cell_tells_that_it_is_disabled() {
    for is_enabled in [true, false] {
        let mut ctx = super::panel_tests::small_context();
        let mut panel = panel_with_a_cell(is_enabled);
        super::panel_tests::draw_once(&mut panel, &mut ctx);
        let shown = super::panel_tests::draw_once(&mut panel, &mut ctx);
        let cell = shown.iter().find(|it| it.value.as_deref() == Some("10 mm"));
        assert_eq!(cell.expect("the cell").enabled, is_enabled);
    }
}

/// A typed cell went back to its earlier text, and the command did not get it (#4405).
#[test]
fn a_cell_keeps_its_new_text() {
    let mut panel = panel_with_a_cell(true);
    let typed = panel.edit_field("row1_Pitch", PanelValue::Text("5 mm".into()));
    assert!(typed.is_some());
    let PanelControlSpec::Table { rows, .. } =
        &panel.active_spec().unwrap().sections[0].controls[0]
    else {
        panic!("a table");
    };
    assert!(matches!(&rows[0].1[0], PanelControlSpec::TextInput { value, .. } if value == "5 mm"));
}
