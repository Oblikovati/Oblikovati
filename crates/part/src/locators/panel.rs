// SPDX-License-Identifier: GPL-2.0-only
//! The option panel of the tools that measure (#4405).

use super::{LocatorKind, LocatorOptions, LocatorTool, document::refused, tool_of_command};
use crate::document::PartDocument;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DomainError;

const MODE: &str = "mode";
const PREFIX: &str = "prefix";
const RESET: &str = "reset";
const TEXT: &str = "text";
const TRUE: &str = "True";
const PROJECTED: &str = "Projected";

impl LocatorOptions {
    /// The usual options with the `fields` of the panel that the user changed.
    pub(super) fn chosen(
        fields: &[(String, PanelValue)],
        view: [f64; 3],
    ) -> Result<Self, DomainError> {
        let mut options = Self::default();
        for (field, value) in fields {
            options.set(field, value, view)?;
        }
        Ok(options)
    }

    fn set(&mut self, field: &str, value: &PanelValue, view: [f64; 3]) -> Result<(), DomainError> {
        match (field, value) {
            (MODE, PanelValue::Choice(mode)) => {
                self.projected_along = (mode == PROJECTED).then_some(view);
            }
            (PREFIX, PanelValue::Toggle(shown)) => self.show_prefix = *shown,
            (TEXT, PanelValue::Text(words)) => self.text.clone_from(words),
            (RESET, _) => *self = Self::default(),
            _ => {
                let subject = format!("locator option {field:?} with {value:?}");
                return Err(refused(subject, "an option of the panel"));
            }
        }
        Ok(())
    }
}

impl LocatorTool {
    fn panel_spec(&self, options: &LocatorOptions) -> Option<PropertyPanelSpec> {
        let mut panel = PropertyPanelSpec::new(self.command, self.panel?);
        panel.sections.push(PanelSection {
            id: "options".into(),
            title: "Options".into(),
            collapsed: false,
            controls: self.controls(options),
        });
        Some(panel)
    }

    fn mode_label(&self) -> &'static str {
        match self.kind {
            LocatorKind::Angle => "Angle",
            _ => "Length",
        }
    }

    fn controls(&self, options: &LocatorOptions) -> Vec<PanelControlSpec> {
        if self.kind == LocatorKind::Annotation {
            return vec![text_field(&options.text)];
        }
        let has_prefix = self.kind != LocatorKind::ClosestPoint;
        let prefix = PanelControlSpec::Toggle {
            id: PREFIX.into(),
            label: "Show Prefix".into(),
            checked: options.show_prefix,
        };
        let prefix = has_prefix.then_some(prefix);
        let shown = [
            Some(self.mode_choice(options)),
            prefix,
            Some(reset_button()),
        ];
        shown.into_iter().flatten().collect()
    }

    fn mode_choice(&self, options: &LocatorOptions) -> PanelControlSpec {
        let selected = options.projected_along.map_or(TRUE, |_| PROJECTED);
        PanelControlSpec::EnumChoice {
            id: MODE.into(),
            label: self.mode_label().into(),
            options: [TRUE, PROJECTED].map(String::from).to_vec(),
            selected: selected.into(),
            radio: false,
        }
    }
}

fn text_field(words: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: TEXT.into(),
        label: "Text".into(),
        value: words.into(),
        required: false,
    }
}

/// A button that gives each option its usual value.
fn reset_button() -> PanelControlSpec {
    PanelControlSpec::Button {
        id: RESET.into(),
        label: "Reset".into(),
        enabled: true,
    }
}

impl PartDocument {
    /// The option panel of the tool `command` with the chosen `options`: `None` when the command
    /// does not measure, and `Some(None)` when the tool has no options.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.locator_panel("View.Fit", &[]), None);
    /// assert_eq!(doc.locator_panel("Inspect.MeasureRadius", &[]), Some(None));
    /// ```
    pub fn locator_panel(
        &self,
        command: &str,
        options: &[(String, PanelValue)],
    ) -> Option<Option<PropertyPanelSpec>> {
        let tool = tool_of_command(command)?;
        // The view is not important here, because the panel shows only the mode.
        let chosen = LocatorOptions::chosen(options, [0.0, 0.0, 1.0]);
        Some(tool.panel_spec(&chosen.unwrap_or_default()))
    }

    /// What the user must select next for the tool `command` after `count` items; `None` when the
    /// tool has all items.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let prompt = doc.locator_prompt("Inspect.MeasureDistance", 1);
    /// assert_eq!(prompt, Some("Select the second point"));
    /// ```
    pub fn locator_prompt(&self, command: &str, count: usize) -> Option<&'static str> {
        let slots = tool_of_command(command)?.slots;
        slots.get(count).map(|(_, prompt)| *prompt)
    }
}
