// SPDX-License-Identifier: GPL-2.0-only
//! Image Properties, Chroma Key, linked-image resolution, browser projection, and boundary picking.
use super::super::super::*;
use crate::sketch_image_decode::{
    DecodedSketchImage, decode_base64, decode_image_bytes, decode_image_file, encode_base64,
    lower_left_rgb, rgb_to_win_hsl,
};
use crate::{HeadSketchEdit, HeadWindow};
use oblikovati_gui::{
    GuiBrowserSketchImage, GuiSketchImageChromaDialog, GuiSketchImageOrientationAction,
    GuiSketchImagePropertiesState, GuiSketchImageResolveLink,
};
use oblikovati_model::{
    document_sketch::{DocumentSketchId, SketchImage},
    history::DocumentSnapshot,
    sketch::SketchEntityId,
};
use std::path::Path;

/// Decode the live pixels for a placed sketch image (preferring disk for linked images when present).
pub(crate) fn resolve_image_decoded(image: &SketchImage) -> Option<DecodedSketchImage> {
    let file_name = Path::new(&image.reference)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("image");
    if image.linked {
        let path = Path::new(&image.reference);
        if path.exists()
            && let Ok((decoded, _)) = decode_image_file(path)
        {
            return Some(decoded);
        }
    }
    let b64 = image.embedded_bytes_base64.as_deref()?;
    let bytes = decode_base64(b64).ok()?;
    decode_image_bytes(&bytes, file_name).ok()
}

/// Inspect a freshly opened document for any linked sketch image whose source path is missing.
pub(crate) fn check_missing_linked_images(
    snapshot: &DocumentSnapshot,
    doc_path: &Path,
) -> Option<GuiSketchImageResolveLink> {
    for sketch in snapshot.sketches.sketches() {
        for image in sketch.images() {
            if !image.linked {
                continue;
            }
            let path = Path::new(&image.reference);
            if !path.exists() {
                let missing_file = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&image.reference)
                    .to_string();
                return Some(GuiSketchImageResolveLink {
                    missing_file,
                    missing_path: image.reference.clone(),
                    document_path: doc_path.display().to_string(),
                });
            }
        }
    }
    None
}

/// Project all placed sketch images in the document into model browser rows.
pub(crate) fn browser_sketch_images(snapshot: &DocumentSnapshot) -> Vec<GuiBrowserSketchImage> {
    let mut rows = Vec::new();
    for sketch in snapshot.sketches.sketches() {
        for image in sketch.images() {
            rows.push(GuiBrowserSketchImage {
                sketch: sketch.id(),
                id: image.id,
                name: image.display_name(),
                ordinal: image.ordinal,
                linked: image.linked,
                visible: image.visible,
            });
        }
    }
    rows
}

/// Pick the nearest visible sketch image boundary edge within a 10 px screen tolerance.
/// Returns `(image_id, edge_index, edge_length_cm)` where edge_index is `0=bottom, 1=right, 2=top, 3=left`.
pub(crate) fn image_boundary_pick(
    snapshot: &DocumentSnapshot,
    edit: HeadSketchEdit,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
) -> Option<(SketchEntityId, usize, f64)> {
    let sketch = snapshot.sketches.get(edit.sketch).ok()?;
    let px = f64::from(pixel[0]);
    let py = f64::from(pixel[1]);
    let mut best: Option<(f64, SketchEntityId, usize, f64)> = None;
    for image in sketch.images() {
        if !image.visible {
            continue;
        }
        for (edge_idx, (a, b)) in image.boundary_edges().into_iter().enumerate() {
            let sa = project_sketch_point(&edit.plane, a, window)?;
            let sb = project_sketch_point(&edit.plane, b, window)?;
            let dist = point_to_segment_dist([px, py], sa, sb);
            if dist <= 10.0 && best.is_none_or(|(d, _, _, _)| dist < d) {
                let len_cm = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
                best = Some((dist, image.id, edge_idx, len_cm));
            }
        }
    }
    best.map(|(_, id, edge, len)| (id, edge, len))
}

/// Snap a viewport pixel to a visible sketch image corner within a 12 px screen tolerance.
pub(crate) fn image_corner_snap(
    snapshot: &DocumentSnapshot,
    edit: HeadSketchEdit,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
) -> Option<[f64; 2]> {
    let sketch = snapshot.sketches.get(edit.sketch).ok()?;
    let px = f64::from(pixel[0]);
    let py = f64::from(pixel[1]);
    let mut best: Option<(f64, [f64; 2])> = None;
    for image in sketch.images() {
        if !image.visible {
            continue;
        }
        for corner in image.corners() {
            let sc = project_sketch_point(&edit.plane, corner, window)?;
            let dist = ((px - sc[0]).powi(2) + (py - sc[1]).powi(2)).sqrt();
            if dist <= 12.0 && best.is_none_or(|(d, _)| dist < d) {
                best = Some((dist, corner));
            }
        }
    }
    best.map(|(_, c)| c)
}

