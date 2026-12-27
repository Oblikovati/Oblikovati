// SPDX-License-Identifier: GPL-2.0-only
//! Declarative document editor for `Freeform.AlignForm`: align a freeform cage to a target plane
//! (#4424).

mod apply;
#[cfg(test)]
mod tests;

use crate::{
    PartDocument,
    document_editor::{DocumentEditor, EditorTool, EditorValues},
    eval::EvaluatedPart,
};
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec, SelectorKind,
};
use oblikovati_foundation::{Diagnostic, DomainError, Severity};

pub(crate) const COMMAND: &str = "Freeform.AlignForm";

const MODE_VERTEX: &str = "Vertex";
const MODE_SYMMETRY: &str = "Symmetry Plane";
const MODES: [&str; 2] = [MODE_VERTEX, MODE_SYMMETRY];

const FIELD_MODE: &str = "mode";
const FIELD_GEOMETRY: &str = "geometry";
const FIELD_TARGET_PLANE: &str = "target_plane";
const FIELD_FLIP: &str = "flip";

impl PartDocument {
    pub(crate) fn align_form_editor(
        &self,
        _evaluated: &EvaluatedPart,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        Ok(Box::new(EditorTool(AlignFormEditor::default())))
    }

    /// Align the selected freeform cage to the chosen target plane on this part document.
    pub(crate) fn adopt_align_form(&mut self, values: &EditorValues) -> Result<(), DomainError> {
        apply::adopt(self, values)
    }
}

struct AlignFormEditor {
    mode: String,
    geometry: Vec<String>,
    target_plane: Vec<String>,
    flip: bool,
}

impl Default for AlignFormEditor {
    fn default() -> Self {
        Self {
            mode: MODE_VERTEX.into(),
            geometry: Vec::new(),
            target_plane: Vec::new(),
            flip: false,
        }
    }
}

impl AlignFormEditor {
    fn controls(&self) -> Vec<PanelControlSpec> {
        vec![
            mode_control(&self.mode),
            selector_control(
                FIELD_GEOMETRY,
                "Geometry",
                SelectorKind::AnyEntity,
                &self.geometry,
            ),
            selector_control(
                FIELD_TARGET_PLANE,
                "Target Plane",
                SelectorKind::WorkPlane,
                &self.target_plane,
            ),
            flip_control(self.flip),
        ]
    }

    fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        if self.geometry.is_empty() {
            out.push(Diagnostic::new(
                Severity::Error,
                "P009",
                "Select freeform geometry to align",
            ));
        }
        if self.target_plane.is_empty() {
            out.push(Diagnostic::new(
                Severity::Error,
                "P009",
                "Select a target plane",
            ));
        }
        out
    }
}

impl DocumentEditor for AlignFormEditor {
    const COMMAND: &'static str = COMMAND;
    const NAME: &'static str = "Align Form";
    const PROMPT: &'static str = "Select freeform geometry and target plane to align";
    const DONE: &'static str = "Aligned freeform body";

    fn panel(&self) -> PropertyPanelSpec {
        let mut spec = PropertyPanelSpec::new(COMMAND, Self::NAME);
        spec.actions.can_apply = false;
        spec.sections = vec![PanelSection {
            id: "align_form".into(),
            title: "Align Form".into(),
            collapsed: false,
            controls: self.controls(),
        }];
        spec.diagnostics = self.diagnostics();
        spec
    }

    fn edit(&mut self, field: &str, value: PanelValue) -> Result<(), String> {
        match (field, value) {
            (FIELD_MODE, PanelValue::Choice(c)) if MODES.contains(&c.as_str()) => self.mode = c,
            (FIELD_GEOMETRY, PanelValue::Selection(items)) => self.geometry = items,
            (FIELD_TARGET_PLANE, PanelValue::Selection(items)) => self.target_plane = items,
            (FIELD_FLIP, PanelValue::Toggle(flag)) => self.flip = flag,
            (other, val) => {
                return Err(format!(
                    "Align Form field {other:?} value {val:?}: unexpected input"
                ));
            }
        }
        Ok(())
    }

    fn values(&self) -> EditorValues {
        EditorValues::from([
            (FIELD_MODE.into(), PanelValue::Choice(self.mode.clone())),
            (
                FIELD_GEOMETRY.into(),
                PanelValue::Selection(self.geometry.clone()),
            ),
            (
                FIELD_TARGET_PLANE.into(),
                PanelValue::Selection(self.target_plane.clone()),
            ),
            (FIELD_FLIP.into(), PanelValue::Toggle(self.flip)),
        ])
    }
}

fn mode_control(selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: FIELD_MODE.into(),
        label: "Mode".into(),
        options: MODES.map(String::from).to_vec(),
        selected: selected.into(),
        radio: true,
    }
}

fn flip_control(checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: FIELD_FLIP.into(),
        label: "Flip".into(),
        checked,
    }
}

fn selector_control(
    id: &str,
    label: &str,
    kind: SelectorKind,
    selected: &[String],
) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        selected_count: selected.len(),
        min_count: 1,
        max_count: Some(1),
    }
}
