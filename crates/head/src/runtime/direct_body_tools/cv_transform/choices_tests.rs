// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn chosen(edits: &[(&str, &str)]) -> Choices {
    let mut choices = Choices::default();
    for (name, option) in edits {
        let value = PanelValue::Choice((*option).into());
        assert!(choices.edit(name, &value), "{name}: {option}");
    }
    choices
}

fn names(choices: &Choices) -> Vec<String> {
    let panel = choices.panel("Surface.EditCvs");
    let controls = panel.sections.iter().flat_map(|it| &it.controls);
    controls.map(|it| it.id().to_owned()).collect()
}

/// FUNCTIONAL.md P3-2: the prompt depends on the transform.
#[test]
fn each_transform_has_its_prompt() {
    for (_, name, prompt) in TRANSFORMS {
        assert_eq!(chosen(&[(TRANSFORM, name)]).prompt(), prompt);
    }
    let project = chosen(&[(MODE, "Project")]);
    assert_eq!(project.prompt(), "Pick target surface");
}

#[test]
fn the_radius_and_the_pivot_show_only_when_they_have_an_effect() {
    let has = |choices: &Choices, name: &str| names(choices).iter().any(|it| it == name);
    let moves = Choices::default();
    assert!(!has(&moves, RADIUS) && !has(&moves, PIVOT_AT));
    assert!(has(&chosen(&[(TRANSFORM, "Prop Mod")]), RADIUS));
    assert!(has(&chosen(&[(TRANSFORM, "Rotate")]), PIVOT_AT));
}

/// FUNCTIONAL.md P3-5.
#[test]
fn the_locks_are_only_for_the_axes_of_the_part() {
    let mut choices = Choices::default();
    assert!(choices.edit("Y", &PanelValue::Toggle(true)));
    assert_eq!(choices.unlocked([1.0, 2.0, 3.0]), [1.0, 0.0, 3.0]);
    assert!(choices.panel("a").disabled_fields.is_empty());
    choices.transform = Transform::Scale;
    assert_eq!(choices.unlocked([1.0, 2.0, 3.0]), [1.0, 1.0, 3.0]);
    choices.mode = Mode::Nuv;
    assert_eq!(choices.unlocked([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
    assert_eq!(choices.panel("a").disabled_fields.len(), 3);
}

#[test]
fn an_unknown_field_or_option_changes_nothing() {
    let mut choices = Choices::default();
    assert!(!choices.edit(MODE, &PanelValue::Choice("UVN".into())));
    assert!(!choices.edit("Weight", &PanelValue::Toggle(true)));
    assert_eq!(choices, Choices::default());
}
