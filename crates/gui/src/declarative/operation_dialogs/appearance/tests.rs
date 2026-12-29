// SPDX-License-Identifier: GPL-2.0-only
//! A number keeps its unit, and a wheel moves it by the last digit (#4429).

use super::{number, picture_chooser::read_picture};
use oblikovati_command_core::SurfaceNumber;

fn number(value: f64, decimals: usize, unit: &'static str) -> SurfaceNumber {
    SurfaceNumber {
        value,
        least: 0.,
        most: 10_000.,
        decimals,
        unit,
    }
}

#[test]
fn a_length_can_have_its_own_unit() {
    let width = number(304.8, 2, "mm");
    assert_eq!(number::shown(&width), "304.80 mm");
    let inches = number::typed("6 in", &width).unwrap();
    assert_eq!(format!("{inches:.6}"), "152.400000");
    assert_eq!(number::typed("25", &width), Ok(25.));
    let cause = number::typed("6 deg", &width).unwrap_err();
    assert_eq!(cause, "\"6 deg\": expected a number in mm");
}

#[test]
fn an_angle_and_a_plain_number_refuse_other_words() {
    let turn = number(45., 2, "°");
    assert_eq!(number::shown(&turn), "45.00°");
    assert_eq!(number::typed("30 °", &turn), Ok(30.));
    assert!(number::typed("NaN", &number(1., 0, "")).is_err());
}

#[test]
fn one_turn_of_the_wheel_moves_three_last_digits() {
    let candle = number(1850., 2, "");
    let after = number::after_wheel(&candle, -1.);
    assert_eq!(format!("{after:.2}"), "1849.97");
}

#[test]
fn only_a_share_of_a_whole_has_a_slider() {
    let share = SurfaceNumber {
        most: 100.,
        ..number(50., 0, "")
    };
    assert!(number::is_share(&share));
    assert!(!number::is_share(&number(3., 0, "")));
}

#[test]
fn a_file_that_is_not_a_picture_is_refused_by_name() {
    let path = std::path::Path::new(file!());
    let cause = read_picture(path).unwrap_err();
    assert!(cause.contains("tests.rs") && cause.contains("PNG"));
}

#[test]
fn a_check_row_asks_only_when_it_changes_the_window() {
    use crate::{GuiAppearanceAction as Ask, GuiShellAction};
    assert_eq!(Ask::toggled(false, true), Some(Ask::OPEN));
    let close = GuiShellAction::Appearance(Ask::CloseBrowser);
    assert_eq!(Ask::toggled(true, false), Some(close));
    assert_eq!(Ask::toggled(true, true), None);
}

#[test]
fn browser_category_tree_deduplicates_and_filters_rows() {
    use super::{
        asset_display::{RowOrder, counted},
        browser::{matching_category, sort},
    };
    use oblikovati_command_core::AppearanceRow;
    let row = |id: &str, name: &str, category: &str| AppearanceRow {
        id: id.into(),
        name: name.into(),
        kind: "Metal".into(),
        category: category.into(),
        in_document: false,
        picture: Default::default(),
    };
    let rows = vec![
        row("a", "Brass Polished", "Brass"),
        row("b", "Brass Satin", "Brass"),
        row("c", "Aluminum 6061", "Aluminum"),
    ];
    let mut all: Vec<_> = rows.iter().rev().collect();
    let groups = counted(all.iter().map(|row| row.category.as_str()));
    assert_eq!(
        groups,
        [("Aluminum".to_owned(), 1), ("Brass".to_owned(), 2)]
    );
    sort(&mut all, RowOrder::Category);
    let ids: Vec<_> = all.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["c", "a", "b"]);
    assert_eq!(matching_category(&rows, "brass", "").len(), 2);
    assert_eq!(matching_category(&rows, "", "Aluminum").len(), 1);
    assert_eq!(matching_category(&rows, "brass", "Aluminum").len(), 0);
}

