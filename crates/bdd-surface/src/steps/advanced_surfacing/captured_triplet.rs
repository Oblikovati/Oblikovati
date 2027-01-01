// SPDX-License-Identifier: GPL-2.0-only
//! The disabled fields of a captured panel that have one place each: three numbers (#4405).

use super::{captured_number::number, captured_panel::named};
use crate::a11y::A11yNode;

/// A disabled field and its three numbers.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Triplet {
    pub(super) name: String,
    pub(super) values: [f64; 3],
}

/// "Six greyed X/Y/Z triplets (mm) ...: A, B. Each defaults to 0.0, 0.0, 10.0." Each other line
/// gives an empty list.
pub(super) fn triplets(line: &str) -> Vec<Triplet> {
    let Some((head, rest)) = line.split_once(": ") else {
        return Vec::new();
    };
    let Some((names, defaults)) = rest.split_once(". Each defaults to ") else {
        return Vec::new();
    };
    if !head.contains("greyed X/Y/Z triplets") {
        return Vec::new();
    }
    let numbers = three(defaults).unwrap_or_else(|| panic!("{line:?}: expected three numbers"));
    let named = names.split(", ").map(|name| Triplet {
        name: name.trim().into(),
        values: numbers,
    });
    named.collect()
}

fn three(text: &str) -> Option<[f64; 3]> {
    let parts = text.trim_end_matches('.').split(", ");
    let numbers: Option<Vec<f64>> = parts.map(number).collect();
    numbers?.try_into().ok()
}

/// The field is absent, can be changed, or shows other numbers.
pub(super) fn triplet_difference(shown: &[A11yNode], wanted: &Triplet) -> Option<String> {
    let Triplet { name, values } = wanted;
    let Some(node) = named(shown, name) else {
        return Some(format!("{name:?}: expected {values:?}, found no field"));
    };
    if node.enabled {
        return Some(format!("{name:?}: expected a disabled field"));
    }
    (three(&node.value) != Some(*values))
        .then(|| format!("{name:?}: expected {values:?}, got {:?}", node.value))
}

#[cfg(test)]
#[path = "captured_triplet_tests.rs"]
mod tests;
