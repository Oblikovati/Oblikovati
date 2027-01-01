// SPDX-License-Identifier: GPL-2.0-only
//! The controls and defaults that a scenario captured from a panel, one line for each group, and
//! their comparison with the open window (#4405).

use super::{
    accept_buttons::{accepts_panel, missing_selection},
    captured_axes::axis_fields,
    captured_buttons::{button_names, listed_names},
    captured_handle::{ORIGIN_HANDLE, missing_origin_handle},
    captured_number::{in_panel_units, number},
    captured_options::{missing_options, radio_difference},
    captured_sentence::{greyed_by_note, sentences, without_inner_remark},
    captured_slider::{SliderLine, second_difference, slider_difference, slider_line},
    captured_switch::{read_switched, switch_difference},
    captured_toolbox::toolbox_tools,
    captured_triplet::{Triplet, triplet_difference, triplets},
};
use crate::{a11y::A11yNode, steps::shell::live_controls::nodes, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// Time in which a panel shows all its controls after the start of its tool.
pub(super) const PANEL_OPENS: Duration = Duration::from_secs(3);

/// One fact of the captured panel.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Captured {
    /// Text of a title or a prompt.
    Text(String),
    /// A control without a value. It is a button, a field or a section.
    Control {
        name: String,
        is_enabled: bool,
    },
    /// OK or Apply without a remark: the open panel tells whether it must be enabled.
    Accept(String),
    Switch {
        name: String,
        is_on: bool,
    },
    Number {
        name: String,
        value: f64,
    },
    /// The slider of a field, at the number of the field.
    Slider {
        name: String,
        value: f64,
    },
    /// A disabled field after the field with the same name.
    Second(String),
    Choice {
        name: String,
        options: Vec<String>,
        default: Option<String>,
        is_enabled: bool,
    },
    Triplet(Triplet),
    /// Lines in the view that the user can move, at the origin.
    OriginHandle,
    /// A sentence that does not describe a control in a form that these steps know.
    Unread(String),
}

/// The window has each captured control with its default.
///
/// # Example
/// `assert_captured(world, "- Quality: Faired\n- Maximum Hole Size 150");`
pub(super) fn assert_captured(world: &mut BddWorld, text: &str) {
    if let Some(switched) = read_switched(text) {
        return switched.assert_live(world);
    }
    let captured = read_panel(text);
    assert!(
        !captured.is_empty(),
        "expected captured controls, got {text:?}"
    );
    let shown = wait_for(PANEL_OPENS, || {
        let shown = nodes(world);
        let has_no_difference = |item| fixed_difference(&shown, item).is_none();
        captured.iter().all(has_no_difference).then_some(shown)
    });
    let shown = shown.unwrap_or_else(|| nodes(world));
    let checked = captured.iter().map(|item| difference(world, &shown, item));
    let differences: Vec<String> = checked.collect::<Vec<_>>().into_iter().flatten().collect();
    assert!(
        differences.is_empty(),
        "{} of {} captured controls differ:\n{}",
        differences.len(),
        captured.len(),
        differences.join("\n")
    );
}

fn read_panel(text: &str) -> Vec<Captured> {
    let mut read = Vec::new();
    // ";- " is between two lines that the capture joined.
    let lines = text.lines().flat_map(|line| line.split(";- "));
    for line in lines.flat_map(sentences) {
        match slider_line(line.trim().trim_start_matches("- ").trim_end_matches('.')) {
            Some(SliderLine::Each) => read.extend(sliders(&read)),
            Some(SliderLine::One { field, has_second }) => {
                let fields = read_part(&field);
                read.extend(sliders(&fields));
                let second = fields.iter().filter(|_| has_second).filter_map(number_name);
                read.extend(second.map(Captured::Second));
                read.extend(fields);
            }
            None => read.extend(read_line(line)),
        }
    }
    read
}

fn number_name(field: &Captured) -> Option<String> {
    match field {
        Captured::Number { name, .. } => Some(name.clone()),
        _ => None,
    }
}

/// A slider for each number of `fields`.
fn sliders(fields: &[Captured]) -> Vec<Captured> {
    let slider = |field: &Captured| match field {
        Captured::Number { name, value } => Some(Captured::Slider {
            name: name.clone(),
            value: *value,
        }),
        _ => None,
    };
    fields.iter().filter_map(slider).collect()
}

