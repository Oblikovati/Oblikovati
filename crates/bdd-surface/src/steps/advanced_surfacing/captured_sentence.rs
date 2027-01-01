// SPDX-License-Identifier: GPL-2.0-only
//! The sentences of a captured panel that tell about more than one control (#4405).

use super::captured_panel::Captured;

/// "The note 'Text' greys out A and B" has the text and two disabled controls.
///
/// # Example
/// `let read = greyed_by_note("The note 'Wait' greys out Radius and Angle");`
pub(super) fn greyed_by_note(line: &str) -> Option<Vec<Captured>> {
    let (text, rest) = line
        .strip_prefix("The note '")?
        .split_once("' greys out ")?;
    let names = rest.trim_end_matches('.').split(" and ");
    let controls = names.map(|name| Captured::Control {
        name: name.trim().into(),
        is_enabled: false,
    });
    let text = Captured::Text(text.into());
    Some([text].into_iter().chain(controls).collect())
}

/// "Custom off. Sizes: A 1" has two parts. The point of a short word, such as "Max.", is not an end.
///
/// # Example
/// `assert_eq!(sentences("Custom off. Sizes: A 1"), ["Custom off", "Sizes: A 1"]);`
pub(super) fn sentences(line: &str) -> Vec<&str> {
    let ends = [" off. ", " on. "].into_iter().filter_map(|end| {
        let at = line.find(end)? + end.len();
        let (next, _) = line[at..].split_once(": ")?;
        let is_group = next.split_whitespace().count() == 1;
        is_group.then_some(at)
    });
    match ends.min() {
        Some(at) => vec![line[..at].trim_end().trim_end_matches('.'), &line[at..]],
        None => vec![line],
    }
}

/// "Name (check) off" without the word for the check box. Other parentheses before a state are in
/// the name, such as in "Axis of From (object) on".
///
/// # Example
/// `assert_eq!(without_inner_remark("Border (check) off"), "Border off");`
pub(super) fn without_inner_remark(text: &str) -> String {
    text.replacen(" (check) ", " ", 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_greys_each_control_after_it() {
        let read = greyed_by_note("The note 'Wait' greys out Radius and Angle").unwrap();
        let control = |name: &str| Captured::Control {
            name: name.into(),
            is_enabled: false,
        };
        let expected = [
            Captured::Text("Wait".into()),
            control("Radius"),
            control("Angle"),
        ];
        assert_eq!(read, expected);
        assert_eq!(greyed_by_note("Radius (greyed)"), None);
    }

    #[test]
    fn only_a_state_before_a_group_ends_a_sentence() {
        let line = "Custom off. Sizes: Max. Gap 0.01 mm";
        assert_eq!(sentences(line), ["Custom off", "Sizes: Max. Gap 0.01 mm"]);
        for line in ["Short on. It stops", "Max. Gap: 1 mm"] {
            assert_eq!(sentences(line), [line]);
        }
    }

    #[test]
    fn only_the_word_for_the_check_box_is_no_part_of_the_name() {
        assert_eq!(without_inner_remark("Border (check) off"), "Border off");
        for text in ["Border off (greyed)", "Axis of From (object) on"] {
            assert_eq!(without_inner_remark(text), text);
        }
    }
}
