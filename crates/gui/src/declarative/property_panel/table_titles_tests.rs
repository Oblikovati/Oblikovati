// SPDX-License-Identifier: GPL-2.0-only
use super::title_text;

#[test]
fn only_the_sorted_title_has_a_sign() {
    let order = Some(("Max".to_owned(), true));
    assert_eq!(title_text("Max", &order), "Max -###title-Max");
    assert_eq!(title_text("Min", &order), "Min###title-Min");
    let first = Some(("Max".to_owned(), false));
    assert_eq!(title_text("Max", &first), "Max +###title-Max");
}
