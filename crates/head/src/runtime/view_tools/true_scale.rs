// SPDX-License-Identifier: GPL-2.0-only
//! The true size of the model on the display: the user measures a line, and the view then shows a
//! model millimeter as a millimeter of the display (#4405).

use super::{MM_PER_CM, ViewTool, angles, form};
use crate::runtime::{DesktopRuntime, prompt_preferences};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::reference_line_view;
use oblikovati_workspace::{CameraState, DocumentFiles};
use std::{
    collections::BTreeMap,
    path::Path,
    time::{Duration, Instant},
};

pub(super) const CALIBRATION: &str = "View.CalibrateTrueScale";
pub(super) const TOGGLE: &str = "View.ToggleTrueScale";
const TOGGLE_NAME: &str = "Toggle 1:1";
const TITLE: &str = "1:1 Control";
const LINE: &str = "Reference Line";
const REFERENCE: &str = "Reference Length";
const DISPLAYED: &str = "Displayed Length";
const CALIBRATE: &str = "Calibrate";
/// The lengths that the line can have, with their millimeters.
const REFERENCES: [(&str, f64); 3] = [("100", 100.0), ("10 cm", 100.0), ("4 in", 101.6)];
const USUAL_DISPLAYED: &str = "10.0000";
/// The scale of a display before the user measures the line: 96 pixels for one inch.
const USUAL_PIXELS_PER_MM: f64 = 96.0 / 25.4;
/// The key of the measured displays in `options.yaml`.
const SECTION: &str = "display_scales";
/// Two views with a smaller difference of their height have the same scale.
const SAME_HEIGHT: f64 = 1e-9;
/// The question to the window system takes time, and a window changes its display rarely.
const DISPLAY_CHECK_PERIOD: Duration = Duration::from_millis(250);

/// The scale of the display, and the view from before the true size.
#[derive(Default)]
pub(super) struct TrueScale {
    /// The pixels for one millimeter of each display that the user measured.
    pixels_per_mm: BTreeMap<String, f64>,
    /// The display that shows the window now; empty when the window system does not tell it.
    display: String,
    display_check: Option<Instant>,
    before: Option<(DocumentId, CameraState)>,
}

/// The line with the length `reference`.
fn line_view(reference: &str) -> PanelControlSpec {
    let mut references = REFERENCES.iter();
    let length = references.find(|entry| entry.0 == reference);
    let pixels = length.map_or(100.0, |entry| entry.1) * USUAL_PIXELS_PER_MM;
    PanelControlSpec::CustomView {
        id: LINE.into(),
        label: LINE.into(),
        view_id: reference_line_view(pixels as f32),
    }
}

/// The panel with a line of the length `reference`.
fn panel(tool: &ViewTool, reference: &str, displayed: &str) -> PropertyPanelSpec {
    let lengths = PanelControlSpec::EnumChoice {
        id: REFERENCE.into(),
        label: REFERENCE.into(),
        options: REFERENCES.map(|entry| entry.0.to_owned()).to_vec(),
        selected: reference.into(),
        radio: false,
    };
    let controls = vec![
        line_view(reference),
        lengths,
        form::field(DISPLAYED.into(), displayed.into()),
        form::button(form::RESET),
        form::button(CALIBRATE),
    ];
    form::panel(tool, TITLE.into(), controls)
}

