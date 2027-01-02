// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a tool of the view, with the numbers of the camera (#4405).

use super::{Change, MM_PER_CM, ViewTool, grid::GridPreset, true_scale};
use crate::runtime::{DesktopRuntime, navigation::ViewFrame};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_workspace::{CameraState, DocumentFiles};

/// The three vectors of the camera, each with a field for X, Y and Z.
const VECTORS: [&str; 3] = ["Eye", "View", "Up"];
const AXES: [&str; 3] = ["X", "Y", "Z"];
const ZOOM: &str = "Zoom";
pub(super) const RESET: &str = "Reset";
/// The angles that the camera can have, in degrees.
const ZOOMS: [f64; 2] = [5.0, 120.0];

fn field_name(vector: usize, axis: usize) -> String {
    format!("{} {}", VECTORS[vector], AXES[axis])
}

pub(super) fn field(label: String, value: String) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: label.clone(),
        label,
        value,
        required: true,
    }
}

/// The vectors are in millimeters, and the up vector is a direction.
fn camera_form(tool: &ViewTool, camera: &CameraState) -> PropertyPanelSpec {
    let lengths = [camera.eye, camera.target].map(|at| at.map(|part| part * MM_PER_CM));
    let vectors = [lengths[0], lengths[1], camera.up];
    let places = (0..3).flat_map(|vector| (0..3).map(move |axis| (vector, axis)));
    let fields = places.map(|(vector, axis)| {
        let value = format!("{:.4}", vectors[vector][axis]);
        field(field_name(vector, axis), value)
    });
    let mut controls: Vec<_> = fields.collect();
    controls.push(field(ZOOM.into(), format!("{:.4}", camera.fov_degrees)));
    controls.push(button(RESET));
    panel(tool, format!("{} Options", tool.name), controls)
}

pub(super) fn button(label: &str) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: label.into(),
        label: label.into(),
        enabled: true,
    }
}

pub(super) fn switch(label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: label.into(),
        label: label.into(),
        checked,
    }
}

/// Radio buttons with the first option on.
pub(super) fn radio(label: &str, options: &[&str]) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: label.into(),
        label: label.into(),
        options: options.iter().map(|option| (*option).into()).collect(),
        selected: options[0].into(),
        radio: true,
    }
}

pub(super) fn is_on(panel: &PropertyPanelSpec, name: &str) -> bool {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.any(|control| matches!(control, PanelControlSpec::Toggle { id, checked: true, .. } if id == name))
}

pub(super) fn choice_in(panel: &PropertyPanelSpec, name: &str) -> Option<String> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } if id == name => Some(selected.clone()),
        _ => None,
    })
}

pub(super) fn panel(
    tool: &ViewTool,
    title: String,
    controls: Vec<PanelControlSpec>,
) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(tool.command, title);
    panel.sections.push(PanelSection {
        id: "main".into(),
        title: "Options".into(),
        collapsed: false,
        controls,
    });
    panel
}

pub(super) fn text_in(panel: &PropertyPanelSpec, name: &str) -> Option<String> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::TextInput { id, value, .. } if id == name => Some(value.trim().into()),
        _ => None,
    })
}

pub(super) fn number_in(panel: &PropertyPanelSpec, name: &str) -> Result<f64, String> {
    let absent = || format!("{}: expected the field {name:?}", panel.title);
    let text = text_in(panel, name).ok_or_else(absent)?;
    let number = text.parse().ok().filter(|value: &f64| value.is_finite());
    number.ok_or_else(|| format!("{name} {text:?}: expected a number"))
}

fn vectors_in(panel: &PropertyPanelSpec) -> Result<[[f64; 3]; 3], String> {
    let mut vectors = [[0.0; 3]; 3];
    for (vector, parts) in vectors.iter_mut().enumerate() {
        for (axis, part) in parts.iter_mut().enumerate() {
            *part = number_in(panel, &field_name(vector, axis))?;
        }
    }
    Ok(vectors)
}

fn zoom_in(panel: &PropertyPanelSpec) -> Result<f64, String> {
    let zoom = number_in(panel, ZOOM)?;
    let is_valid = (ZOOMS[0]..=ZOOMS[1]).contains(&zoom);
    let message = || format!("{ZOOM} {zoom}: expected an angle from 5 to 120");
    is_valid.then_some(zoom).ok_or_else(message)
}

