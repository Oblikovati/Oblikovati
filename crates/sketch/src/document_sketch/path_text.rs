// SPDX-License-Identifier: GPL-2.0-only
//! A text that follows a line or an arc of its sketch (#4430).
use super::{DocumentSketchId, DocumentSketches, SketchError};
use crate::kernel::SketchKernelService;
use crate::sketch::{
    Sketch2D, SketchEntityId, SketchGeometryTextLayout, SketchText2D, bind_text_fields,
    geometry_text_path_anchor,
};
use oblikovati_api::types::SketchTextStyle;
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterSheet;

/// tol:chord - finer than one pixel for letters of the usual size.
const PICK_DEFLECTION: f64 = 0.005;

impl DocumentSketches {
    /// Write a text along `path`: a new one, or the existing `text`. `arrange` changes the default
    /// layout. The text uses the start point of the curve, thus it adds no freedom to the sketch.
    /// Returns its identity.
    ///
    /// # Example
    /// `sketches.write_path_text((sketch, None), (style, line), (&parameters, ids), |_| ())?`
    pub fn write_path_text(
        &mut self,
        (sketch, text): (DocumentSketchId, Option<SketchEntityId>),
        (style, path): (SketchTextStyle, SketchEntityId),
        (parameters, ids): (&ParameterSheet, &mut RecipeIdAllocator),
        arrange: impl FnOnce(&mut SketchGeometryTextLayout),
    ) -> Result<SketchEntityId, SketchError> {
        let fields = style.linked_fields.as_deref();
        let bindings = bind_text_fields(fields, |name| parameters.find(name))?;
        let mut layout = SketchGeometryTextLayout::on(path);
        arrange(&mut layout);
        let mut geometry = self.get(sketch)?.geometry().clone();
        let id = match text {
            Some(id) => id,
            None => add_plain_text(&mut geometry, &style, path, ids)?,
        };
        geometry.set_text_on_path(id, (style, bindings), layout)?;
        self.replace_geometry(sketch, geometry)?;
        Ok(id)
    }
}

impl SketchKernelService {
    /// The text on a curve whose letters are nearest to `query` and at most `radius` away, with this
    /// distance. A letter that the kernel cannot draw is not on the screen, thus nobody can pick it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchKernelService};
    /// assert!(SketchKernelService::path_text_near(&Sketch2D::default(), [0.0; 2], 0.1).is_none());
    /// ```
    pub fn path_text_near(
        sketch: &Sketch2D,
        query: [f64; 2],
        radius: f64,
    ) -> Option<(SketchEntityId, f64)> {
        let on_curve = sketch
            .texts()
            .iter()
            .filter(|text| text.geometry_path.is_some());
        let distances = on_curve.filter_map(|text| {
            let paths = Self::sample_entity(sketch, text.id, PICK_DEFLECTION).ok()?;
            let sides = paths.iter().flat_map(|path| path.windows(2));
            let distances = sides.map(|side| distance_to_side(query, [side[0], side[1]]));
            Some((text.id, distances.min_by(f64::total_cmp)?))
        });
        let near = distances.filter(|(_, distance)| *distance <= radius);
        near.min_by(|one, other| one.1.total_cmp(&other.1))
    }
}

fn distance_to_side(at: [f64; 2], [from, to]: [[f64; 2]; 2]) -> f64 {
    let side = [to[0] - from[0], to[1] - from[1]];
    let to_point = [at[0] - from[0], at[1] - from[1]];
    let square = side[0] * side[0] + side[1] * side[1];
    let along = to_point[0] * side[0] + to_point[1] * side[1];
    let part = if square > 0.0 { along / square } else { 0.0 };
    let part = part.clamp(0.0, 1.0);
    (to_point[0] - part * side[0]).hypot(to_point[1] - part * side[1])
}

/// A text without live values at the start of `path`.
fn add_plain_text(
    geometry: &mut Sketch2D,
    style: &SketchTextStyle,
    path: SketchEntityId,
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, SketchError> {
    let anchor = geometry_text_path_anchor(geometry, path)?;
    let id = ids.allocate().map_err(|cause| {
        SketchError::Definition(format!("geometry text: expected a free identity: {cause}"))
    })?;
    let plain = SketchTextStyle {
        linked_fields: None,
        ..style.clone()
    };
    let id = SketchEntityId(id);
    geometry.add_text(SketchText2D::new(id, anchor, plain))?;
    Ok(id)
}

#[cfg(test)]
#[path = "path_text_tests.rs"]
mod tests;