#[test]
fn material_editor_tracks_dirty_state_and_renders_all_tabs() {
    use super::material_editor::{MaterialEditorUi, MaterialTab, PhysicalBehavior};

    let mut editor = MaterialEditorUi::default();
    assert!(!editor.is_open());
    editor.open("generic", "Generic");
    assert!(editor.is_open());
    assert!(!editor.is_dirty());

    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 720.];
    ctx.fonts().build_rgba32_texture();

    for tab in MaterialTab::ALL {
        editor.tab = tab;
        let guard = crate::accessibility::begin_frame_capture();
        let ui = ctx.frame();
        editor.draw(ui);
        ctx.render();
        let widgets = crate::accessibility::finish_frame_capture(guard, [1.0, 1.0]);
        assert!(
            widgets.iter().any(|w| w.label == tab.label()),
            "expected tab {:?} in widgets",
            tab.label()
        );
    }

    if let Some(draft) = editor.draft.as_mut() {
        draft.comments = "Fixture comment".to_owned();
        draft.physical.behavior = PhysicalBehavior::Orthotropic;
    }
    assert!(editor.is_dirty());

    editor.tab = MaterialTab::Identity;
    let guard = crate::accessibility::begin_frame_capture();
    let ui = ctx.frame();
    editor.draw(ui);
    ctx.render();
    let widgets = crate::accessibility::finish_frame_capture(guard, [1.0, 1.0]);
    for expected in ["Name", "Comments", "Keywords", "OK", "Cancel", "Apply"] {
        assert!(
            widgets.iter().any(|w| w.label == expected),
            "expected Identity widget {expected:?} in {:?}",
            widgets.iter().map(|w| &w.label).collect::<Vec<_>>()
        );
    }

    editor.tab = MaterialTab::Physical;
    let guard = crate::accessibility::begin_frame_capture();
    let ui = ctx.frame();
    editor.draw(ui);
    ctx.render();
    let widgets = crate::accessibility::finish_frame_capture(guard, [1.0, 1.0]);
    for expected in [
        "Thermal Conductivity X",
        "Thermal Conductivity Y",
        "Thermal Expansion Z",
        "OK",
    ] {
        assert!(
            widgets.iter().any(|w| w.label == expected),
            "expected Physical widget {expected:?}"
        );
    }
}

/// Draw the body of the browser in a panel of this width; the result has the ends of the controls.
fn control_ends(width: f32) -> Vec<(String, [f32; 4])> {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 720.];
    ctx.fonts().build_rgba32_texture();
    let mut browser = super::browser::AppearanceBrowserUi::default();
    let (windows, shown) = (Default::default(), Default::default());
    let guard = crate::accessibility::begin_frame_capture();
    let ui = ctx.frame();
    let panel = ui
        .window("panel")
        .position([0.; 2], imgui::Condition::Always);
    panel
        .size([width, 600.], imgui::Condition::Always)
        .build(|| {
            browser.draw_browser_body(ui, &windows, &shown, Default::default(), &mut Vec::new());
        });
    ctx.render();
    let widgets = crate::accessibility::finish_frame_capture(guard, [1.0, 1.0]);
    widgets
        .into_iter()
        .map(|it| (it.label, it.bounds))
        .collect()
}

fn place_of(controls: &[(String, [f32; 4])], name: &str) -> [f32; 4] {
    let found = controls.iter().find(|it| it.0 == name);
    found
        .unwrap_or_else(|| panic!("{name}: expected it in {controls:?}"))
        .1
}

/// The search field and the list of libraries had a fixed width, thus a narrow dock cut the
/// controls after them (#4429).
#[test]
fn a_narrow_browser_keeps_its_controls_inside_and_the_categories_above_the_rows() {
    let _lease = crate::test_context::acquire();
    for width in [250., 370.] {
        let controls = control_ends(width);
        for name in [
            "Clear search",
            "Document Display",
            "Library Display",
            "Create Appearance",
            "Close Browser",
            "Library",
        ] {
            let end = place_of(&controls, name)[2];
            assert!(
                end <= width,
                "{name}: expected its end before {width}, got {end}"
            );
        }
        let library = place_of(&controls, "Library");
        let categories = place_of(&controls, "Categories");
        assert!(categories[1] >= library[3], "{library:?} {categories:?}");
    }
}
