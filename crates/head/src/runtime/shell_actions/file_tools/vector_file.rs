// SPDX-License-Identifier: GPL-2.0-only
//! Export Illustrator: the curves of the model, as the view sees them, in an SVG file (#4405).

use super::{DesktopRuntime, FILE_NAME, text_field};
use crate::runtime::object_looks;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_foundation::Vec3;
use oblikovati_workspace::{CameraState, DocumentFiles};
use std::fmt::Write;

pub(super) const COMMAND: &str = "File.ExportIllustrator";
/// The four poles of one cubic Bézier curve, in mm.
type CubicSegment = [[f64; 2]; 4];
const TITLE: &str = "Export Illustrator";
/// The written curves are at most this far from the curves of the model.
const FIT_MM: f64 = 0.005;
/// A quarter of a point.
const STROKE_MM: f64 = 0.088;

pub(super) fn panel() -> PropertyPanelSpec {
    let file = text_field(FILE_NAME, String::new(), true);
    object_looks::options_panel([COMMAND, TITLE], vec![file])
}

/// The directions to the right and up in the view.
pub(in crate::runtime) fn view_directions(camera: &CameraState) -> Result<[[f64; 3]; 2], String> {
    let forward = Vec3::sub(camera.target, camera.eye);
    let right = Vec3::cross(forward, camera.up);
    let length = Vec3::norm(right);
    if length <= f64::EPSILON * Vec3::norm(forward) {
        return Err("expected a camera with a direction up".into());
    }
    let right = right.map(|part| part / length);
    let up = Vec3::cross(right, forward);
    let length = Vec3::norm(up);
    Ok([right, up.map(|part| part / length)])
}

/// The smallest and the largest coordinates of the poles in the file.
fn limits(curves: &[Vec<CubicSegment>]) -> [[f64; 2]; 2] {
    let mut limits = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
    for [x, y] in curves.iter().flatten().flatten() {
        for (axis, value) in [*x, -*y].into_iter().enumerate() {
            limits[0][axis] = limits[0][axis].min(value);
            limits[1][axis] = limits[1][axis].max(value);
        }
    }
    limits
}

/// The y axis of an SVG file points down. A subtraction never gives a negative zero. Six decimals are a millionth of a millimetre.
fn path_data(segments: &[CubicSegment]) -> String {
    let mut data = String::new();
    for (index, [start, poles @ ..]) in segments.iter().enumerate() {
        if index == 0 {
            let _ = write!(data, "M {:.6} {:.6}", start[0], 0.0 - start[1]);
        }
        data.push_str(" C");
        for [x, y] in poles {
            let _ = write!(data, " {x:.6} {:.6}", 0.0 - y);
        }
    }
    data
}

/// One unit of the file is one millimetre.
fn svg_text(curves: &[Vec<CubicSegment>]) -> String {
    let [[left, top], [right, bottom]] = limits(curves);
    let (width, height) = (
        right - left + 2.0 * STROKE_MM,
        bottom - top + 2.0 * STROKE_MM,
    );
    let (x, y) = (left - STROKE_MM, top - STROKE_MM);
    let mut text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" \
         width=\"{width:.6}mm\" height=\"{height:.6}mm\" \
         viewBox=\"{x:.6} {y:.6} {width:.6} {height:.6}\">\n\
         <g fill=\"none\" stroke=\"black\" stroke-width=\"{STROKE_MM}\">\n"
    );
    for curve in curves {
        let _ = writeln!(text, "<path d=\"{}\"/>", path_data(curve));
    }
    text.push_str("</g>\n</svg>\n");
    text
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Without a picked object, all curves of the visible bodies go to the file.
    fn keys_to_draw(&mut self) -> Result<Vec<String>, String> {
        let mut bodies = self.picked_bodies()?;
        if bodies.is_empty() {
            bodies = self.listed_bodies()?;
            bodies.retain(|body| body.visible);
        }
        if bodies.is_empty() {
            return Err(format!("{TITLE}: expected a curve or a body in the part"));
        }
        Ok(bodies.into_iter().map(|body| body.key).collect())
    }

    fn curves_in_view(
        &mut self,
        keys: &[String],
        axes: &[[f64; 3]; 2],
    ) -> Result<Vec<Vec<CubicSegment>>, String> {
        let document = self.document_for_file(TITLE)?;
        let part = self.workspace.evaluate_part(document);
        let part = part.map_err(|cause| cause.to_string())?;
        let curves = part.projected_edges(keys, axes, FIT_MM);
        let curves = curves.map_err(|cause| cause.to_string())?;
        if curves.is_empty() {
            return Err(format!("{TITLE}: each curve is a point in this view"));
        }
        Ok(curves)
    }

    pub(super) fn export_vector_file(
        &mut self,
        panel: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let keys = self.keys_to_draw()?;
        let path = super::with_ending(object_looks::text_of(panel, FILE_NAME)?, "svg");
        let axes = view_directions(self.workspace.camera());
        let axes = axes.map_err(|cause| format!("{TITLE}: {cause}"))?;
        let curves = self.curves_in_view(&keys, &axes)?;
        let written = self
            .workspace
            .write_export_file(&path, svg_text(&curves).as_bytes());
        written.map_err(|cause| cause.to_string())?;
        Ok(format!("Exported {path} with {} curves", curves.len()))
    }
}

#[cfg(test)]
#[path = "vector_file_tests.rs"]
mod tests;
