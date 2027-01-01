// SPDX-License-Identifier: GPL-2.0-only
//! The way of the picture from the runtime to the view, for the desktop and the browser (#4308).

use super::{DesktopRuntime, sketch_preview::SketchPreviewUpdate};
use oblikovati_viewport::Viewport;
use oblikovati_workspace::DocumentFiles;

/// Send the changed parts of the picture to the view: scene, sketches, work features,
/// client graphics, laser scans, and title.
pub(crate) fn upload_viewport_state<F: DocumentFiles>(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<F>,
    last_title: &mut String,
) -> Result<(), String> {
    upload_scene(view, desktop)?;
    upload_overlays(view, desktop)?;
    upload_client_data(view, desktop)?;
    upload_window_title(view, desktop, last_title)
}

fn upload_overlays<F: DocumentFiles>(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<F>,
) -> Result<(), String> {
    if let Some(source) = desktop.take_sketch_overlay() {
        view.set_sketch_overlay_source(source)?;
        desktop.report_sketch_declines(view.sketch_overlay_declines()?);
    }
    upload_references(view, desktop)?;
    if let Some(source) = desktop.take_sketch_preview() {
        show_sketch_preview(view, desktop, source)?;
    }
    if let Some(palette) = desktop.sketch_palette() {
        view.set_sketch_palette(palette)?;
    }
    Ok(())
}

/// The grid of the edited sketch, and the work planes and axes.
fn upload_references<F: DocumentFiles>(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<F>,
) -> Result<(), String> {
    if let Some(grid) = desktop.take_sketch_grid() {
        view.set_sketch_grid(grid)?;
    }
    if let Some(overlay) = desktop.take_work_overlay() {
        view.set_datum_planes(&overlay.planes)?;
        view.set_datum_axes(&overlay.lines)?;
    }
    Ok(())
}

fn upload_client_data<F: DocumentFiles>(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<F>,
) -> Result<(), String> {
    if let Some(graphics) = desktop.take_client_graphics()
        && let Err(cause) = view.set_client_graphics(graphics)
    {
        desktop.report_graphics_failure(&cause);
        view.set_client_graphics(Vec::new())?;
    }
    if let Some(points) = desktop.take_point_cloud()
        && let Err(cause) = view.set_point_cloud(&points)
    {
        desktop.report_scan_failure(&cause);
        view.set_point_cloud(&[])?;
    }
    Ok(())
}

fn upload_window_title<F: DocumentFiles>(
    view: &mut Viewport,
    desktop: &DesktopRuntime<F>,
    last_title: &mut String,
) -> Result<(), String> {
    let title = desktop.window_title();
    if title != last_title.as_str() {
        view.set_title(title)?;
        last_title.clear();
        last_title.push_str(title);
    }
    Ok(())
}

/// The stripes of a zebra follow the camera, thus a move colors the faces again.
pub(super) fn upload_scene<F: DocumentFiles>(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<F>,
) -> Result<(), String> {
    let moved = desktop.take_camera_dirty();
    if moved {
        view.set_camera(desktop.current_camera())?;
    }
    let shader = desktop.surface_shader();
    let recolored = view.set_diagnostic_shader(None, shader)? | upload_debug_colors(view, desktop)?;
    let restyled = upload_look(view, desktop)?;
    if desktop.take_scene_dirty() || recolored || restyled || (moved && shader.is_some()) {
        view.submit(desktop.current_scene())?;
    }
    Ok(())
}

/// The colors for the orientation, the faces, or the triangles of the model. The API kept them, but
/// the desktop view did not get them (#4405).
fn upload_debug_colors<F: DocumentFiles>(
    view: &mut Viewport,
    desktop: &DesktopRuntime<F>,
) -> Result<bool, String> {
    let turned = view.set_normal_debug(None, desktop.normal_debug())?;
    let (on, per_triangle) = desktop.mesh_colors();
    Ok(turned | view.set_mesh_colors(None, on, per_triangle)?)
}

/// The background comes first, because a mode without faces hides edges with its color.
fn upload_look<F: DocumentFiles>(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<F>,
) -> Result<bool, String> {
    let background = desktop.viewport_background();
    let mut changed = false;
    if let Some(background) = background {
        changed = view.set_background(background)?;
    }
    desktop.keep_sample_limit(view.most_samples());
    match view.set_look(None, &desktop.view_look()) {
        Ok(restyled) => changed |= restyled,
        Err(cause) => desktop.report_look_failure(&cause),
    }
    Ok(changed)
}

/// Strokes that cannot be sampled must not end the window; the user sees the reason.
fn show_sketch_preview<F: DocumentFiles>(
    view: &mut Viewport,
    desktop: &mut DesktopRuntime<F>,
    source: SketchPreviewUpdate,
) -> Result<(), String> {
    if let Err(cause) = view.set_sketch_preview_source(source) {
        desktop.report_preview_failure(&cause);
        view.set_sketch_preview_source(None)?;
    }
    Ok(())
}
