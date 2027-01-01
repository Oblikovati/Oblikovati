// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the display commands, and the values that a user enters in them (#4405).

use oblikovati_api::types::Rgba;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

pub(super) fn looks_panel(
    command: &str,
    title: &str,
    fields: &[(&str, String)],
) -> PropertyPanelSpec {
    let field = |(label, value): &(&str, String)| PanelControlSpec::TextInput {
        id: (*label).into(),
        label: (*label).into(),
        value: value.clone(),
        required: true,
    };
    options_panel([command, title], fields.iter().map(field).collect())
}

/// A panel with one group of options.
pub(in crate::runtime) fn options_panel(
    [command, title]: [&str; 2],
    controls: Vec<PanelControlSpec>,
) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(command, title);
    panel.sections.push(PanelSection {
        id: "main".into(),
        title: "Options".into(),
        collapsed: false,
        controls,
    });
    panel
}

pub(in crate::runtime) fn text_of<'a>(
    panel: &'a PropertyPanelSpec,
    field: &str,
) -> Result<&'a str, String> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    let found = controls.find_map(|control| match control {
        PanelControlSpec::TextInput { id, value, .. } if id == field => Some(value.trim()),
        _ => None,
    });
    found.ok_or_else(|| format!("{}: expected the field {field:?}", panel.title))
}

/// The check box `field` is on.
pub(in crate::runtime) fn is_checked(panel: &PropertyPanelSpec, field: &str) -> bool {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls
        .any(|it| matches!(it, PanelControlSpec::Toggle { id, checked: true, .. } if id == field))
}

pub(in crate::runtime) fn number_of(
    panel: &PropertyPanelSpec,
    field: &str,
    most: [f32; 2],
) -> Result<f32, String> {
    let [least, most] = most;
    let value = text_of(panel, field)?;
    let number = value.parse().ok();
    let number = number.filter(|number| (least..=most).contains(number));
    number.ok_or_else(|| format!("{field} {value:?}: expected a number from {least} to {most}"))
}

/// Read "0 0 255" as red, green, and blue.
pub(in crate::runtime) fn color_of(panel: &PropertyPanelSpec, field: &str) -> Result<Rgba, String> {
    let value = text_of(panel, field)?;
    let parts: Result<Vec<u8>, _> = value.split_whitespace().map(str::parse).collect();
    let Ok(&[r, g, b]) = parts.as_deref() else {
        return Err(format!(
            "{field} {value:?}: expected red, green and blue from 0 to 255"
        ));
    };
    let [r, g, b] = [r, g, b].map(|part| f32::from(part) / 255.0);
    Ok(Rgba { r, g, b, a: 1.0 })
}

pub(super) fn color_text(color: &Rgba) -> String {
    let parts = [color.r, color.g, color.b].map(|part| (part * 255.0).round().to_string());
    parts.join(" ")
}
