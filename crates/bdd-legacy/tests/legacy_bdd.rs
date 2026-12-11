// SPDX-License-Identifier: GPL-2.0-only
//! Retired legacy BDD target: all seven areas (`drawing`, `assembly`, `sketch3d`,
//! `advanced-surfacing`, `solid-model`, `sketch`, `application`) now run exclusively in
//! strict black-box `crates/bdd`. This empty shell is scheduled for deletion in Wave 8 (#4308).

#[test]
fn legacy_bdd_suites_are_retired_to_black_box_bdd_crate() {
    // All 30,000+ compiled Cucumber step bindings now live in `crates/bdd` (#4301-#4307).
}
