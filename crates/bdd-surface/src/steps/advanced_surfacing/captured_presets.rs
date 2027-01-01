// SPDX-License-Identifier: GPL-2.0-only
//! Two short forms of a captured list: switches that are all in one state, and a field with presets
//! (#4405).

use super::captured_panel::Captured;

const PRESETS: &str = ", with presets ";
const DEFAULT: &str = " (default)";

/// "Axis locks: X, Y and Z, all off" has three switches, and "Mouse Sensitivity 1, with presets 1
/// (default), 5 and 10" has a list. `None` for a text of another form.
///
/// # Example
/// `assert_eq!(short_form("Trim on"), None);`
pub(super) fn short_form(part: &str) -> Option<Vec<Captured>> {
    switches(part).or_else(|| presets(part))
}

fn names(list: &str) -> Vec<String> {
    let list = list.replace(" and ", ", ");
    list.split(", ").map(|name| name.trim().into()).collect()
}

fn switches(part: &str) -> Option<Vec<Captured>> {
    let (_, list) = part.split_once(": ")?;
    let on = list.strip_suffix(", all on").map(|list| (list, true));
    let (list, is_on) = on.or_else(|| Some((list.strip_suffix(", all off")?, false)))?;
    let switches = names(list).into_iter();
    Some(
        switches
            .map(|name| Captured::Switch { name, is_on })
            .collect(),
    )
}

/// The value before the presets and the marked preset must be the same.
fn presets(part: &str) -> Option<Vec<Captured>> {
    let (field, list) = part.split_once(PRESETS)?;
    let (name, value) = field.rsplit_once(' ')?;
    let listed = names(list);
    let marked = listed.iter().find_map(|name| name.strip_suffix(DEFAULT));
    let default = marked.filter(|marked| *marked == value)?.to_owned();
    let options = listed.iter().map(|name| name.replace(DEFAULT, ""));
    Some(vec![Captured::Choice {
        name: name.into(),
        options: options.collect(),
        default: Some(default),
        is_enabled: true,
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_in_one_state_are_read() {
        let read = short_form("Axis locks: X, Y and Z, all off").unwrap();
        let expected = ["X", "Y", "Z"].map(|name| Captured::Switch {
            name: name.into(),
            is_on: false,
        });
        assert_eq!(read, expected);
        assert_eq!(short_form("Fix Boundaries: on"), None);
    }

    #[test]
    fn presets_are_the_options_of_the_field() {
        let text = "Mouse Sensitivity 1, with presets 1 (default), 5, 10 and 50";
        let expected = Captured::Choice {
            name: "Mouse Sensitivity".into(),
            options: ["1", "5", "10", "50"].map(Into::into).into(),
            default: Some("1".into()),
            is_enabled: true,
        };
        assert_eq!(short_form(text), Some(vec![expected]));
        let other = "Mouse Sensitivity 5, with presets 1 (default) and 5";
        assert_eq!(short_form(other), None);
    }
}
