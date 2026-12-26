// SPDX-License-Identifier: GPL-2.0-only
//! The names of the new files: a rule with tokens, and a number after a name that is not free.

use oblikovati_gui::GuiNameToken;

/// What the tokens of all rows have in common.
#[derive(Clone, Debug, Default)]
pub(super) struct NameFacts {
    pub(super) assembly: String,
    pub(super) project: String,
    pub(super) date: (i64, u32, u32),
}

/// What the tokens of one row stand for.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct RowFacts<'a> {
    pub(super) source: &'a str,
    pub(super) number: usize,
    /// The output file name, for the Display Name rule.
    pub(super) file: &'a str,
}

impl<'a> RowFacts<'a> {
    /// The facts before the row has an output file name.
    pub(super) const fn unnamed(source: &'a str, number: usize) -> Self {
        Self {
            source,
            number,
            file: "",
        }
    }
}

/// Write the value of each token into the rule; an unknown token stays.
pub(super) fn expanded(rule: &str, facts: &NameFacts, row: RowFacts<'_>) -> String {
    let tokens = GuiNameToken::FILE.into_iter();
    let all = tokens.chain([GuiNameToken::FileName]);
    // Only the rule can contain tokens, thus a value never becomes a part of a token.
    let mut parts = vec![(rule.trim().to_owned(), false)];
    for token in all {
        let mark = format!("<{}>", token.label());
        parts = split_at_token(parts, &mark, &value(token, facts, row));
    }
    parts.into_iter().map(|(text, _)| text).collect()
}

fn split_at_token(parts: Vec<(String, bool)>, mark: &str, value: &str) -> Vec<(String, bool)> {
    let mut found = Vec::new();
    for (text, is_value) in parts {
        if is_value {
            found.push((text, true));
            continue;
        }
        for (index, piece) in text.split(mark).enumerate() {
            if index > 0 {
                found.push((value.to_owned(), true));
            }
            found.push((piece.to_owned(), false));
        }
    }
    found
}

fn value(token: GuiNameToken, facts: &NameFacts, row: RowFacts<'_>) -> String {
    let (year, month, day) = facts.date;
    match token {
        GuiNameToken::AssemblyName => facts.assembly.clone(),
        GuiNameToken::Year => format!("{year:04}"),
        GuiNameToken::Month => format!("{month:02}"),
        GuiNameToken::Day => format!("{day:02}"),
        GuiNameToken::ProjectName => facts.project.clone(),
        GuiNameToken::SourceFileName => row.source.to_owned(),
        GuiNameToken::UniqueNumber => row.number.to_string(),
        GuiNameToken::FileName => row.file.to_owned(),
    }
}

/// The name, or the name with the first number that makes it free.
pub(super) fn free_name(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let numbered = (1_u64..).map(|number| format!("{name}{number}"));
    let mut names = std::iter::once(name.to_owned()).chain(numbered);
    names.find(|name| !is_taken(name)).unwrap_or_default()
}

/// A name that no file system refuses.
pub(super) fn require_file_name(name: &str) -> Result<(), String> {
    let is_bad = |it: char| it.is_control() || "/\\:*?\"<>|".contains(it);
    if !name.contains(is_bad) && !name.ends_with('.') {
        return Ok(());
    }
    Err(format!(
        "File Name {name:?}: expected a name without / \\ : * ? \" < > | and without a period at \
         its end"
    ))
}
