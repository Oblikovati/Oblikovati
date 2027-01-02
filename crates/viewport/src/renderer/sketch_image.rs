// SPDX-License-Identifier: GPL-2.0-only
//! The images of the sketches: over the solids and the grid, and below the curves (#4430).

use super::sketch_structure::{SketchStructure, layered_structure, plane_frame};
use martensite_tkernel::standard::Handle;
use martensite_tkservice::{
    graphic3d::*,
    image::{ImageFormat, ImagePixMap},
};
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_command_core::SketchRenderPlane;
use std::sync::Arc;

/// The texture coordinates of the lower left, lower right, upper right, and upper left corner.
const TEXELS: [[f32; 2]; 4] = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];

/// The textures of the images on the screen. An image with the same pixels keeps its texture, thus
/// a zoom or a new curve sends no pixels to the device again.
#[derive(Default)]
pub(super) struct SketchImageTextures(Vec<(Arc<[u8]>, Handle<Graphic3dTexture2D>)>);

impl SketchImageTextures {
    fn find(&self, rgba: &Arc<[u8]>) -> Option<Handle<Graphic3dTexture2D>> {
        let mut known = self.0.iter();
        let found = known.find(|(known, _)| Arc::ptr_eq(known, rgba));
        found.map(|(_, texture)| texture.clone())
    }

    /// The texture from this frame or from the frame `before`, else a new one.
    pub(super) fn keep_or_make(
        &mut self,
        (extent, rgba): ([u32; 2], &Arc<[u8]>),
        before: &Self,
    ) -> Result<Handle<Graphic3dTexture2D>, String> {
        if let Some(texture) = self.find(rgba) {
            return Ok(texture);
        }
        let texture = match before.find(rgba) {
            Some(texture) => texture,
            None => new_texture(extent, rgba)?,
        };
        self.0.push((rgba.clone(), texture.clone()));
        Ok(texture)
    }
}

fn new_texture(extent: [u32; 2], rgba: &[u8]) -> Result<Handle<Graphic3dTexture2D>, String> {
    let pixels = Handle::new(pixel_map(extent, rgba)?);
    let texture = Graphic3dTexture2D::from_pix_map(pixels.into_upcast());
    // The far side of a picture must not come in at its border.
    texture.disable_repeat();
    Ok(Handle::new(texture))
}

fn pixel_map(extent: [u32; 2], rgba: &[u8]) -> Result<ImagePixMap, String> {
    let refused = || {
        let bytes = rgba.len();
        format!("image {extent:?} with {bytes} bytes: expected 4 bytes for each pixel")
    };
    let [width, height] = extent.map(|side| side as usize);
    let row_bytes = width * 4;
    let is_complete = row_bytes > 0 && rgba.len() == row_bytes * height;
    let pixels = ImagePixMap::default();
    if !is_complete || !pixels.init_trash(ImageFormat::Rgba, width, height, 0) {
        return Err(refused());
    }
    for (index, row) in rgba.chunks_exact(row_bytes).enumerate() {
        let mut target = pixels.change_data();
        let line = target.data.change_row(index).ok_or_else(refused)?;
        line[..row_bytes].copy_from_slice(row);
    }
    Ok(pixels)
}

pub(super) fn build(
    viewer: &V3dViewer,
    layer: Graphic3dZLayerId,
    (plane, corners): (&SketchRenderPlane, [[f64; 2]; 4]),
    texture: &Handle<Graphic3dTexture2D>,
) -> Result<SketchStructure, String> {
    let (structure, group) = layered_structure(viewer, false, layer)?;
    let aspect = Handle::new(picture_aspect(texture)).into_upcast();
    group.set_group_primitives_aspect(&aspect);
    group.add_primitive_array(&quad(plane, corners)?.into_upcast(), true);
    Ok(structure)
}

/// The view shows the colors of the file, thus the picture gets no light. The renderer then takes
/// the transparency from the pixels only, and not from the material.
fn picture_aspect(texture: &Handle<Graphic3dTexture2D>) -> Graphic3dAspects {
    let aspects = Graphic3dAspects::default();
    aspects.set_shading_model(Graphic3dTypeOfShadingModel::Unlit);
    aspects.set_face_culling(Graphic3dTypeOfBackfacingModel::DoubleSided);
    aspects.set_alpha_mode(Graphic3dAlphaMode::Blend, 0.);
    aspects.set_texture_map(texture.clone().into_upcast());
    aspects.set_texture_map_on(true);
    aspects
}

fn quad(
    plane: &SketchRenderPlane,
    corners: [[f64; 2]; 4],
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let plane = plane_frame(plane)?;
    let kind = Graphic3dTypeOfPrimitiveArray::Triangles;
    let array = Graphic3dArrayOfPrimitives::new(kind, 4, 0, 6, GRAPHIC3D_ARRAY_FLAGS_VERTEX_TEXEL);
    let array = array.map_err(|cause| cause.to_string())?;
    for (corner, texel) in corners.into_iter().zip(TEXELS) {
        let at = plane.to_model(corner)?.map(|part| part as f32);
        let added = array.add_vertex_texel(at, texel);
        added.map_err(|cause| cause.to_string())?;
    }
    for [a, b, c] in [[1, 2, 3], [1, 3, 4]] {
        let added = array.add_edges3(a, b, c);
        added.map_err(|cause| cause.to_string())?;
    }
    Ok(Handle::new(array))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_pixels_keep_their_texture_and_other_ones_get_a_new_one() {
        let red: Arc<[u8]> = [255, 0, 0, 255].into();
        let same_but_new: Arc<[u8]> = [255, 0, 0, 255].into();
        let nothing = SketchImageTextures::default();
        let mut before = SketchImageTextures::default();
        let made = before.keep_or_make(([1, 1], &red), &nothing).unwrap();
        let mut now = SketchImageTextures::default();
        let kept = now.keep_or_make(([1, 1], &red), &before).unwrap();
        assert!(kept == made);
        let other = now.keep_or_make(([1, 1], &same_but_new), &before).unwrap();
        assert!(other != made);
    }

    #[test]
    fn a_picture_without_all_its_pixels_is_refused() {
        let refused = new_texture([2, 2], &[0; 4]).err().unwrap();
        assert!(refused.contains("4 bytes"), "{refused}");
    }
}
