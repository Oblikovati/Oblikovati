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
