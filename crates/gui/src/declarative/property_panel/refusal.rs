// SPDX-License-Identifier: GPL-2.0-only
//! The reason why the values of a panel describe no feature (#4432).

use super::{GenericPropertyPanel, controls};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Defect, Diagnostic, Severity};
use std::collections::BTreeSet;

/// The code of the reason that [`GenericPropertyPanel::set_refusal`] gives.
const REFUSED_INPUT: &str = "panel.refused";
/// The code of the note that [`GenericPropertyPanel::set_defects`] gives.
const DEFECT_NOTE: &str = "panel.defect";
/// The code of the lines that [`GenericPropertyPanel::set_result_lines`] gives.
const RESULT_LINE: &str = "panel.result";
/// The code of the line that [`GenericPropertyPanel::set_result_fault`] gives. It is red, but it does
/// not stop OK.
pub(super) const RESULT_FAULT: &str = "panel.resultFault";

impl GenericPropertyPanel {
    /// Stop OK and Apply with the reason why the values make no feature; `None` permits them again.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Surface.BoundaryPatch", "Boundary Patch"));
    /// panel.set_refusal(Some("two curves are no boundary"));
    /// assert!(!panel.active_spec().unwrap().is_valid());
    /// panel.set_refusal(None);
    /// assert!(panel.active_spec().unwrap().is_valid());
    /// ```
    pub fn set_refusal(&mut self, reason: Option<&str>) {
        let Some(spec) = self.spec.as_mut() else {
            return;
        };
        spec.diagnostics.retain(|told| told.code != REFUSED_INPUT);
        if let Some(reason) = reason {
            let refusal = Diagnostic::new(Severity::Error, REFUSED_INPUT, reason);
            controls::push_unique_diagnostic(spec, refusal);
        }
    }

    /// Show what the user must know of the previewed result, for example the continuity of a fillet
    /// at its sides. A line "Name: value" goes into the disabled text row with this name, when the
    /// panel has one. An empty list removes the lines.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Surface.Fillet", "Surface Fillet"));
    /// panel.set_result_lines(&["Side 1: G2".to_owned()]);
    /// assert!(panel.active_spec().unwrap().is_valid(), "a result does not stop OK");
    /// assert_eq!(panel.active_spec().unwrap().diagnostics.len(), 1);
    /// panel.set_result_lines(&[]);
    /// assert!(panel.active_spec().unwrap().diagnostics.is_empty());
    /// ```
    pub fn set_result_lines(&mut self, lines: &[String]) {
        let Some(spec) = self.spec.as_mut() else {
            return;
        };
        spec.diagnostics.retain(|told| told.code != RESULT_LINE);
        for id in std::mem::take(&mut self.result_rows) {
            write_row(spec, |own, _| own == id, "");
        }
        for line in lines {
            let row = line.split_once(": ");
            let row = row.and_then(|(name, value)| write_row(spec, |_, own| own == name, value));
            if let Some(id) = row {
                self.result_rows.insert(id);
                continue;
            }
            let line = Diagnostic::new(Severity::Info, RESULT_LINE, line);
            controls::push_unique_diagnostic(spec, line);
        }
    }

    /// Show in red which demand of the panel the previewed result does not obey, for example its
    /// tolerance. `None` removes the text.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Surface.RebuildCurve", "Rebuild Curve"));
    /// panel.set_result_fault(Some("Deviation 4 mm, more than the tolerance 1 mm"));
    /// assert!(panel.active_spec().unwrap().is_valid(), "the result is a curve");
    /// panel.set_result_fault(None);
    /// assert!(panel.active_spec().unwrap().diagnostics.is_empty());
    /// ```
    pub fn set_result_fault(&mut self, fault: Option<&str>) {
        let Some(spec) = self.spec.as_mut() else {
            return;
        };
        spec.diagnostics.retain(|told| told.code != RESULT_FAULT);
        if let Some(fault) = fault {
            let fault = Diagnostic::new(Severity::Warning, RESULT_FAULT, fault);
            controls::push_unique_diagnostic(spec, fault);
        }
    }

    /// Show `fields` in red, because the selected items in `defects` stop the feature. OK stays
    /// available, because only the kernel refused the values. An empty list removes the marks.
    /// The caller keeps `marked`, the fields that are red only because of this function.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_foundation::Defect;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Modify.Fillet", "Fillet"));
    /// let defect = Defect::new("blend.edge", "00ff", "150 mm", "a smaller radius");
    /// let mut marked = Default::default();
    /// panel.set_defects(&[defect], ["edges".to_owned()].into(), &mut marked);
    /// assert!(panel.active_spec().unwrap().refused_fields.contains("edges"));
    /// panel.set_defects(&[], Default::default(), &mut marked);
    /// assert!(panel.active_spec().unwrap().refused_fields.is_empty());
    /// ```
    pub fn set_defects(
        &mut self,
        defects: &[Defect],
        fields: BTreeSet<String>,
        marked: &mut BTreeSet<String>,
    ) {
        let old = std::mem::take(marked);
        let Some(spec) = self.spec.as_mut() else {
            return;
        };
        spec.refused_fields.retain(|field| !old.contains(field));
        spec.diagnostics.retain(|told| told.code != DEFECT_NOTE);
        // A field that the tool itself refuses stays red after the defects go away.
        let is_new = |field: &String| !spec.refused_fields.contains(field);
        *marked = fields.into_iter().filter(is_new).collect();
        spec.refused_fields.extend(marked.iter().cloned());
        if let Some(note) = defect_note(defects) {
            controls::push_unique_diagnostic(spec, note);
        }
    }

    /// Let the user change the field `id` of the open panel, or only see it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Modify.Fillet", "Fillet"));
    /// panel.set_field_enabled("chain", false);
    /// assert!(panel.active_spec().unwrap().disabled_fields.contains("chain"));
    /// ```
    pub fn set_field_enabled(&mut self, id: &str, enabled: bool) {
        if let Some(spec) = self.spec.as_mut() {
            spec.set_enabled(id, enabled);
        }
    }
}

/// Write `value` into the disabled text row that `is_row` selects by its field and its label; the
/// answer is the field.
fn write_row(
    spec: &mut PropertyPanelSpec,
    is_row: impl Fn(&str, &str) -> bool,
    value: &str,
) -> Option<String> {
    let disabled = &spec.disabled_fields;
    let mut controls = spec.sections.iter_mut().flat_map(|it| &mut it.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::TextInput {
            id,
            label,
            value: shown,
            ..
        } if disabled.contains(id) && is_row(id, label) => {
            *shown = value.to_owned();
            Some(id.clone())
        }
        _ => None,
    })
}

#[cfg(test)]
#[path = "refusal_tests.rs"]
mod tests;

fn defect_note(defects: &[Defect]) -> Option<Diagnostic> {
    let first = defects.first()?.clone();
    let count = defects.len();
    let text = format!("{count} selected item(s), red in the view: no result");
    Some(Diagnostic::new(Severity::Warning, DEFECT_NOTE, text).with_defect(first))
}
