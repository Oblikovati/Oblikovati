// SPDX-License-Identifier: GPL-2.0-only
//! A list of settings that a step enters in the open panel of a tool, and that a later step finds
//! again in the Edit Feature panel. One list for the two makes sure that they agree (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel::{set_open_choice, show_field},
            tool_windows::{fill_field, set_checked},
        },
        expect,
        shell::live_controls::{click, still_control},
    },
    world::BddWorld,
};

/// One control of a panel with its value.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Setting {
    /// The option of a list.
    Choice(&'static str, &'static str),
    /// A check box that is on.
    On(&'static str),
    /// A number with its unit, if it has one.
    Size(&'static str, &'static str),
    /// A closed section, and a control in it.
    Section(&'static str, &'static str),
}

/// Enter each setting in the open panel, in the order of the list.
///
/// # Example
/// `enter_settings(world, &[Setting::On("Flip Tube"), Setting::Size("Length", "8 mm")]);`
pub(crate) fn enter_settings(world: &mut BddWorld, settings: &[Setting]) {
    for setting in settings {
        match *setting {
            Setting::Choice(field, option) => set_open_choice(world, field, option),
            Setting::On(field) => {
                show_field(world, field);
                set_checked(world, field, true);
            }
            Setting::Size(field, value) => {
                show_field(world, field);
                fill_field(world, field, value);
            }
            Setting::Section(title, control) => open_section(world, title, control),
        }
    }
}

/// The open panel shows each setting.
///
/// # Example
/// `assert_settings(world, &[Setting::Choice("Trim Type", "Automatic")]);`
pub(crate) fn assert_settings(world: &mut BddWorld, settings: &[Setting]) {
    for setting in settings {
        match *setting {
            Setting::Choice(field, option) => {
                show_field(world, field);
                expect::field_value(world, field, option);
            }
            Setting::On(field) => {
                show_field(world, field);
                expect::widget_checked(world, &[field], true);
            }
            Setting::Size(field, value) => assert_number(world, field, number_of(value)),
            Setting::Section(title, control) => open_section(world, title, control),
        }
    }
}

/// Open the section `title` of the panel when it is closed, and show its `control`.
fn open_section(world: &mut BddWorld, title: &str, control: &str) {
    show_field(world, title);
    if !still_control(world, "button", title).checked {
        click(world, "button", title);
    }
    show_field(world, control);
}

fn number_of(value: &str) -> f64 {
    let number = value.split_whitespace().next().unwrap_or_default();
    let number = number.parse();
    number.unwrap_or_else(|e| panic!("{value:?}: expected a number and a unit: {e}"))
}

fn assert_number(world: &mut BddWorld, field: &str, expected: f64) {
    show_field(world, field);
    let shown = expect::number_in_field(world, field);
    assert!(
        (shown - expected).abs() < 1e-6,
        "{field}: expected {expected}, got {shown}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_gives_its_number() {
        assert_eq!(number_of("2.5 mm"), 2.5);
        assert_eq!(number_of("0.8"), 0.8);
    }

    #[test]
    #[should_panic(expected = "expected a number")]
    fn a_name_is_not_a_number() {
        number_of("width");
    }
}