pub(super) fn usual_panel(tool: &ViewTool) -> PropertyPanelSpec {
    panel(tool, REFERENCES[0].0, USUAL_DISPLAYED)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn edit_calibration(&mut self, tool: &ViewTool, name: &str, value: &PanelValue) {
        let spec = self.shell.property_panel().active_spec().cloned();
        let displayed = spec.and_then(|spec| form::text_in(&spec, DISPLAYED));
        match (name, value) {
            (form::RESET, _) => self.shell.update_property_panel(usual_panel(tool)),
            (REFERENCE, PanelValue::Choice(reference)) => {
                let displayed = displayed.unwrap_or_default();
                let next = panel(tool, reference, &displayed);
                self.shell.update_property_panel(next);
            }
            (CALIBRATE, _) => {
                self.commit_view_form(true);
            }
            _ => {}
        }
    }

    pub(super) fn accept_calibration(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let displayed = form::number_in(panel, DISPLAYED)?;
        self.calibrate_display(displayed)
    }

    /// The line has `displayed` millimeters on the display.
    pub(super) fn calibrate_display(&mut self, displayed: f64) -> Result<(), String> {
        if displayed <= 0.0 {
            return Err(format!(
                "{DISPLAYED} {displayed}: expected a length larger than zero"
            ));
        }
        let mut widgets = self.frame.accessible_widgets.iter();
        let line = widgets.find(|widget| widget.label == LINE);
        let [left, _, right, _] = line.map(|widget| widget.bounds).unwrap_or_default();
        let pixels = f64::from(right - left);
        if pixels <= 0.0 {
            return Err(format!("{LINE}: expected it on the screen, found none"));
        }
        let known = &mut self.frame.view_tools.true_scale;
        let display = known.display.clone();
        known.pixels_per_mm.insert(display, pixels / displayed);
        self.keep_display_scales()
    }

    /// The scale belongs to the display and not to a document, thus the user has it in each
    /// session.
    fn keep_display_scales(&self) -> Result<(), String> {
        let Some(options) = &self.frame.prompt_prefs_path else {
            return Ok(());
        };
        let known = &self.frame.view_tools.true_scale.pixels_per_mm;
        prompt_preferences::save_section(options, SECTION, known)
    }

    /// Read the scales of the displays from the options of the user.
    pub(in crate::runtime) fn load_display_scales(&mut self, options: &Path) -> Result<(), String> {
        let stored = prompt_preferences::load_section(options, SECTION)?;
        let mut known: BTreeMap<String, f64> = stored.unwrap_or_default();
        known.retain(|_, scale| scale.is_finite() && *scale > 0.0);
        self.frame.view_tools.true_scale.pixels_per_mm = known;
        Ok(())
    }

    /// Ask `display_name` for the display of the window, but not in each frame.
    pub(in crate::runtime) fn watch_display(
        &mut self,
        display_name: impl FnOnce() -> Option<String>,
    ) {
        let known = &mut self.frame.view_tools.true_scale;
        let is_recent = |at: Instant| at.elapsed() < DISPLAY_CHECK_PERIOD;
        if known.display_check.is_some_and(is_recent) {
            return;
        }
        known.display_check = Some(Instant::now());
        known.display = display_name().unwrap_or_default();
    }

    /// Show the true size, or the view from before it. A zoom ends the true size, thus the next
    /// toggle shows it again.
    pub(super) fn toggle_true_scale(&mut self) {
        let shown = self.workspace.camera().clone();
        let (next, state) = match self.true_scale_camera(&shown) {
            Ok(next) => self.other_scale(next, shown),
            Err(reason) => {
                self.status_message = format!("{TOGGLE_NAME}: {reason}");
                return;
            }
        };
        self.remember_view();
        self.show_view(next);
        self.status_message = format!("{TOGGLE_NAME}: {state}");
    }

    /// The view from before the true size when `shown` has the true size, and `next` when not.
    fn other_scale(
        &mut self,
        next: CameraState,
        shown: CameraState,
    ) -> (CameraState, &'static str) {
        let document = self.workspace.active_document_id();
        let before = &mut self.frame.view_tools.true_scale.before;
        let is_true = shown.optics == next.optics && has_same_height(&next, &shown);
        match before
            .take()
            .filter(|(it, _)| is_true && Some(*it) == document)
        {
            Some((_, camera)) => (camera, "off"),
            None => {
                *before = document.map(|document| (document, shown));
                (next, "on")
            }
        }
    }

    fn true_scale_camera(&self, camera: &CameraState) -> Result<CameraState, String> {
        if !camera.orthographic {
            return Err("orthographic only".into());
        }
        let known = &self.frame.view_tools.true_scale;
        let pixels_per_mm = known.pixels_per_mm.get(&known.display).copied();
        let pixels_per_mm =
            pixels_per_mm.ok_or("calibrate this display first with Calibrate 1:1")?;
        let height = f64::from(self.view_extent()[1]) / (pixels_per_mm * MM_PER_CM);
        let mut shown = angles::dollied(camera, height / camera.frustum_bounds().0);
        shown.optics.scales = None;
        Ok(shown)
    }
}

fn has_same_height(a: &CameraState, b: &CameraState) -> bool {
    let [a, b] = [a, b].map(|camera| camera.frustum_bounds().0);
    (a - b).abs() <= SAME_HEIGHT * a.abs()
}

#[cfg(test)]
#[path = "true_scale_tests.rs"]
mod tests;
