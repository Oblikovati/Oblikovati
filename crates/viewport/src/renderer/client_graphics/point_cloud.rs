// SPDX-License-Identifier: GPL-2.0-only
//! Draw the points of the laser scans in one vertex array.

use super::{
    super::RenderView,
    arrays::{array, linear},
    bring_forward,
    marks::point_aspect,
};
use crate::{ViewportCloudPoint, ViewportPointMark, renderer::sketch_structure::SketchStructure};
use martensite_tkernel::{ncollection::Vec4, standard::Handle};
use martensite_tkservice::graphic3d::*;

/// Half the width of a point, in pixels.
const REACH: f64 = 1.;
const WHITE: [f32; 4] = [1.; 4];

impl RenderView {
    /// Replace all scan points; false when there were none and there are none now.
    pub(crate) fn point_cloud(&mut self, points: &[ViewportCloudPoint]) -> Result<bool, String> {
        let had = self.client_graphics.scan.take().is_some();
        if points.is_empty() {
            return Ok(had);
        }
        let structure = SketchStructure(
            Graphic3dStructure::new(&self.viewer.structure_manager(), &Handle::default())
                .map_err(|cause| cause.to_string())?,
        );
        let group = structure.0.new_group().map_err(|cause| cause.to_string())?;
        let style = point_aspect(ViewportPointMark::Square, REACH, linear(WHITE)?)?;
        bring_forward(&style, 0);
        group.set_group_primitives_aspect(&Handle::new(style).cast());
        group.add_primitive_array(&vertices(points)?.cast(), true);
        structure.0.display();
        self.client_graphics.scan = Some(structure);
        Ok(true)
    }
}

fn vertices(points: &[ViewportCloudPoint]) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let kind = Graphic3dTypeOfPrimitiveArray::Points;
    let vertices = array(kind, points.len(), GRAPHIC3D_ARRAY_FLAGS_VERTEX_COLOR)?;
    let levels = linear_levels()?;
    for point in points {
        let [x, y, z] = point.at;
        let index = vertices
            .add_vertex(x, y, z)
            .map_err(|cause| cause.to_string())?;
        let [r, g, b] = point.color.map(|channel| levels[usize::from(channel)]);
        let colored = vertices.set_vertex_color4(index, Vec4::new(r, g, b, u8::MAX));
        colored.map_err(|cause| cause.to_string())?;
    }
    Ok(vertices)
}

/// The linear channel for each sRGB channel. A table is much faster than a conversion of each
/// point.
fn linear_levels() -> Result<[u8; 256], String> {
    let mut levels = [0; 256];
    for (level, channel) in levels.iter_mut().zip(0_u8..=u8::MAX) {
        let gray = f32::from(channel) / 255.;
        let color = linear([gray, gray, gray, 1.])?;
        *level = (color.rgb().red() * 255.).round() as u8;
    }
    Ok(levels)
}
