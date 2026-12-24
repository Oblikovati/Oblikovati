// SPDX-License-Identifier: GPL-2.0-only
//! Each step of the pinned scenarios has one binding (#4429).

#![allow(unused_crate_dependencies)]

use oblikovati_bdd::{discover_features, evaluate_step_bindings, snapshot};
use std::collections::BTreeSet;

/// The steps that had no binding when this test was made. When you bind a step, remove its line.
const KNOWN_MISSING: &str = include_str!("pinned_step_bindings/known-missing.txt");

/// The length of the list. Decrease this number with the list; never increase it.
const MAX_KNOWN_MISSING: usize = 458;

#[test]
fn each_pinned_step_has_one_binding() {
    let root = snapshot::resolve_verified_root().expect("the pinned scenarios");
    let files = discover_features(&root.join("features")).expect("the pinned features");
    let summary = evaluate_step_bindings(&files).expect("the steps of the features");
    let known: BTreeSet<&str> = KNOWN_MISSING.lines().collect();
    let missing: BTreeSet<&str> = summary.unbound.iter().map(String::as_str).collect();
    let new: Vec<_> = missing.difference(&known).collect();
    let bound: Vec<_> = known.difference(&missing).collect();
    assert!(new.is_empty(), "steps without a binding: {new:#?}");
    assert!(
        bound.is_empty(),
        "remove these lines from the list: {bound:#?}"
    );
    assert!(
        summary.ambiguous.is_empty(),
        "more than one binding: {:#?}",
        summary.ambiguous
    );
    assert_eq!(known.len(), MAX_KNOWN_MISSING, "length of the list");
}
