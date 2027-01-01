// SPDX-License-Identifier: GPL-2.0-only
//! Anti-alias of the shaded faces and of the lines, and the line widths of the view (#4405).
//!
//! The renderer has one number of samples for the complete picture. Thus the larger number of the two
//! settings smooths a view that has faces and lines.

use super::{DesktopRuntime, number_of, options_panel};
use crate::runtime::work_overlay::WorkOverlay;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_viewport::ViewportFaces;
use oblikovati_workspace::DocumentFiles;

const SHADED: &str = "View.ShadedAntiAlias";
const WIREFRAME: &str = "View.WireframeAntiAlias";
/// The labels of the fields, which are also their names.
const IS_ON: &str = "Anti-Alias";
const SAMPLES: &str = "Hardware Anti-Alias";
const SINGLE: &str = "Single Line Width";
const DOUBLE: &str = "Double Line Width";
const CHOICES: [&str; 4] = ["4x", "8x", "16x", "32x"];
const START_SAMPLES: i32 = 4;
/// The smallest and the largest width of a line in pixels.
const WIDTHS: [f32; 2] = [1.0, 20.0];

/// One setting: the faces have one, and the lines have one.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Smoothing {
    is_on: bool,
    samples: i32,
}

impl Default for Smoothing {
    fn default() -> Self {
        Self {
            is_on: false,
            samples: START_SAMPLES,
        }
    }
}

impl Smoothing {
    fn used(self) -> i32 {
        if self.is_on { self.samples } else { 0 }
    }
}

#[derive(Debug, Default)]
pub(in crate::runtime) struct AntiAlias {
    faces: Smoothing,
    lines: Smoothing,
    /// The largest number of samples of the graphics card; `None` before the first picture.
    limit: Option<i32>,
    has_warned: bool,
}

impl AntiAlias {
    /// The samples for each pixel of a picture, or 0 without anti-alias.
    /// A view without edges also has lines: the curves, the sketches, and the work features.
    fn samples_for(&self, faces: ViewportFaces) -> i32 {
        let has_faces = matches!(faces, ViewportFaces::Lit | ViewportFaces::Gray);
        let of_faces = if has_faces { self.faces.used() } else { 0 };
        of_faces.max(self.lines.used())
    }

    /// The number of samples that the graphics card has, and the warning when it is not `wanted`.
    /// The user sees the warning one time.
    fn supported(&mut self, wanted: i32) -> (i32, Option<String>) {
        let limit = self.limit.unwrap_or(wanted);
        if wanted <= limit {
            return (wanted, None);
        }
        let warning = format!(
            "The graphics card has at most {limit} samples: the view uses {limit} and not {wanted}"
        );
        let is_first = !std::mem::replace(&mut self.has_warned, true);
        (limit, is_first.then_some(warning))
    }
}

fn smoothing_panel([command, title]: [&str; 2], now: Smoothing) -> PropertyPanelSpec {
    let switch = PanelControlSpec::Toggle {
        id: IS_ON.into(),
        label: IS_ON.into(),
        checked: now.is_on,
    };
    let samples = PanelControlSpec::EnumChoice {
        id: SAMPLES.into(),
        label: SAMPLES.into(),
        options: CHOICES.map(String::from).into(),
        selected: format!("{}x", now.samples),
        radio: false,
    };
    options_panel([command, title], vec![switch, samples])
}

fn limit_note(limit: i32) -> PanelControlSpec {
    PanelControlSpec::Note {
        id: "limit".into(),
        text: format!("The graphics card has at most {limit} samples."),
    }
}

fn width_field(label: &str, width: f32) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: label.into(),
        label: label.into(),
        value: width.to_string(),
        required: true,
    }
}

fn smoothing_of(panel: &PropertyPanelSpec) -> Result<Smoothing, String> {
    let controls = || panel.sections.iter().flat_map(|section| &section.controls);
    let is_on = controls().any(|it| matches!(it, PanelControlSpec::Toggle { checked: true, .. }));
    let chosen = controls().find_map(|it| match it {
        PanelControlSpec::EnumChoice { selected, .. } => Some(selected.as_str()),
        _ => None,
    });
    let samples = chosen.and_then(|text| text.strip_suffix('x')?.parse().ok());
    let samples =
        samples.ok_or_else(|| format!("{SAMPLES} {chosen:?}: expected one of {CHOICES:?}"))?;
    Ok(Smoothing { is_on, samples })
}

impl WorkOverlay {
    /// Draw the lines from number `first` with `width` pixels.
    pub(in crate::runtime) fn set_width_from(&mut self, first: usize, width: f32) {
        for line in &mut self.lines[first..] {
            line.width = width;
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn anti_alias_panel(&self, command: &str) -> Option<PropertyPanelSpec> {
        let looks = &self.frame.object_looks;
        let state = &looks.anti_alias;
        let mut panel = match command {
            SHADED => smoothing_panel([SHADED, "Shaded Anti-Alias"], state.faces),
            WIREFRAME => smoothing_panel([WIREFRAME, "Wireframe Anti-Alias"], state.lines),
            _ => return None,
        };
        let controls = &mut panel.sections[0].controls;
        controls.extend(state.limit.map(limit_note));
        if command == WIREFRAME {
            let widths = [(SINGLE, looks.curve_width), (DOUBLE, looks.picked_width)];
            controls.extend(widths.map(|(label, width)| width_field(label, width)));
        }
        Some(panel)
    }

    pub(super) fn anti_alias_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|it| [SHADED, WIREFRAME].contains(&it.command_id.as_str()))
    }

    /// Accept the panel; `false` when another panel is open. A wrong number keeps it open.
    pub(super) fn commit_anti_alias_panel(&mut self, keep_open: bool) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.anti_alias_panel_is_open()) else {
            return false;
        };
        match self.apply_anti_alias(&panel) {
            Err(cause) => {
                let diagnostic = Diagnostic::new(Severity::Error, &panel.command_id, &cause);
                self.shell.property_panel_mut().push_diagnostic(diagnostic);
                self.status_message = cause;
            }
            Ok(()) if keep_open => {}
            Ok(()) => self.shell.close_property_panel(),
        }
        true
    }

    fn apply_anti_alias(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let mut wanted = smoothing_of(panel)?;
        if panel.command_id == WIREFRAME {
            self.apply_line_widths(panel)?;
        }
        let state = &mut self.frame.object_looks.anti_alias;
        if wanted.is_on {
            let (samples, warning) = state.supported(wanted.samples);
            wanted.samples = samples;
            let usual = || format!("{}: {samples} samples", panel.title);
            self.status_message = warning.unwrap_or_else(usual);
        }
        match panel.command_id.as_str() {
            WIREFRAME => state.lines = wanted,
            _ => state.faces = wanted,
        }
        Ok(())
    }

    fn apply_line_widths(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let looks = &mut self.frame.object_looks;
        let single = number_of(panel, SINGLE, WIDTHS)?;
        looks.picked_width = number_of(panel, DOUBLE, WIDTHS)?;
        looks.curve_width = single;
        Ok(())
    }

    /// The samples for each pixel of a picture with these faces.
    pub(in crate::runtime) fn samples_for(&self, faces: ViewportFaces) -> i32 {
        self.frame.object_looks.anti_alias.samples_for(faces)
    }

    /// Keep what the graphics card can do, for the next choice of the user.
    pub(in crate::runtime) fn keep_sample_limit(&mut self, limit: i32) {
        self.frame.object_looks.anti_alias.limit = Some(limit);
    }
}

#[cfg(test)]
#[path = "anti_alias_tests.rs"]
mod tests;
