// SPDX-License-Identifier: GPL-2.0-only
//! The slider below a number field of a property panel (#4405).

use super::{PropertyPanelEvent, inputs::FieldStates};
use crate::accessible_controls::AccessibleControls;
use imgui::{SliderFlags, Ui};
use oblikovati_command_core::{PanelControlSpec, PanelValue};

/// Draw the slider of `control`, when its panel has a track for it.
pub(super) fn draw_slider(
    ui: &Ui,
    control: &mut PanelControlSpec,
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let Some(track) = fields.sliders.get(control.id()).copied() else {
        return;
    };
    let is_disabled = fields.disabled.contains(control.id());
    let _off = ui.begin_disabled(is_disabled);
    if let Some(text) = moved_text(ui, control, track) {
        let id = control.id().to_owned();
        let value = changed_value(control, text);
        events.push(PropertyPanelEvent::changed(&id, value));
    }
}

/// The new text of the field after the user moved the slider.
fn moved_text(ui: &Ui, control: &mut PanelControlSpec, [least, most]: [f64; 2]) -> Option<String> {
    let (id, label, text) = number_text(control)?;
    let mut number = leading_number(text).unwrap_or(least);
    ui.set_next_item_width(super::inputs::fitted_width(
        ui.content_region_avail()[0],
        0.0,
    ));
    let track = ui.slider_config(format!("##slider-{id}"), least, most);
    let track = track.display_format("").flags(SliderFlags::NO_INPUT);
    let is_moved = track.build(&mut number);
    ui.tell_slider(&format!("{label} Slider"), &number.to_string());
    is_moved.then(|| {
        *text = with_number(text, number, most - least);
        text.clone()
    })
}

fn number_text(control: &mut PanelControlSpec) -> Option<(&str, &str, &mut String)> {
    match control {
        PanelControlSpec::QuantityInput {
            id,
            label,
            expression: text,
            ..
        }
        | PanelControlSpec::TextInput {
            id,
            label,
            value: text,
            ..
        } => Some((id, label, text)),
        _ => None,
    }
}

fn changed_value(control: &PanelControlSpec, text: String) -> PanelValue {
    match control {
        PanelControlSpec::QuantityInput { .. } => PanelValue::Expression(text),
        _ => PanelValue::Text(text),
    }
}

/// An expression such as "d0 / 2" has no number that a slider can show.
fn leading_number(text: &str) -> Option<f64> {
    text.split_whitespace().next()?.parse().ok()
}

/// The unit of `text` stays. The number has digits for 1/1000 of the track, which is finer than a
/// pixel.
fn with_number(text: &str, number: f64, track: f64) -> String {
    let digits = (3.0 - track.log10().floor()).clamp(0.0, 9.0) as usize;
    let unit = text.trim().split_once(' ').map_or("", |(_, unit)| unit);
    format!("{number:.digits$} {unit}").trim_end().to_owned()
}

#[cfg(test)]
#[path = "slider_tests.rs"]
mod tests;
