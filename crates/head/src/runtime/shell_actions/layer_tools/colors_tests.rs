// SPDX-License-Identifier: GPL-2.0-only
//! The colors that Layer Set Colors gives.

use super::*;

#[test]
fn new_colors_differ_from_the_used_ones() {
    let first: Vec<Rgb> = new_colors(Vec::new()).take(40).collect();
    let mut distinct = first.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), first.len());
    let next = new_colors(vec![first[0]]).next();
    assert_eq!(next, Some(first[1]));
}

#[test]
fn a_typed_color_has_three_parts() {
    let typed = |text: &str| {
        let mut panel = color_panel(None);
        let control = &mut panel.sections[0].controls[1];
        if let PanelControlSpec::TextInput { value, .. } = control {
            *value = text.into();
        }
        typed_color(&panel)
    };
    assert_eq!(typed(" 0 0 255"), Ok([0, 0, 255]));
    assert!(typed("0 0 256").unwrap_err().contains("from 0 to 255"));
    assert!(typed("").is_err());
    assert_eq!(typed_color(&color_panel(Some([1, 2, 3]))), Ok([1, 2, 3]));
    assert_eq!(mode_of(&color_panel(Some([1, 2, 3]))), ONE);
}