pub(crate) fn project_sketch_point(
    plane: &oblikovati_model::sketch::SketchPlane,
    point: [f64; 2],
    window: &dyn HeadWindow,
) -> Option<[f64; 2]> {
    let projected = window.sketch_pixel(*plane, point).ok()?;
    Some([f64::from(projected[0]), f64::from(projected[1])])
}

/// Build a resolved wireframe preview of rectangular image boundaries in sketch coordinates.
pub(crate) fn image_boundary_preview(
    plane: oblikovati_model::sketch::SketchPlane,
    rects: &[[[f64; 2]; 4]],
) -> Option<oblikovati_viewport::ViewportSketchPreview> {
    let mut geometry = oblikovati_model::sketch::Sketch2D::default();
    let mut members = Vec::new();
    let mut next_id = 900_000u64;
    for corners in rects {
        let mut pts = [SketchEntityId(0); 4];
        for (idx, &pos) in corners.iter().enumerate() {
            let pid = SketchEntityId(next_id);
            next_id += 1;
            geometry.add_point(pid, pos).ok()?;
            pts[idx] = pid;
        }
        for idx in 0..4 {
            let lid = SketchEntityId(next_id);
            next_id += 1;
            geometry
                .add_line(lid, [pts[idx], pts[(idx + 1) % 4]])
                .ok()?;
            members.push(lid);
        }
    }
    Some(oblikovati_viewport::ViewportSketchPreview::Resolved {
        plane,
        geometry: Box::new(geometry),
        members,
    })
}

/// Measure a clicked sketch image boundary edge as a formatted length row, if hit.
pub(crate) fn measure_image_miss(
    snapshot: &DocumentSnapshot,
    tool: &mut crate::sketch_inspect::measure::SketchMeasureState,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
) {
    tool.picks.clear();
    tool.rows = measure_image_boundary_row(snapshot, tool.edit, pixel, window)
        .into_iter()
        .collect();
}

fn measure_image_boundary_row(
    snapshot: &DocumentSnapshot,
    edit: HeadSketchEdit,
    pixel: [i32; 2],
    window: &dyn HeadWindow,
) -> Option<String> {
    let (_id, _edge, len_cm) = image_boundary_pick(snapshot, edit, pixel, window)?;
    let units = snapshot.parameters.units();
    let unit = units.preferred_name(oblikovati_model::quantity::Dimension::Length);
    let display_len = units.to_preferred(oblikovati_model::quantity::Quantity::new(
        len_cm,
        oblikovati_model::quantity::Dimension::Length,
    ));
    Some(format!("Length: {display_len:.3} {unit}"))
}

