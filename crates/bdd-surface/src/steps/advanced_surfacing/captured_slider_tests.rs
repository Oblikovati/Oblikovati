// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn node(role: &str, name: &str, value: &str, enabled: bool) -> A11yNode {
    A11yNode {
        role: role.into(),
        name: name.into(),
        value: value.into(),
        enabled,
        bounds: None,
        checked: false,
        focused: false,
        modal: false,
    }
}

#[test]
fn a_line_tells_which_fields_have_a_slider() {
    let one = |has_second| {
        let field = "Tolerance 0.01000".into();
        Some(SliderLine::One { field, has_second })
    };
    let both = "Tolerance 0.01000, with a slider and a second greyed Tolerance field";
    assert_eq!(slider_line(both), one(true));
    assert_eq!(slider_line("Tolerance 0.01000, with a slider"), one(false));
    assert_eq!(
        slider_line("Each value has a slider"),
        Some(SliderLine::Each)
    );
    assert_eq!(
        slider_line("Tolerance 0.01000, with a slider and a dial"),
        None
    );
}

#[test]
fn a_slider_must_be_at_the_number_of_its_field() {
    let shown = [node("slider", "Radius Slider", "1", true)];
    assert_eq!(slider_difference(&shown, "Radius", 1.0), None);
    assert!(slider_difference(&shown, "Radius", 2.0).is_some());
    assert!(slider_difference(&shown, "Angle", 1.0).is_some());
    let disabled = [node("slider", "Radius Slider", "1", false)];
    assert!(slider_difference(&disabled, "Radius", 1.0).is_some());
}

#[test]
fn only_the_second_field_is_disabled() {
    let field = |enabled| node("textbox", "Tolerance", "1", enabled);
    assert_eq!(
        second_difference(&[field(true), field(false)], "Tolerance"),
        None
    );
    for wrong in [vec![field(true)], vec![field(true), field(true)]] {
        assert!(second_difference(&wrong, "Tolerance").is_some());
    }
}
