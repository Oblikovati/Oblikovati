// SPDX-License-Identifier: GPL-2.0-only
//! Xray: the curves behind the faces are in the picture with dashes, and a click takes them (#4405).

use super::{
    DesktopRuntime,
    object_looks::{ShownLines, number_of, options_panel},
    work_overlay::WorkOverlay,
};
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_viewport::ViewportDatumAxis;
use oblikovati_workspace::{CameraState, DocumentFiles};

const COMMAND: &str = "View.Xray";
/// The labels of the fields, which are also their names.
const CURVES: &str = "Curves";
const VISIBILITY: &str = "Visibility";
/// How opaque a hidden line is at the start; 1 is fully opaque. With 0.15 a curve
/// changes a white face by only 34 of 255 (calculated).
const START_VISIBILITY: f64 = 0.5;

fn xray_panel(opacity: Option<f64>) -> PropertyPanelSpec {
    let curves = PanelControlSpec::Toggle {
        id: CURVES.into(),
        label: CURVES.into(),
        checked: opacity.is_some(),
    };
    let visibility = PanelControlSpec::TextInput {
        id: VISIBILITY.into(),
        label: VISIBILITY.into(),
        value: opacity.unwrap_or(START_VISIBILITY).to_string(),
        required: true,
    };
    options_panel([COMMAND, "Xray"], vec![curves, visibility])
}

fn is_on(panel: &PropertyPanelSpec) -> bool {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.any(|control| matches!(control, PanelControlSpec::Toggle { checked: true, .. }))
}

impl WorkOverlay {
    /// Draw `lines` with dashes over the faces. The usual line covers the dashes where no face
    /// hides it.
    pub(super) fn add_seen_through(
        &mut self,
        lines: &[[[f64; 3]; 2]],
        color: &Rgba,
        (width, opacity): (f32, f32),
    ) {
        let drawn = lines.iter().filter(|[start, end]| start != end);
        self.lines.extend(drawn.map(|endpoints| ViewportDatumAxis {
            endpoints: *endpoints,
            color: Rgba {
                a: opacity,
                ..color.clone()
            },
            width,
            selected: false,
            over_faces: true,
        }));
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_xray_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        if !self.is_active_part() {
            return Err("Xray: expected an open part".into());
        }
        self.dismiss_all_domain_panels(true);
        let opacity = self.workspace.camera().optics.xray;
        self.shell.open_property_panel(xray_panel(opacity));
        Ok(true)
    }

    pub(super) fn xray_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| spec.command_id == COMMAND)
    }

    /// `false` when another panel is open. A wrong number keeps the panel open.
    pub(super) fn commit_xray_panel(&mut self, keep_open: bool) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.xray_panel_is_open()) else {
            return false;
        };
        match number_of(&panel, VISIBILITY, [0.0, 1.0]) {
            Err(cause) => {
                let diagnostic = Diagnostic::new(Severity::Error, COMMAND, &cause);
                self.shell.property_panel_mut().push_diagnostic(diagnostic);
                self.status_message = cause;
            }
            Ok(visibility) => self.accept_xray((is_on(&panel), visibility), keep_open),
        }
        true
    }

    /// The view keeps the look, thus the file of the document has it (#4405).
    fn accept_xray(&mut self, (is_on, visibility): (bool, f32), keep_open: bool) {
        // The shortest text of the number has no digits that the user did not type.
        let opacity = visibility.to_string().parse().ok();
        self.workspace.camera_mut().optics.xray = opacity.filter(|_| is_on);
        if !keep_open {
            self.shell.close_property_panel();
        }
    }

    /// How opaque the hidden curves of the front document are; `None` when the user does not see
    /// them, and then a click does not take them.
    pub(super) fn xray_opacity(&self) -> Option<f32> {
        let opacity = self.workspace.camera().optics.xray? as f32;
        (self.is_active_part() && opacity > 0.0).then_some(opacity)
    }

    /// An earlier camera with the present Xray and hidden kinds, which are no part of the view
    /// direction.
    pub(super) fn with_present_looks(&self, mut camera: CameraState) -> CameraState {
        let present = self.workspace.camera().optics;
        (camera.optics.xray, camera.optics.hidden) = (present.xray, present.hidden);
        camera
    }

    /// The looks of the lines in the front window. A window behind it has no Xray.
    pub(super) fn front_lines(&self) -> ShownLines {
        ShownLines {
            xray: self.xray_opacity(),
            ..self.lines_in(self.front_window_id().unwrap_or_default())
        }
    }
}