fn read_line(line: &str) -> Vec<Captured> {
    let line = line.trim().trim_start_matches("- ").trim();
    if let Some(read) = greyed_by_note(line) {
        return read;
    }
    let places = triplets(line);
    if !places.is_empty() {
        return places.into_iter().map(Captured::Triplet).collect();
    }
    let tools = toolbox_tools(line);
    if !tools.is_empty() {
        return tools.iter().map(|name| enabled(name)).collect();
    }
    let Some((head, rest)) = line.split_once(": ") else {
        return line.split(';').flat_map(read_part).collect();
    };
    let lower = head.to_lowercase();
    match lower.as_str() {
        "title" => vec![Captured::Text(without_stop(
            rest.split(" (a ").next().unwrap_or(rest),
        ))],
        "prompt" | "picking prompt" => vec![Captured::Text(without_stop(rest))],
        "note" => Vec::new(),
        _ if lower.starts_with("toolbox") => vec![Captured::Unread(line.into())],
        _ if lower.ends_with("all on") || lower.ends_with("all on by default") => all_on(rest),
        _ if lower.contains("button") || lower == "actions" => read_buttons(rest),
        _ => line.split(';').flat_map(read_part).collect(),
    }
}

/// A toolbox entry starts its tool at all times. Its name can have parentheses.
fn enabled(name: &str) -> Captured {
    Captured::Control {
        name: name.into(),
        is_enabled: true,
    }
}

fn without_stop(text: &str) -> String {
    text.trim().trim_end_matches('.').into()
}

/// The switches after "Type filters, all on: ".
fn all_on(list: &str) -> Vec<Captured> {
    let switches = listed_names(list).map(|name| Captured::Switch { name, is_on: true });
    switches.collect()
}

fn read_buttons(list: &str) -> Vec<Captured> {
    match button_names(list) {
        Ok(names) => names.iter().map(|name| control(name)).collect(),
        Err(sentence) => vec![Captured::Unread(sentence.into())],
    }
}

/// A control with its name, and its state when a remark in parentheses tells it.
pub(super) fn control(text: &str) -> Captured {
    let (name, remark) = split_remark(text);
    if remark.is_empty() && accepts_panel(&name) {
        return Captured::Accept(name);
    }
    let is_enabled = !tells_disabled(&remark);
    let name = name
        .trim_end_matches(" button")
        .trim_end_matches(" section");
    Captured::Control {
        name: name.into(),
        is_enabled,
    }
}

fn tells_disabled(remark: &str) -> bool {
    ["greyed", "disabled"]
        .iter()
        .any(|word| remark.contains(word))
}

/// One remark after "A and B" is for both controls.
fn read_controls(text: &str) -> Vec<Captured> {
    let (names, _) = split_remark(text);
    let remark = &text[names.len()..];
    // "G0/G1/G2 choices" are options that are side by side.
    let options = names.strip_suffix(" choices");
    let names: Vec<&str> = match options {
        Some(options) => options.split('/').collect(),
        None => names.split(" and ").collect(),
    };
    let names = names.into_iter();
    names
        .map(|name| control(&format!("{name}{remark}")))
        .collect()
}

pub(super) fn split_remark(text: &str) -> (String, String) {
    match text.split_once('(') {
        Some((name, remark)) => (name.trim().into(), remark.to_lowercase()),
        None => (text.trim().into(), String::new()),
    }
}

/// The controls of one part of a line, which has "; " between its parts.
fn read_part(part: &str) -> Vec<Captured> {
    let part = without_stop(part);
    if part.is_empty() || part.ends_with(':') {
        return Vec::new();
    }
    if let Some(fields) = axis_fields(&part) {
        return fields;
    }
    if part == ORIGIN_HANDLE {
        return vec![Captured::OriginHandle];
    }
    if let Some((head, rest)) = part.split_once(": ").or_else(|| part.split_once(" = ")) {
        return named_value(head.trim(), rest.trim());
    }
    if let Some(values) = values_of(&part) {
        return values;
    }
    let names = part.strip_prefix("buttons ");
    if let Some(names) = names.or_else(|| part.strip_suffix(" buttons")) {
        return read_buttons(names);
    }
    if part.split_whitespace().count() <= 5 || part.contains('(') {
        return read_controls(&part);
    }
    vec![Captured::Unread(part)]
}

