// SPDX-License-Identifier: GPL-2.0-only
//! The names of copies: "c1#2" is the first copy of "c1".
use crate::document::PartDocument;
use std::collections::BTreeSet;

const FIRST_COPY: u32 = 2;

/// The names that a new copy cannot have.
#[derive(Default)]
pub(super) struct CopyNames(BTreeSet<String>);

impl CopyNames {
    pub(super) fn of(doc: &PartDocument) -> Self {
        let features = doc.features().features().iter();
        Self(features.map(|it| it.name().to_owned()).collect())
    }

    /// The name `source` itself when it is free; else that of the next copy.
    pub(super) fn first_or_next(&mut self, source: &str) -> String {
        match self.0.insert(source.to_owned()) {
            true => source.to_owned(),
            false => self.next(source),
        }
    }

    /// The name of the next copy of `source`. A copy of a copy has the name of the first source.
    pub(super) fn next(&mut self, source: &str) -> String {
        let base = first_source(source);
        let mut names = (FIRST_COPY..).map(|number| format!("{base}#{number}"));
        let free = names.find(|name| !self.0.contains(name));
        let name = free.unwrap_or_else(|| base.to_owned());
        self.0.insert(name.clone());
        name
    }
}

fn first_source(name: &str) -> &str {
    match name.rsplit_once('#') {
        Some((base, number)) if !base.is_empty() && number.parse::<u32>().is_ok() => base,
        _ => name,
    }
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