fn point_to_segment_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let vx = b[0] - a[0];
    let vy = b[1] - a[1];
    let len_sq = vx * vx + vy * vy;
    if len_sq <= 1e-12 {
        return ((p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2)).sqrt();
    }
    let t = (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / len_sq).clamp(0.0, 1.0);
    let cx = a[0] + t * vx;
    let cy = a[1] + t * vy;
    ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt()
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn open_image_properties(
        &mut self,
        sketch: DocumentSketchId,
        image_id: SketchEntityId,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "image properties: expected an active document".to_string())?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        let placed = session
            .snapshot()
            .sketches
            .get(sketch)
            .map_err(|e| e.to_string())?;
        let image = placed
            .image(image_id)
            .ok_or_else(|| format!("image properties {image_id:?}: image not found"))?;
        let default_key = image.chroma_key.unwrap_or_else(|| {
            resolve_image_decoded(image)
                .map(|decoded| lower_left_rgb(&decoded, image.orientation))
                .unwrap_or([240, 180, 40])
        });
        self.sketch_memory.image.properties = Some(GuiSketchImagePropertiesState {
            sketch,
            image: image_id,
            use_mask: image.use_mask,
            chroma_key: default_key,
            orientation: image.orientation,
            chroma_dialog: None,
        });
        Ok(true)
    }

    pub(super) fn apply_image_orientation(
        &mut self,
        action: GuiSketchImageOrientationAction,
    ) -> Result<bool, String> {
        let Some(props) = self.sketch_memory.image.properties.clone() else {
            return Ok(false);
        };
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "image orientation: expected an active document".to_string())?;
        let next = match action {
            GuiSketchImageOrientationAction::UpperLeft => props.orientation.rotate_ccw(),
            GuiSketchImageOrientationAction::UpperRight => props.orientation.rotate_cw(),
            GuiSketchImageOrientationAction::LowerLeft => props.orientation.flip_vertical(),
            GuiSketchImageOrientationAction::LowerRight => props.orientation.flip_horizontal(),
        };
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("Image Orientation", |snapshot, _| {
                snapshot
                    .sketches
                    .update_image(props.sketch, props.image, |img| {
                        img.orientation = next;
                    })
                    .map_err(|e| e.to_string())
            })
            .map_err(|e| e.to_string())?;
        if let Some(live) = self.sketch_memory.image.properties.as_mut() {
            live.orientation = next;
        }
        Ok(true)
    }

    pub(super) fn set_image_use_mask(&mut self, use_mask: bool) -> Result<bool, String> {
        let Some(props) = self.sketch_memory.image.properties.clone() else {
            return Ok(false);
        };
        if props.use_mask == use_mask {
            return Ok(true);
        }
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "image mask: expected an active document".to_string())?;
        let computed_key = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|e| e.to_string())?;
            let placed = session
                .snapshot()
                .sketches
                .get(props.sketch)
                .map_err(|e| e.to_string())?;
            let img = placed
                .image(props.image)
                .ok_or_else(|| "image mask: image not found".to_string())?;
            img.chroma_key.unwrap_or_else(|| {
                resolve_image_decoded(img)
                    .map(|decoded| lower_left_rgb(&decoded, img.orientation))
                    .unwrap_or(props.chroma_key)
            })
        };
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("Image Mask", |snapshot, _| {
                snapshot
                    .sketches
                    .update_image(props.sketch, props.image, |img| {
                        img.use_mask = use_mask;
                        if use_mask && img.chroma_key.is_none() {
                            img.chroma_key = Some(computed_key);
                        }
                    })
                    .map_err(|e| e.to_string())
            })
            .map_err(|e| e.to_string())?;
        if let Some(live) = self.sketch_memory.image.properties.as_mut() {
            live.use_mask = use_mask;
            live.chroma_key = computed_key;
        }
        Ok(true)
    }

    pub(super) fn open_chroma_key(&mut self) -> Result<bool, String> {
        let Some(props) = self.sketch_memory.image.properties.as_mut() else {
            return Ok(false);
        };
        let rgb = props.chroma_key;
        props.chroma_dialog = Some(GuiSketchImageChromaDialog {
            selected_rgb: rgb,
            hsl: rgb_to_win_hsl(rgb),
            custom_expanded: false,
        });
        Ok(true)
    }

    pub(super) fn accept_chroma_key(&mut self) -> Result<bool, String> {
        let Some(props) = self.sketch_memory.image.properties.clone() else {
            return Ok(false);
        };
        let Some(chroma) = props.chroma_dialog else {
            return Ok(false);
        };
        let rgb = chroma.selected_rgb;
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "chroma key: expected an active document".to_string())?;
        if rgb != props.chroma_key {
            self.files
                .commands(document)
                .map_err(|e| e.to_string())?
                .run("Image Chroma Key", |snapshot, _| {
                    snapshot
                        .sketches
                        .update_image(props.sketch, props.image, |img| {
                            img.chroma_key = Some(rgb);
                        })
                        .map_err(|e| e.to_string())
                })
                .map_err(|e| e.to_string())?;
        }
        if let Some(live) = self.sketch_memory.image.properties.as_mut() {
            live.chroma_key = rgb;
            live.chroma_dialog = None;
        }
        Ok(true)
    }

    pub(super) fn update_linked_image(
        &mut self,
        sketch: DocumentSketchId,
        image_id: SketchEntityId,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "update image: expected an active document".to_string())?;
        let reference = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|e| e.to_string())?;
            let placed = session
                .snapshot()
                .sketches
                .get(sketch)
                .map_err(|e| e.to_string())?;
            placed
                .image(image_id)
                .ok_or_else(|| "update image: image not found".to_string())?
                .reference
                .clone()
        };
        let (_decoded, raw_bytes) = decode_image_file(Path::new(&reference))?;
        let b64 = encode_base64(&raw_bytes);
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("Update Image", |snapshot, _| {
                snapshot
                    .sketches
                    .update_image(sketch, image_id, |img| {
                        img.embedded_bytes_base64 = Some(b64.clone());
                    })
                    .map_err(|e| e.to_string())
            })
            .map_err(|e| e.to_string())?;
        Ok(true)
    }
}
