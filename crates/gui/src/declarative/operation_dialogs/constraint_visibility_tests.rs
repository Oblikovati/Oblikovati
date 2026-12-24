// SPDX-License-Identifier: GPL-2.0-only
use super::{FILTERS, GuiConstraintFilters, filter_of};

#[test]
fn each_mark_of_a_3d_sketch_has_a_type_that_the_dialog_can_change() {
    let marks = [
        "C", "Fix", "Face", "Col", "=", "//", "Perp", "T", "G2", "X", "Y", "Z", "XY", "YZ", "XZ",
    ];
    for mark in marks {
        let available = FILTERS
            .iter()
            .any(|(name, on)| *on && *name == filter_of(mark));
        assert!(available, "{mark:?}");
        assert!(!GuiConstraintFilters::none().shows(mark), "{mark:?}");
    }
}

#[test]
fn one_hidden_type_leaves_the_others_visible() {
    let mut filters = GuiConstraintFilters::default();
    let place = FILTERS.iter().position(|(name, _)| *name == "Equal");
    filters.hidden[place.expect("Equal")] = true;
    assert!(!filters.shows("="));
    assert!(filters.shows("Perp") && filters.shows("X"));
}