/// The camera of the form with the projection of `present`.
fn camera_of(panel: &PropertyPanelSpec, present: &CameraState) -> Result<CameraState, String> {
    let [eye, target, up] = vectors_in(panel)?;
    let camera = CameraState {
        eye: eye.map(|part| part / MM_PER_CM),
        target: target.map(|part| part / MM_PER_CM),
        up,
        fov_degrees: zoom_in(panel)?,
        ..present.clone()
    };
    let has_direction = ViewFrame::of(&camera).is_some();
    let message = "Eye, View and Up: expected an eye away from the view, and an up vector that is \
                   not along the view direction";
    has_direction
        .then_some(camera)
        .ok_or_else(|| message.into())
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show the numbers of the view now. A tool without a form shows nothing.
    pub(super) fn show_view_form(&mut self, tool: &ViewTool) {
        let is_open = self.view_form_is_open();
        let form = match tool.change {
            Change::Display if is_open => return,
            Change::Display => true_scale::usual_panel(tool),
            Change::Grid => self.front_grid_preset().panel(tool),
            change if change.has_camera_form() => camera_form(tool, self.workspace.camera()),
            _ => return,
        };
        if is_open {
            self.shell.update_property_panel(form);
        } else {
            self.shell.open_property_panel(form);
        }
    }

    pub(in crate::runtime) fn view_form_is_open(&self) -> bool {
        let Some(tool) = self.frame.view_tools.tool else {
            return false;
        };
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| spec.command_id == tool.command)
    }

    /// Give an edit to the open panel of the view or of a mark in it; `false` when another panel is
    /// open.
    pub(in crate::runtime) fn edit_window_panel(&mut self, name: &str, value: &PanelValue) -> bool {
        self.edit_mirror_panel(name, value)
            || self.edit_evaluation_panel(name, value)
            || self.edit_view_form(name, value)
            || self.edit_pick_panel(name, value)
            || self.edit_cv_panel(name, value)
            || self.edit_transform_panel(name, value)
            || self.edit_move_panel(name, value)
            || self.edit_pivot_panel(name, value)
            || self.edit_vector_panel(name, value)
            || self.edit_construction_panel(name, value)
            || self.edit_stroke_panel(name, value)
            || self.edit_set_lister(name, value)
    }

    /// Reset reads the camera again, and the other fields wait for OK. `false` when another panel
    /// is open.
    pub(super) fn edit_view_form(&mut self, name: &str, value: &PanelValue) -> bool {
        let Some(tool) = self
            .frame
            .view_tools
            .tool
            .filter(|_| self.view_form_is_open())
        else {
            return false;
        };
        if tool.change == Change::Display {
            self.edit_calibration(tool, name, value);
        } else if name == RESET && tool.change == Change::Grid {
            let usual = GridPreset::default().panel(tool);
            self.shell.update_property_panel(usual);
        } else if name == RESET {
            self.show_view_form(tool);
        }
        true
    }

    /// Accept the panel; `false` when another panel is open. A wrong number keeps it open.
    pub(in crate::runtime) fn commit_view_form(&mut self, keep_open: bool) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.view_form_is_open()) else {
            return false;
        };
        match self.accept_view_form(&panel) {
            Err(cause) => {
                let diagnostic = Diagnostic::new(Severity::Error, &panel.command_id, &cause);
                self.shell.property_panel_mut().push_diagnostic(diagnostic);
                self.status_message = cause;
            }
            Ok(()) if keep_open => {}
            Ok(()) => {
                self.frame.view_tools.stop();
                self.shell.close_property_panel();
                self.status_message = "Ready".into();
            }
        }
        true
    }

    fn accept_view_form(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        if panel.command_id == true_scale::CALIBRATION {
            return self.accept_calibration(panel);
        }
        if self
            .frame
            .view_tools
            .tool
            .is_some_and(|it| it.change == Change::Grid)
        {
            return self.accept_grid(panel);
        }
        let next = camera_of(panel, self.workspace.camera())?;
        self.remember_view();
        self.show_view(next);
        Ok(())
    }
}

#[cfg(test)]
#[path = "form_tests.rs"]
mod tests;
