// SPDX-License-Identifier: GPL-2.0-only
//! The recorded rules: which action the application offers in which state.
//!
//! The table was written by the one central rule before its split into domains, thus it proves that
//! the split changed no rule. A changed line is a changed rule and needs a reason.

mod recorded;
mod samples;
mod states;

/// The name of the variant of `action`.
fn name(action: &crate::GuiShellAction) -> String {
    let text = format!("{action:?}");
    let end = text.find(|letter: char| !letter.is_alphanumeric());
    text[..end.unwrap_or(text.len())].to_owned()
}

/// One line for each action: its name, and a mark for each state that offers it.
fn table() -> Vec<String> {
    let states = states::all();
    let marks = |action: &crate::GuiShellAction| -> String {
        let offered = states.iter().map(|state| action.enabled(state));
        offered.map(|is_on| if is_on { '#' } else { '.' }).collect()
    };
    let actions = samples::all();
    let lines = actions
        .iter()
        .map(|it| format!("{} {}", marks(it), name(it)));
    lines.collect()
}

#[test]
fn each_action_is_offered_in_the_recorded_states() {
    let found = table();
    let recorded: Vec<_> = recorded::RULES.lines().map(str::to_owned).collect();
    let pairs = found.iter().zip(&recorded);
    let changed: Vec<_> = pairs.filter(|(now, before)| now != before).collect();
    assert!(changed.is_empty(), "(now, before): {changed:#?}");
    assert_eq!(found.len(), recorded.len(), "{}", found.join("\n"));
}

#[test]
fn the_domain_of_each_action_has_a_rule_for_it() {
    let state = crate::GuiCommandState::default();
    let actions = samples::all().into_iter();
    let forgotten: Vec<_> = actions.filter(|it| it.rule(&state).is_none()).collect();
    assert!(forgotten.is_empty(), "no rule for {forgotten:?}");
}

#[test]
fn the_samples_have_each_variant_of_the_actions() {
    let source = include_str!("../../../commands/action.rs");
    let variants = source.lines().filter_map(|line| {
        let name = line.strip_prefix("    ")?;
        let end = name.find(|letter: char| !letter.is_alphanumeric())?;
        name.starts_with(|first: char| first.is_ascii_uppercase())
            .then(|| name[..end].to_owned())
    });
    let shown: std::collections::BTreeSet<_> = samples::all().iter().map(name).collect();
    let missing: Vec<_> = variants.filter(|name| !shown.contains(name)).collect();
    assert!(missing.is_empty(), "no sample for {missing:?}");
}
