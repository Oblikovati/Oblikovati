// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::application::file_system::FolderEntry;

const CTRL: SelectionKeys = SelectionKeys {
    ctrl: true,
    shift: false,
};
const SHIFT: SelectionKeys = SelectionKeys {
    ctrl: false,
    shift: true,
};

fn browser_of(names: &[&str]) -> FolderBrowser {
    let mut browser = FolderBrowser::default();
    let entry = |name: &&str| FolderEntry {
        name: (*name).into(),
        is_folder: !name.contains('.'),
        size: 1,
        modified: None,
    };
    browser.listing = Ok(names.iter().map(entry).collect());
    browser
}

fn click(browser: &mut FolderBrowser, name: &str, keys: SelectionKeys) -> Option<String> {
    browser.extend_selection(name, keys, FileFilter::Everything)
}

#[test]
fn control_adds_a_file_and_takes_it_away() {
    let mut browser = browser_of(&["a.odd", "b.odd", "c.opd"]);
    browser.select_file("a.odd");
    assert_eq!(click(&mut browser, "b.odd", CTRL), None);
    assert_eq!(browser.several_selected(), ["a.odd", "b.odd"]);
    assert_eq!(browser.selected_file(), None);
    let only = click(&mut browser, "a.odd", CTRL);
    assert_eq!(only.as_deref(), Some("b.odd"));
    assert_eq!(browser.selected_file(), Some("b.odd"));
    assert!(browser.several_selected().is_empty());
}

#[test]
fn control_on_the_first_file_chooses_only_that_file() {
    let mut browser = browser_of(&["old", "a.odd"]);
    browser.folder_highlight = Some("old".into());
    let only = click(&mut browser, "a.odd", CTRL);
    assert_eq!(only.as_deref(), Some("a.odd"));
    assert_eq!(browser.highlighted_folder(), None);
}

#[test]
fn shift_takes_the_files_between_the_two_clicks_without_folders() {
    let mut browser = browser_of(&["a.odd", "old", "b.odd", "c.odd", "d.odd"]);
    browser.select_file("c.odd");
    click(&mut browser, "a.odd", SHIFT);
    assert_eq!(browser.several_selected(), ["c.odd", "b.odd", "a.odd"]);
    click(&mut browser, "d.odd", SHIFT);
    assert_eq!(browser.several_selected(), ["c.odd", "d.odd"]);
}

#[test]
fn shift_without_a_first_file_chooses_one_file() {
    let mut browser = browser_of(&["a.odd", "b.odd"]);
    let only = click(&mut browser, "b.odd", SHIFT);
    assert_eq!(only.as_deref(), Some("b.odd"));
}

#[test]
fn only_a_key_makes_a_click_extend_the_selection() {
    assert!(CTRL.extends() && SHIFT.extends());
    assert!(!SelectionKeys::default().extends());
}
