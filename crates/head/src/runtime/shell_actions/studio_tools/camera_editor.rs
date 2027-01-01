// SPDX-License-Identifier: GPL-2.0-only
//! The Camera Editor: the focal length and the angle of view of the window in front (#4405).

use super::text_field;
use crate::runtime::{DesktopRuntime, object_looks};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.CameraEditor";
const TITLE: &str = "Camera Editor";
const FOCAL_LENGTH: &str = "Focal Length";
const ANGLE: &str = "Angle of View";
/// Half of the width and of the height of the film, in millimeters.
const HALF_FILM: [f64; 2] = [18.0, 12.0];
const FOCAL_LENGTHS: [f64; 2] = [2.5, 3500.0];

/// The horizontal angle of view in degrees, as on a film with a width of 36 mm.
fn angle_of(focal_length: f64) -> f64 {
    2.0 * (HALF_FILM[0] / focal_length).atan().to_degrees()
}

fn focal_length_of_angle(angle: f64) -> f64 {
    HALF_FILM[0] / (angle.to_radians() * 0.5).tan()
}

/// The camera of the document has the vertical angle.
fn vertical_angle_of(focal_length: f64) -> f64 {
    2.0 * (HALF_FILM[1] / focal_length).atan().to_degrees()
}

fn focal_length_of_vertical(angle: f64) -> f64 {
    HALF_FILM[1] / (angle.to_radians() * 0.5).tan()
}

fn number_in(field: &str, text: &str, unit: &str) -> Result<f64, String> {
    let number = text.trim().trim_end_matches(unit).trim().parse().ok();
    let number = number.filter(|it: &f64| it.is_finite() && *it > 0.0);
    number.ok_or_else(|| format!("{field} {text:?}: expected a number of {unit} above zero"))
}

/// Read one of the two fields as a focal length. Values out of the range go to its limit.
fn focal_length_in(field: &str, text: &str) -> Result<f64, String> {
    let wanted = if field == ANGLE {
        let angle = number_in(ANGLE, text, "deg")?;
        if angle >= 180.0 {
            return Err(format!("{ANGLE} {text:?}: expected less than 180 deg"));
        }
        focal_length_of_angle(angle)
    } else {
        number_in(FOCAL_LENGTH, text, "mm")?
    };
    Ok(wanted.clamp(FOCAL_LENGTHS[0], FOCAL_LENGTHS[1]))
}

fn value_text(field: &str, focal_length: f64) -> String {
    match field {
        ANGLE => format!("{:.2} deg", angle_of(focal_length)),
        _ => format!("{focal_length:.2} mm"),
    }
}

fn panel_of(focal_length: f64) -> PropertyPanelSpec {
    let fields = [FOCAL_LENGTH, ANGLE];
    let controls = fields.map(|field| text_field(field, value_text(field, focal_length)));
    object_looks::options_panel([COMMAND, TITLE], controls.to_vec())
}

fn write_field(panel: &mut PropertyPanelSpec, field: &str, text: &str) {
    let controls = panel.sections.iter_mut().flat_map(|it| &mut it.controls);
    for control in controls {
        if let PanelControlSpec::TextInput { id, value, .. } = control
            && id == field
        {
            *value = text.into();
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A parallel view has no focal length.
    pub(super) fn open_camera_editor(&mut self) -> Result<(), String> {
        if self.workspace.active_document_id().is_none() {
            return Err(format!("{TITLE}: expected an open document"));
        }
        let camera = self.workspace.camera();
        if camera.orthographic {
            return Err(format!("{TITLE}: expected a perspective view"));
        }
        let panel = panel_of(focal_length_of_vertical(camera.fov_degrees));
        self.frame.studio_tools.camera_field = None;
        self.open_studio_panel(panel);
        Ok(())
    }

    /// The other field and the view follow while the user types. The typed text stays as it is.
    pub(super) fn edit_camera_field(
        &mut self,
        mut panel: PropertyPanelSpec,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        let fields = [[FOCAL_LENGTH, ANGLE], [ANGLE, FOCAL_LENGTH]];
        let found = fields.into_iter().find(|[own, _]| *own == field);
        let (Some([own, other]), PanelValue::Text(text)) = (found, value) else {
            return false;
        };
        write_field(&mut panel, own, text);
        if let Ok(focal_length) = focal_length_in(own, text) {
            write_field(&mut panel, other, &value_text(other, focal_length));
            self.use_focal_length(focal_length);
        }
        self.frame.studio_tools.camera_field = Some(own);
        self.shell.update_property_panel(panel);
        true
    }

    fn use_focal_length(&mut self, focal_length: f64) {
        self.workspace.camera_mut().fov_degrees = vertical_angle_of(focal_length);
        self.sync_camera_from_workspace();
    }

    /// The field that the user changed last gives the exact value; the other one is rounded.
    pub(super) fn accept_camera(&mut self, panel: &PropertyPanelSpec) -> Result<String, String> {
        if let Some(field) = self.frame.studio_tools.camera_field {
            let focal_length = focal_length_in(field, object_looks::text_of(panel, field)?)?;
            self.use_focal_length(focal_length);
        }
        Ok("Ready".into())
    }
}
