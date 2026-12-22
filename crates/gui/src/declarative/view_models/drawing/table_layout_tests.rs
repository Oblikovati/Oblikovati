// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for GUI general table sheet-space layout, wrapping, and rotation (#4308).

use super::{
    GuiDrawingGeneralTableDefinition, GuiDrawingTableLabel, GuiGeneralTableLayout,
    GuiTableAutoWrapMode, GuiTableDirection, GuiTableHeadingPlacement, GuiTableRowDefinition,
    GuiTableWrapDirection,
};

fn populated_table(rows: &[&[&str]]) -> GuiDrawingGeneralTableDefinition {
    let mut table = GuiDrawingGeneralTableDefinition::empty(
        "T1",
        [20.0, 200.0],
        rows.first().map_or(2, |r| r.len()),
        0,
    );
    for cells in rows {
        table.rows.push(GuiTableRowDefinition {
            cells: cells.iter().map(|s| (*s).into()).collect(),
            visible: true,
            ..GuiTableRowDefinition::default()
        });
    }
    table
}

fn texts(labels: &[GuiDrawingTableLabel]) -> Vec<&str> {
    labels.iter().map(|l| l.text.as_str()).collect()
}

fn sec_counts(layout: &GuiGeneralTableLayout) -> Vec<usize> {
    layout.sections.iter().map(|s| s.labels.len()).collect()
}

fn assert_pt_near(actual: [f64; 2], expected: [f64; 2]) {
    assert!(
        (actual[0] - expected[0]).abs() < 1e-6 && (actual[1] - expected[1]).abs() < 1e-6,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn general_table_layout_headings_direction_visibility_and_clamping() {
    let mut table = populated_table(&[&["A", "1"], &["B", "2"], &["C"]]);
    table.columns[0].width_mm = 2.0;
    table.columns[1].width_mm = 20.0;
    table.rows[1].visible = false;
    table.line_spacing = 0.1;

    let top = table.layout();
    assert_eq!(top.sections.len(), 1);
    assert_eq!(
        texts(&top.sections[0].labels),
        ["TABLE", "Column 1", "Column 2", "A", "1", "C", ""]
    );
    assert_pt_near(top.bounds_mm[0], [20.0, 200.0 - 4.0 * 3.5]);
    assert_pt_near(top.bounds_mm[1], [48.0, 200.0]);
    assert_pt_near(top.title_center_mm.unwrap(), [34.0, 200.0 - 1.75]);

    table.direction = GuiTableDirection::BottomUp;
    table.heading_placement = GuiTableHeadingPlacement::Bottom;
    table.line_spacing = 5.0;
    let bottom = table.layout();
    assert_eq!(
        texts(&bottom.sections[0].labels),
        ["C", "", "A", "1", "Column 1", "Column 2", "TABLE"]
    );
    assert_pt_near(bottom.title_center_mm.unwrap(), [34.0, 200.0 - 3.5 * 21.0]);

    table.heading_placement = GuiTableHeadingPlacement::None;
    table.show_title = false;
    let bare = table.layout();
    assert!(bare.title_center_mm.is_none() && bare.sections[0].title_rect.is_none());
    assert_eq!(texts(&bare.sections[0].labels), ["C", "", "A", "1"]);
}

#[test]
fn general_table_layout_wrapping_and_rotations() {
    let mut table = populated_table(&[&["1"], &["2"], &["3"], &["4"], &["5"]]);
    table.columns[0].width_mm = 20.0;
    table.show_title = false;
    table.heading_placement = GuiTableHeadingPlacement::None;

    table.auto_wrap_enabled = true;
    table.auto_wrap_mode = GuiTableAutoWrapMode::MaximumRows;
    table.auto_wrap_count = 2;
    assert_eq!(sec_counts(&table.layout()), [2, 2, 1]);

    table.auto_wrap_mode = GuiTableAutoWrapMode::NumberOfSections;
    table.wrap_direction = GuiTableWrapDirection::Left;
    assert_eq!(sec_counts(&table.layout()), [3, 2]);

    table.rows[0].wrap_at_row = true;
    table.rows[3].wrap_at_row = true;
    assert_eq!(sec_counts(&table.layout()), [3, 2]);

    let mut rot_tbl = populated_table(&[&["X"]]);
    rot_tbl.origin_mm = [100.0, 100.0];
    rot_tbl.columns[0].width_mm = 30.0;
    for (deg, swap) in [(90, true), (180, false), (270, true), (-90, true)] {
        rot_tbl.rotation_deg = deg;
        let rot = rot_tbl.layout();
        let expected = if swap { [7.0, 30.0] } else { [30.0, 7.0] };
        assert_pt_near(rot.sections[0].labels[1].cell_size, expected);
    }
}