/// "Name on", "Name 5.0 mm", or a list of these with commas.
fn values_of(text: &str) -> Option<Vec<Captured>> {
    if let Some(values) = number_pair(text).or_else(|| Some(vec![value_of(text)?])) {
        return Some(with_state(values, text));
    }
    let (first, rest) = text.split_once(", ")?;
    let first = value_of(first)?;
    // "Short Edges on, 0.1000 mm" is a switch with its number.
    if let (Captured::Switch { name, .. }, Some(value)) = (&first, number(rest)) {
        let name = name.clone();
        return Some(vec![first, Captured::Number { name, value }]);
    }
    let mut values = values_of(rest)?;
    values.insert(0, first);
    Some(values)
}

/// "Start 0.0 and End 1.0" has two fields.
fn number_pair(text: &str) -> Option<Vec<Captured>> {
    let (text, _) = split_remark(text);
    let (first, second) = text.split_once(" and ")?;
    let fields = [value_of(first)?, value_of(second)?];
    let are_numbers = fields
        .iter()
        .all(|field| matches!(field, Captured::Number { .. }));
    are_numbers.then(|| fields.into())
}

/// The values, and that each of them is disabled when the remark after them tells it.
fn with_state(mut values: Vec<Captured>, text: &str) -> Vec<Captured> {
    if tells_disabled(&split_remark(text).1) {
        let names = values.iter().filter_map(|value| match value {
            Captured::Switch { name, .. } | Captured::Number { name, .. } => Some(name.clone()),
            _ => None,
        });
        let states: Vec<_> = names
            .map(|name| Captured::Control {
                name,
                is_enabled: false,
            })
            .collect();
        values.extend(states);
    }
    values
}

fn value_of(text: &str) -> Option<Captured> {
    let text = without_inner_remark(text);
    // The parentheses of "Axis of From (object) on" are in the name.
    let is_name = text.ends_with(") on") || text.ends_with(") off");
    let (plain, _) = split_remark(&text);
    let text = if is_name { &text } else { &plain };
    for (end, is_on) in [(" on", true), (" off", false), (" Off", false)] {
        // "A / Off" has options, and it is no switch.
        if let Some(name) = text.strip_suffix(end).filter(|it| !it.ends_with('/')) {
            let name = name.trim().into();
            return Some(Captured::Switch { name, is_on });
        }
    }
    let starts = text.match_indices(' ').map(|(index, _)| index);
    let mut found = starts.filter_map(|index| Some((index, number(&text[index..])?)));
    let (index, value) = found.next_back()?;
    let name = text[..index].trim();
    // A comma tells that the text has more than one control.
    (!name.contains(',')).then(|| Captured::Number {
        name: name.into(),
        value,
    })
}

/// The value after "Name: ", or the first control of a group with this name.
fn named_value(name: &str, value: &str) -> Vec<Captured> {
    let name: String = name.into();
    let (word, _) = split_remark(value);
    let own = match word.as_str() {
        "on" | "off" => Some(Captured::Switch {
            name: name.clone(),
            is_on: word == "on",
        }),
        _ => number(&word).map(|value| Captured::Number {
            name: name.clone(),
            value,
        }),
    };
    if let Some(own) = own {
        return with_state(vec![own], value);
    }
    if let Some(controls) = values_of(value) {
        return controls;
    }
    vec![choice(name, value)]
}

/// "A / B (default A)", "A (default), B or C", or only the value that is shown.
fn choice(name: String, value: &str) -> Captured {
    let plain = value.replace(" (default)", "");
    let listed = plain.split(" (").next().unwrap_or_default();
    let listed = listed.replace(" / ", ", ").replace(" or ", ", ");
    let options: Vec<String> = listed.split(',').map(|text| text.trim().into()).collect();
    let after = value
        .split_once("(default ")
        .and_then(|(_, rest)| rest.split_once(')'));
    let before = value.split_once(" (default)").map(|(before, _)| before);
    let before = before.map(|text| text.replace(" or ", ", "));
    let before = before.as_deref();
    let before = before.and_then(|text| text.rsplit([',', '/']).next());
    let marked = after.map(|(text, _)| text).or(before);
    let single = (options.len() == 1).then(|| options[0].as_str());
    let default = marked.or(single).map(|text| text.trim().into());
    Captured::Choice {
        name,
        options,
        default,
        is_enabled: !tells_disabled(&split_remark(value).1),
    }
}

