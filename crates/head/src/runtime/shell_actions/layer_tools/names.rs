// SPDX-License-Identifier: GPL-2.0-only
//! The names of layers: the name of a copy, the duplicates of a layer, and the number of a layer.

use oblikovati_api::wire::BodyCollectionInfo;
use std::collections::BTreeMap;

/// "body#2" is the copy number 2 of "body". A name without a number is the original, number 1.
pub(super) fn original(name: &str) -> (&str, u64) {
    let split = name.rsplit_once('#');
    let split = split.and_then(|(base, number)| Some((base, number.parse().ok()?)));
    split
        .filter(|(base, _)| !base.is_empty())
        .unwrap_or((name, 1))
}

/// The first free name of a copy, from "body#2".
pub(super) fn copy_name(name: &str, is_used: impl Fn(&str) -> bool) -> String {
    let (base, _) = original(name);
    let mut names = (2..).map(|number: u64| format!("{base}#{number}"));
    names.find(|name| !is_used(name)).unwrap_or_default()
}

/// The layers that are copies of one original, the lowest number first, for each original name.
pub(super) fn duplicates(
    layers: &[BodyCollectionInfo],
) -> BTreeMap<&str, Vec<&BodyCollectionInfo>> {
    let mut sets = BTreeMap::<&str, Vec<&BodyCollectionInfo>>::new();
    for layer in layers {
        sets.entry(original(&layer.name).0).or_default().push(layer);
    }
    sets.retain(|_, set| set.len() > 1);
    for set in sets.values_mut() {
        set.sort_by_key(|layer| original(&layer.name).1);
    }
    sets
}

/// The number at the end of the name: 7 for "L7" and for "Layer07".
fn number(name: &str) -> Option<u64> {
    let text = name.trim_end_matches(|c: char| c.is_ascii_digit());
    name[text.len()..].parse().ok()
}

/// The identities of the layers with a number in the range. The two ends can have each sequence.
pub(super) fn in_range(layers: &[BodyCollectionInfo], [a, b]: [u64; 2]) -> Vec<String> {
    let range = a.min(b)..=a.max(b);
    let is_in =
        |layer: &&BodyCollectionInfo| number(&layer.name).is_some_and(|it| range.contains(&it));
    layers
        .iter()
        .filter(is_in)
        .map(|it| it.id.clone())
        .collect()
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
