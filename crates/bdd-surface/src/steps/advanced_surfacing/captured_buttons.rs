// SPDX-License-Identifier: GPL-2.0-only
//! The names in a captured list of buttons or of switches (#4405).
use crate::a11y::A11yNode;

/// The captured words for the button that accepts the panel and leaves it open.
const APPLY_WORDS: &str = "Apply and create new";
/// The name of this button in the window.
const APPLY: &str = "Apply";

/// The Quick Access Toolbar also has this button, before all panels.
const UNDO: &str = "Undo";

/// The controls that can be the button `name` of a panel. For Undo they start after the button of
/// the Quick Access Toolbar, which is disabled when no step can be undone.
pub(super) fn after_toolbar<'a>(shown: &'a [A11yNode], name: &str) -> &'a [A11yNode] {
    let in_toolbar = shown.iter().position(|node| node.name == UNDO);
    match in_toolbar {
        Some(at) if name == UNDO => &shown[at + 1..],
        _ => shown,
    }
}

/// The names of a list such as "Curves, Shells, Meshes."
pub(super) fn listed_names(list: &str) -> impl Iterator<Item = String> {
    let names = list.trim().trim_end_matches('.').split(',');
    let names = names.map(str::trim).filter(|name| !name.is_empty());
    names.map(Into::into)
}

/// The names of a list such as "Reset, Unpick (greyed) and Next". A sentence after the list, such
/// as "A Close button appears at the bottom-right of the viewport", has one more button. A sentence
/// of another form is an error.
pub(super) fn button_names(text: &str) -> Result<Vec<String>, &str> {
    let (list, sentence) = text.split_once(". A ").unwrap_or((text, ""));
    // The words of one button are not two buttons.
    let list = list.replace(APPLY_WORDS, APPLY).replace(" and ", ", ");
    let mut names: Vec<String> = listed_names(&list).collect();
    if !sentence.is_empty() {
        let (name, _) = sentence.split_once(" button appears").ok_or(sentence)?;
        names.push(name.into());
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_after_the_list_has_one_more_button() {
        let read = button_names("Reset, Clear. A Close button appears at the bottom-right.");
        assert_eq!(read.unwrap(), ["Reset", "Clear", "Close"]);
        let read = button_names("OK, Apply and create new, Unpick (greyed) and Next.");
        assert_eq!(read.unwrap(), ["OK", "Apply", "Unpick (greyed)", "Next"]);
        assert_eq!(button_names("Reset. A hint."), Err("hint."));
    }
}
