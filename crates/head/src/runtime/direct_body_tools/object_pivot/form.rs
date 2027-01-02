// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Set Pivot and Center Pivot.
use super::*;
use oblikovati_foundation::Dimension;

pub(super) const AXES: [&str; 3] = ["Pivot X", "Pivot Y", "Pivot Z"];
/// The switches of Set Pivot, in the sequence of `Places`.
pub(super) const TOGGLES: [&str; 3] = ["Rotation pivot", "Scaling pivot", "Move Selection Handle"];
/// The switches of Center Pivot.
pub(super) const ROTATION: &str = "Rotation";
pub(super) const SCALING: &str = "Scaling";
pub(super) const METHOD: &str = "Method";
pub(super) const RESET: &str = "Reset";
/// The names of the lines that show the present pivots.
const SHOWN: [&str; 3] = ["Rotate pivot", "Scale pivot", "Handle"];

/// A length for a field, without the zeros at its end.
pub(super) fn mm_text(mm: f64) -> String {
    let text = format!("{mm:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let text = if text == "-0" { "0" } else { text };
    format!("{text} mm")
}

pub(in crate::runtime::direct_body_tools) fn toggle(name: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: name.into(),
        label: name.into(),
        checked,
    }
}

pub(in crate::runtime::direct_body_tools) fn length(
    name: &str,
    expression: &str,
) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: name.into(),
        label: name.into(),
        dimension: Dimension::Length,
        expression: expression.into(),
        parameter_menu: false,
    }
}

/// One line for a present pivot, such as `Scale pivot: 1 2 3 mm`.
fn shown_line(name: &str, place: [f64; 3]) -> PanelControlSpec {
    let [x, y, z] = place.map(|cm| mm_text(cm * MM_IN_CM).replace(" mm", ""));
    PanelControlSpec::Note {
        id: name.into(),
        text: format!("{name}: {x} {y} {z} mm"),
    }
}

pub(in crate::runtime::direct_body_tools) fn reset_button() -> PanelControlSpec {
    PanelControlSpec::Button {
        id: RESET.into(),
        label: RESET.into(),
        enabled: true,
    }
}

impl ObjectPivotTool {
    /// Take one edit of the panel; `false` for a field that is not in it.
    pub(super) fn edit(&mut self, name: &str, value: &PanelValue) -> bool {
        match value {
            _ if name == RESET => {
                let run = self.run;
                *self = Self {
                    run,
                    ..Self::default()
                };
                true
            }
            PanelValue::Expression(text) => self.type_axis(name, text),
            PanelValue::Toggle(is_on) => self.switch(name, *is_on),
            PanelValue::Choice(method) if name == METHOD => {
                let known = CENTERS.into_iter().find(|it| it == method);
                self.method = known.unwrap_or(self.method);
                known.is_some()
            }
            _ => false,
        }
    }

    fn type_axis(&mut self, name: &str, text: &str) -> bool {
        let Some(axis) = AXES.iter().position(|axis| *axis == name) else {
            return false;
        };
        text.clone_into(&mut self.place[axis]);
        self.is_typed = true;
        true
    }

    fn switch(&mut self, name: &str, is_on: bool) -> bool {
        let names = [ROTATION, SCALING];
        let of_center = names.iter().position(|it| *it == name);
        let index = of_center.or_else(|| TOGGLES.iter().position(|it| *it == name));
        if let Some(index) = index {
            self.moves[index] = is_on;
        }
        index.is_some()
    }

    pub(super) fn panel(&self, tool: &PivotTool) -> PropertyPanelSpec {
        let title = format!("{} Options", tool.name);
        let mut controls = match tool.finds_center {
            true => self.center_controls(),
            false => self.set_controls(),
        };
        let shown = self.shown.into_iter().flatten().zip(SHOWN);
        controls.extend(shown.map(|(place, name)| shown_line(name, place)));
        controls.push(reset_button());
        let mut panel = PropertyPanelSpec::new(tool.command, title.clone());
        panel.sections = vec![PanelSection {
            id: "pivot".into(),
            title,
            collapsed: false,
            controls,
        }];
        panel
    }

    fn set_controls(&self) -> Vec<PanelControlSpec> {
        let fields = AXES.iter().zip(&self.place);
        let fields = fields.map(|(name, text)| length(name, text));
        let switches = TOGGLES.iter().zip(self.moves);
        let switches = switches.map(|(name, is_on)| toggle(name, is_on));
        fields.chain(switches).collect()
    }

    fn center_controls(&self) -> Vec<PanelControlSpec> {
        let method = PanelControlSpec::EnumChoice {
            id: METHOD.into(),
            label: METHOD.into(),
            options: CENTERS.map(String::from).into(),
            selected: self.method.into(),
            radio: false,
        };
        let [rotate, scale, _] = self.moves;
        vec![toggle(ROTATION, rotate), toggle(SCALING, scale), method]
    }
}