/// What is not as captured in the window, or nothing.
fn difference(world: &mut BddWorld, shown: &[A11yNode], item: &Captured) -> Option<String> {
    if *item == Captured::OriginHandle {
        return missing_origin_handle(world);
    }
    let Captured::Choice {
        name,
        options,
        is_enabled,
        ..
    } = item
    else {
        return fixed_difference(shown, item);
    };
    let wrong = choice_difference(shown, item);
    // A disabled list does not open, thus its options cannot be read here.
    match *is_enabled {
        true => wrong.or_else(|| missing_options(world, shown, name, options)),
        false => wrong,
    }
}

/// The list is absent, or another option than the default is chosen.
fn choice_difference(shown: &[A11yNode], item: &Captured) -> Option<String> {
    let Captured::Choice {
        name,
        options,
        default,
        is_enabled,
    } = item
    else {
        return None;
    };
    let Some(node) = named(shown, name) else {
        let group = (name.as_str(), options.as_slice());
        return radio_difference(shown, group, default.as_deref(), *is_enabled);
    };
    if node.enabled != *is_enabled {
        return Some(format!("{name:?}: expected enabled = {is_enabled}"));
    }
    let default = default.as_ref()?;
    let is_default =
        same(&node.value, default) || named(shown, default).is_some_and(|node| node.checked);
    (!is_default).then(|| format!("{name:?}: expected {default:?}, got {:?}", node.value))
}

/// The difference of an item that needs no action in the window.
fn fixed_difference(shown: &[A11yNode], item: &Captured) -> Option<String> {
    match item {
        Captured::Text(text) => {
            let has_text = shown.iter().any(|node| node.name.contains(text.as_str()));
            (!has_text).then(|| format!("expected the text {text:?}"))
        }
        Captured::Unread(line) => Some(format!("no control can be read from {line:?}")),
        Captured::Control { name, is_enabled } => {
            state(shown, name, *is_enabled, "enabled", |node| node.enabled)
        }
        Captured::Accept(name) => accept_difference(shown, name),
        Captured::Switch { name, is_on } => switch_difference(shown, name, *is_on),
        Captured::Number { name, value } => number_difference(shown, name, *value),
        Captured::Slider { name, value } => slider_difference(shown, name, *value),
        Captured::Second(name) => second_difference(shown, name),
        Captured::Triplet(wanted) => triplet_difference(shown, wanted),
        Captured::Choice { .. } => choice_difference(shown, item),
        // Only the picture of the view shows it.
        Captured::OriginHandle => None,
    }
}

/// The button is disabled while the panel needs a selection, and enabled in all other conditions.
fn accept_difference(shown: &[A11yNode], name: &str) -> Option<String> {
    let missing = missing_selection(shown);
    let wrong = state(shown, name, missing.is_none(), "enabled", |node| {
        node.enabled
    })?;
    Some(format!("{wrong}, missing selection: {missing:?}"))
}

pub(super) fn state(
    shown: &[A11yNode],
    name: &str,
    expected: bool,
    word: &str,
    read: impl Fn(&A11yNode) -> bool,
) -> Option<String> {
    let Some(node) = named(shown, name) else {
        return Some(format!(
            "{name:?}: expected {word} = {expected}, found no control"
        ));
    };
    let is_same = read(node) == expected;
    (!is_same).then(|| format!("{name:?}: expected {word} = {expected}"))
}

fn number_difference(shown: &[A11yNode], name: &str, expected: f64) -> Option<String> {
    let Some(node) = named(shown, name) else {
        return Some(format!("{name:?}: expected {expected}, found no field"));
    };
    let is_same = in_panel_units(&node.value).is_some_and(|read| (read - expected).abs() < 1e-6);
    (!is_same).then(|| format!("{name:?}: expected {expected}, got {:?}", node.value))
}

pub(super) fn same(a: &str, b: &str) -> bool {
    a.trim()
        .trim_end_matches(':')
        .eq_ignore_ascii_case(b.trim())
}

/// A control with the name `name`. A label with the same text is not the control, and the caption
/// of a field has no value.
pub(super) fn named<'a>(shown: &'a [A11yNode], name: &str) -> Option<&'a A11yNode> {
    let is_control = |node: &&A11yNode| node.role != "label" && same(&node.name, name);
    let mut controls = shown.iter().filter(is_control);
    let first = controls.next()?;
    let has_value = |node: &&A11yNode| !node.value.is_empty();
    let field = std::iter::once(first).chain(controls).find(has_value);
    Some(field.unwrap_or(first))
}

#[cfg(test)]
#[path = "captured_panel_tests.rs"]
mod tests;
